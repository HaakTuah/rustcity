use super::{
    Atlas, FlightCamera, Modal,
    data::Site,
    motion::{Frame, Pose},
    profile::Settings,
    sky,
};
use crate::host::{Screen, Town, View};
use bevy::{camera::visibility::RenderLayers, core_pipeline::tonemapping::Tonemapping, prelude::*};

pub(super) fn setup(mut commands: Commands) {
    commands.spawn((
        FlightCamera,
        Camera3d::default(),
        IsDefaultUiCamera,
        RenderLayers::none(),
        Msaa::Off,
        Tonemapping::ReinhardLuminance,
        Transform::IDENTITY,
    ));
}

pub(super) fn projection(config: Settings) -> Projection {
    Projection::Perspective(PerspectiveProjection {
        fov: config.fov,
        far: config.far,
        ..default()
    })
}

#[derive(Resource, Default)]
pub(super) struct Flight {
    generation: u64,
    screen: Option<Screen>,
    focus: u64,
    overview: u64,
    approach: Option<Approach>,
    velocity: Vec3,
    pub turn: Vec2,
    pub zoom: f32,
    pub pick_when_ready: bool,
    heading: Option<(usize, f32)>,
}

struct Approach {
    from: Transform,
    target: Transform,
    elapsed: f32,
}

impl Flight {
    pub fn stop(&mut self) {
        self.pick_when_ready = false;
        self.velocity = Vec3::ZERO;
        self.turn = Vec2::ZERO;
        self.zoom = 0.;
        self.approach = None;
    }
    pub fn approaching(&self) -> bool {
        self.approach.is_some()
    }

    fn move_to(&mut self, eye: &mut Transform, seconds: f32, reduced: bool) {
        let Some(a) = &mut self.approach else {
            return;
        };
        a.elapsed += seconds;
        if reduced || a.elapsed >= 1.18 {
            *eye = a.target;
            self.approach = None;
            return;
        }
        let t = a.elapsed / 1.18;
        let f = t * t * (3. - 2. * t);
        let height = (a.from.translation.distance(a.target.translation) * 0.11).min(370.);
        eye.translation = a.from.translation.lerp(a.target.translation, f);
        eye.translation.y += height * 4. * f * (1. - f);
        eye.rotation = a.from.rotation.slerp(a.target.rotation, f);
    }

    fn follow(
        &mut self,
        person: Pose,
        id: usize,
        seconds: f32,
        reduced: bool,
        scene: &Atlas,
        framing: f32,
    ) -> Transform {
        let target = person.feet + Vec3::Y * 1.16;
        let direction = person.forward;
        let mut yaw = direction.x.atan2(-direction.z);
        if reduced {
            yaw = 0.;
        } else if let Some((old, angle)) = self.heading
            && old == id
        {
            let delta = yaw - angle;
            yaw = angle + delta.sin().atan2(delta.cos()) * (1. - (-3.4 * seconds).exp());
        }
        self.heading = Some((id, yaw));
        // Look slightly across the road. Raise the eye if actual geometry
        // would obscure the view halfway down the line of sight.
        let behind = Vec3::new(-(yaw + 0.54).sin(), 0., (yaw + 0.54).cos());
        let distance = if reduced { 53. } else { 22. };
        let mut eye = target + behind * distance + Vec3::Y * distance * 0.71;
        for step in 1..=6 {
            let t = step as f32 / 6.;
            let p = target.lerp(eye, t);
            let floor = scene.ground.clearance(p.xz()) + 1.;
            eye.y = eye.y.max(target.y + (floor - target.y) / t);
        }
        framed(eye, target, framing)
    }
}

pub(super) fn framing(size: Vec2, fov: f32) -> f32 {
    let aspect = size.x / size.y.max(1.);
    // Keep the rider's wheels clear of the trip controls at larger UI scales.
    let centre = 0.62_f32.max(558. / size.x.max(748.));
    (2. * centre - 1.) * aspect * (fov / 2.).tan()
}

fn framed(eye: Vec3, target: Vec3, k: f32) -> Transform {
    // Rotate about world up so the horizon stays level when the free
    // controls take over. The ray through the subject has x:z = k:-1.

    let delta = target - eye;
    let horizontal = delta.xz().length().max(0.001);
    let side = delta.length() * k / (1. + k * k).sqrt();
    let offset = (side / horizontal).min(0.92).asin();
    let yaw = (-delta.x).atan2(-delta.z) + offset;
    let pitch = delta.y.atan2(horizontal * offset.cos());
    Transform::from_translation(eye).with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.))
}

pub(super) fn focus(site: &Site, framing: f32) -> Transform {
    let distance = (site.radius * 3.2).clamp(29., 92.);
    let offset = Vec3::new(-0.46, 0.93, 0.63) * distance;
    framed(site.peak + offset, site.peak, framing)
}

