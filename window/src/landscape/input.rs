//! Event order matters. A press that began over a menu, on a previous
//! generation, or before a drag is not eligible to become a building hit.
use super::{Atlas, FlightCamera, Modal, camera::Flight, marker};
use crate::host::{Screen, Town, View};
use bevy::{
    input::mouse::MouseScrollUnit,
    picking::{
        hover::HoverMap,
        pointer::{PointerAction, PointerId, PointerInput},
    },
    prelude::*,
    window::WindowFocused,
};

#[derive(Default)]
pub(super) struct Gesture(Option<Press>, Option<Lens>);

#[derive(Clone, Copy, PartialEq)]
struct Lens {
    camera: Mat4,
    projection: Mat4,
    bounds: Option<Rect>,
}

struct Press {
    pointer: PointerId,
    at: Vec2,
    dragging: bool,
    generation: u64,
    focus: u64,
    overview: u64,
}

enum Command {
    Skip,
    Drag(Vec2),
    Scroll(f32),
    Cast(Vec2),
}

impl Gesture {
    fn refresh(&mut self, lens: Lens) {
        // A drag deliberately changes the viewpoint. A click cannot.
        if self.1.replace(lens) != Some(lens) && self.0.as_ref().is_some_and(|p| !p.dragging) {
            self.0 = None;
        }
    }
    fn read(&mut self, view: &View, event: &PointerInput, blocked: bool) -> Command {
        let id = event.pointer_id;
        let point = event.location.position;
        if blocked || !point.is_finite() {
            self.0 = None;
            return Command::Skip;
        }
        if event.button_just_pressed(PointerButton::Primary) {
            self.0 = Some(Press {
                pointer: id,
                at: point,
                dragging: false,
                generation: view.generation,
                focus: view.focus,
                overview: view.overview,
            });
            return Command::Skip;
        }
        if let PointerAction::Scroll { unit, y, .. } = event.action
            && y.is_finite()
        {
            self.0 = None;
            return Command::Scroll(match unit {
                MouseScrollUnit::Line => y,
                MouseScrollUnit::Pixel => y / 70.,
            });
        }
        let Some(p) = self.0.as_mut() else {
            return Command::Skip;
        };
        if p.pointer != id
            || p.generation != view.generation
            || p.focus != view.focus
            || p.overview != view.overview
        {
            self.0 = None;
            return Command::Skip;
        }
        p.dragging |= point.distance_squared(p.at) > 16.;
        match event.action {
            PointerAction::Move { delta } if p.dragging && delta.is_finite() => {
                Command::Drag(delta)
            }
            PointerAction::Release(PointerButton::Primary) => {
                let result = if p.dragging {
                    Command::Drag(Vec2::ZERO)
                } else {
                    Command::Cast(point)
                };
                self.0 = None;
                result
            }
            PointerAction::Cancel => {
                self.0 = None;
                Command::Skip
            }
            _ => Command::Skip,
        }
    }
}

type CameraPose<'a> = (&'a Camera, &'a GlobalTransform);

pub(super) fn pick(
    atlas: &mut Atlas,
    raycast: &mut MeshRayCast,
    (camera, pose): CameraPose,
    point: Vec2,
    town: &Town,
    view: &View,
) {
    atlas.clear();
    let Ok(ray) = camera.viewport_to_world(pose, point) else {
        return;
    };
    let include = |e| atlas.surfaces.contains_key(&e);
    let options = MeshRayCastSettings::default().with_filter(&include);
    let hits = raycast.cast_ray(ray, &options);
    // Terrain, water and bridges take part in the nearest-hit search and
    // block anything behind them, just like the double-sided 3D render.
    let roof = hits
        .first()
        .and_then(|(entity, _)| atlas.surfaces.get(entity))
        .and_then(|key| atlas.catalog.roof(key, town.0.world(), view.generation));
    if let Some(ref building) = roof {
        info!(
            "RUSTCITY_PICK generation={} homes={} households={:?} job={:?}",
            view.generation,
            building.homes.len(),
            building.homes,
            building.job
        );
    } else {
        info!("RUSTCITY_MISS generation={}", view.generation);
    }
    atlas.picked = roof;
}

type UserInterface = Or<(With<Node>, With<TextSpan>)>;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Pointer<'w, 's> {
    input: MessageReader<'w, 's, PointerInput>,
    focus: MessageReader<'w, 's, WindowFocused>,
    hover: Res<'w, HoverMap>,
    ui: Query<'w, 's, (), UserInterface>,
    menu: Query<'w, 's, (), With<Modal>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
}