fn navigate(
    flight: &mut Flight,
    eye: &mut Transform,
    keys: &ButtonInput<KeyCode>,
    dt: f32,
    view: &View,
    atlas: &Atlas,
) {
    let axis = |a, b| (keys.pressed(a) as i8 - keys.pressed(b) as i8) as f32;
    let (yaw, pitch, _) = eye.rotation.to_euler(EulerRot::YXZ);
    let delta_yaw =
        flight.turn.x * 0.004 + axis(KeyCode::ArrowLeft, KeyCode::ArrowRight) * dt * 1.35;
    let delta_pitch = flight.turn.y * 0.004 + axis(KeyCode::ArrowUp, KeyCode::ArrowDown) * dt;
    let yaw = yaw + delta_yaw;
    let pitch = pitch + delta_pitch;
    flight.turn = Vec2::ZERO;
    if delta_yaw != 0. || delta_pitch != 0. {
        eye.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch.clamp(-1.54, 1.4), 0.);
    }
    let travel = Vec3::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        axis(KeyCode::KeyE, KeyCode::KeyQ) * 0.86,
        axis(KeyCode::KeyS, KeyCode::KeyW),
    )
    .clamp_length_max(1.);
    let height = eye.translation.y - atlas.ground.position(eye.translation.xz()).y;
    let boost = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        3.2
    } else {
        1.
    };
    let desired =
        Quat::from_rotation_y(yaw) * travel * (8. + height * 0.36).clamp(9., 290.) * boost;
    let alpha = if view.reduced {
        1.
    } else {
        1. - (-10. * dt).exp()
    };
    flight.velocity = flight.velocity.lerp(desired, alpha);
    let scroll = flight.zoom * alpha;
    flight.zoom -= scroll;
    let zoom = scroll * (height * 0.18).clamp(3., 200.);
    let forward = *eye.forward();
    eye.translation += flight.velocity * dt + forward * zoom;
}

pub(super) fn clamp(eye: &mut Transform, atlas: &Atlas, config: Settings) {
    let radius = config.radius;
    let p = &mut eye.translation;
    p.x = p.x.clamp(-radius, radius);
    p.z = p.z.clamp(-radius, radius);
    // A height sample on a triangle boundary can overshoot by a few ulps.
    let floor = atlas.ground.clearance(p.xz()) + config.clearance;
    p.y = p.y.max(floor).min(config.ceiling);
}

type Eye<'a> = (
    Entity,
    &'a mut Camera,
    &'a mut Transform,
    &'a mut Projection,
    &'a mut RenderLayers,
);

type Navigation<'w, 's> = (
    Res<'w, Time>,
    Res<'w, ButtonInput<KeyCode>>,
    Query<'w, 's, (), With<Modal>>,
);

pub(super) fn view(
    mut commands: Commands,
    camera: Single<Eye, With<FlightCamera>>,
    (window, scale): (Single<&Window>, Res<UiScale>),
    mut flight: ResMut<Flight>,
    (view, atlas, town): (Res<View>, Res<Atlas>, Res<Town>),
    frame: Res<Frame>,
    (time, keys, modal): Navigation,
) {
    let (entity, mut camera, mut eye, mut lens, mut layers) = camera.into_inner();
    let fresh = flight.generation != view.generation;
    let changing = fresh || flight.screen != Some(view.screen);
    if changing {
        flight.stop();
        flight.heading = None;
        flight.screen = Some(view.screen);
        flight.generation = view.generation;
        if view.screen == Screen::Inside {
            commands
                .entity(entity)
                .remove::<(DistanceFog, AmbientLight)>();
            return;
        }
    }
    if view.screen == Screen::Inside {
        return;
    }
    let Some(config) = atlas.catalog.settings else {
        *layers = RenderLayers::none();
        return;
    };
    if changing {
        *layers = RenderLayers::layer(0);
        *lens = projection(config);
        camera.clear_color = sky::horizon().into();
        commands.entity(entity).insert(sky::air(config));
    }
    if changing || flight.overview != view.overview {
        flight.overview = view.overview;
        flight.stop();
        *eye = Transform::from_translation(config.eye).looking_at(config.target, Vec3::Y);
        if fresh {
            flight.focus = view.focus;
        }
    }
    if !atlas.loaded {
        return;
    }
    let dt = time.delta_secs().min(0.2);
    let frame_offset = framing(window.size() / scale.0, config.fov);
    let w = town.0.world();
    if let Some(id) = frame.following {
        *eye = if let Some(pose) = frame.people[id] {
            flight.follow(pose, id, dt, view.reduced, &atlas, frame_offset)
        } else {
            flight.heading = None;
            let r = &w.residents[id];
            let place = if matches!(r.phase, rustcity::Phase::Working(_)) {
                &w.workplaces[r.job]
            } else {
                &w.households[r.household].home
            };
            focus(&atlas.catalog.sites[&place.id], frame_offset)
        };
    } else if flight.focus != view.focus || flight.approaching() {
        if flight.focus != view.focus {
            flight.stop();
            let site = &atlas.catalog.sites[&w.households[view.marker].home.id];
            flight.approach = Some(Approach {
                from: *eye,
                target: focus(site, frame_offset),
                elapsed: 0.,
            });
            flight.focus = view.focus;
        }
        flight.move_to(&mut eye, dt, view.reduced);
        if !flight.approaching() {
            info!(
                "RUSTCITY_FOCUSED generation={} home={}",
                view.generation, view.marker
            );
        }
    } else if modal.is_empty() {
        navigate(&mut flight, &mut eye, &keys, dt, &view, &atlas);
    }
    clamp(&mut eye, &atlas, config);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_and_traveller_have_a_level_horizon_clear_of_the_panel() {
        for size in [
            Vec2::new(1280., 800.),
            Vec2::new(1152., 720.),
            Vec2::new(768., 900.),
            Vec2::new(748., 700.),
        ] {
            let target = Vec3::new(3., 5., -6.);
            let fov = 60.0_f32.to_radians();
            for offset in [Vec3::new(-13., 28., 19.), Vec3::new(23., 19., 6.)] {
                let pose = framed(target + offset, target, framing(size, fov));
                let projected = pose.rotation.inverse() * (target - pose.translation);
                let (_, _, roll) = pose.rotation.to_euler(EulerRot::YXZ);
                let x = 0.5 - 0.5 * projected.x / projected.z / (fov / 2.).tan() * size.y / size.x;
                assert!(x * size.x >= 557.9);
                assert!((x - 0.62_f32.max(558. / size.x)).abs() < 0.0001);
                assert!(projected.y.abs() < 0.0001);
                assert!(roll.abs() < 0.0001);
            }
        }
    }
}