pub(super) fn read(
    (view, town): (Res<View>, Res<Town>),
    mut atlas: ResMut<Atlas>,
    mut flight: ResMut<Flight>,
    mut gesture: Local<Gesture>,
    mut raycast: MeshRayCast,
    Pointer {
        mut input,
        mut focus,
        hover,
        ui,
        menu,
        keys,
    }: Pointer,
    camera: Single<CameraPose, With<FlightCamera>>,
) {
    if focus.read().any(|e| !e.focused)
        || !menu.is_empty()
        || view.screen != Screen::Fly
        || !atlas.loaded
        || !atlas.matches(&view)
    {
        gesture.0 = None;
        flight.pick_when_ready = false;
        input.clear();
        return;
    }
    if keys.any_pressed([
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::KeyQ,
        KeyCode::KeyE,
        KeyCode::ArrowUp,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::ArrowDown,
    ]) {
        if flight.approaching() {
            flight.stop();
        }
        if atlas.picked.is_some() {
            atlas.clear();
        }
        gesture.0 = None;
    }
    let (cam, pose) = *camera;
    gesture.refresh(Lens {
        camera: pose.to_matrix(),
        projection: cam.clip_from_view(),
        bounds: cam.logical_viewport_rect(),
    });
    if keys.just_pressed(KeyCode::KeyR) {
        flight.pick_when_ready = true;
    }
    if !flight.approaching()
        && std::mem::take(&mut flight.pick_when_ready)
        && let Some(pixel) = marker::keyboard_target(cam, pose, &atlas, &town, &view)
    {
        pick(&mut atlas, &mut raycast, *camera, pixel, &town, &view);
    }
    for event in input.read() {
        let blocked = (flight.approaching() && event.button_just_pressed(PointerButton::Primary))
            || hover
                .get(&event.pointer_id)
                .is_some_and(|hits| hits.keys().any(|e| ui.contains(*e)));
        if !blocked && event.button_just_pressed(PointerButton::Primary) {
            // Pin the view before casting, including after key-up.
            flight.stop();
        }
        match gesture.read(&view, event, blocked) {
            Command::Skip => continue,
            Command::Drag(delta) => {
                if flight.approaching() {
                    flight.stop();
                }
                flight.turn += delta;
                if atlas.picked.is_some() {
                    atlas.clear();
                }
            }
            Command::Scroll(y) => {
                if flight.approaching() {
                    flight.stop();
                }
                flight.zoom = (flight.zoom + y).clamp(-10., 10.);
                if atlas.picked.is_some() {
                    atlas.clear();
                }
            }
            Command::Cast(at) if !flight.approaching() => {
                flight.stop();
                pick(&mut atlas, &mut raycast, *camera, at, &town, &view);
            }
            Command::Cast(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{camera::NormalizedRenderTarget, picking::pointer::Location};

    fn pointer(action: PointerAction, x: f32) -> PointerInput {
        let location = Location {
            target: NormalizedRenderTarget::None {
                width: 100,
                height: 100,
            },
            position: Vec2::new(x, 30.),
        };
        PointerInput::new(PointerId::Mouse, location, action)
    }

    #[test]
    fn a_release_is_valid_only_for_the_uninterrupted_same_scene_press() {
        let down = pointer(PointerAction::Press(PointerButton::Primary), 15.);
        let up = pointer(PointerAction::Release(PointerButton::Primary), 15.);
        let mut gesture = Gesture::default();
        let mut view = View {
            valley: false,
            generation: 1,
            screen: Screen::Fly,
            member: 0,
            previous: None,
            review: None,
            replay_to: None,
            marker: 0,
            pace: 0,
            focus: 0,
            overview: 0,
            notice: String::new(),
            shown: 2,
            reduced: true,
        };
        gesture.read(&view, &down, false);
        assert!(matches!(gesture.read(&view, &up, false), Command::Cast(_)));
        let lens = Lens {
            camera: Mat4::IDENTITY,
            projection: Mat4::IDENTITY,
            bounds: None,
        };
        for changed in [
            Lens {
                camera: Mat4::from_translation(Vec3::X),
                ..lens
            },
            Lens {
                projection: Mat4::from_scale(Vec3::splat(2.)),
                ..lens
            },
            Lens {
                bounds: Some(Rect::new(0., 0., 320., 140.)),
                ..lens
            },
        ] {
            gesture.refresh(lens);
            gesture.read(&view, &down, false);
            gesture.refresh(changed);
            gesture.refresh(lens);
            assert!(matches!(gesture.read(&view, &up, false), Command::Skip));
        }
        for (start, end) in [(false, true), (true, false), (true, true)] {
            gesture.read(&view, &down, start);
            assert!(matches!(gesture.read(&view, &up, end), Command::Skip));
        }
        gesture.read(&view, &down, false);
        view.generation += 1;
        assert!(matches!(gesture.read(&view, &up, false), Command::Skip));
        gesture.read(&view, &down, false);
        view.focus += 1;
        assert!(matches!(gesture.read(&view, &up, false), Command::Skip));
        gesture.read(&view, &down, false);
        let drag = pointer(
            PointerAction::Move {
                delta: Vec2::new(22., 0.),
            },
            37.,
        );
        assert!(matches!(
            gesture.read(&view, &drag, false),
            Command::Drag(_)
        ));
        // A drag back to the press coordinates is still a drag.
        assert!(matches!(gesture.read(&view, &up, false), Command::Drag(_)));
    }
}
