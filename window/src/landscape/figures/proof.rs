//! Use the same meshes, transforms, portrait camera and presentation systems as
//! the game. No GPU runs here. Actual visibility after culling and the pixels
//! in the render target must also be checked in the running client.
use super::*;
use crate::host::Stage;
use crate::landscape::Atlas;

type Actor = (
    &'static Commuter,
    &'static Transform,
    &'static Visibility,
    &'static Mesh3d,
    &'static RenderLayers,
);

pub(crate) struct Portraits(QueryState<Actor>);

#[cfg(all(feature = "local-scenes", target_family = "unix"))]
pub(crate) fn position(ecs: &mut World, id: usize) -> Vec3 {
    let (_, transform, state, _, layers) = ecs
        .query::<Actor>()
        .iter(ecs)
        .find(|(person, ..)| person.0 == id)
        .unwrap();
    assert_eq!(*state, Visibility::Visible);
    assert_eq!(*layers, RenderLayers::layer(0));
    transform.translation
}

impl Portraits {
    pub(crate) fn install(app: &mut App, reverse: bool) -> Self {
        app.init_resource::<Assets<Image>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Frame>()
            .init_resource::<Atlas>()
            .add_systems(Startup, (setup, roster::setup))
            .add_systems(
                PostStartup,
                move |mut cards: ResMut<Roster>, mut actors: Query<&mut Commuter>| {
                    cards.open = true;
                    if reverse {
                        let count = actors.iter().count();
                        for mut actor in &mut actors {
                            actor.0 = count - 1 - actor.0;
                        }
                    }
                },
            )
            .add_systems(
                Update,
                (motion::project, show, roster::enabled)
                    .chain()
                    .in_set(Stage::Present),
            );
        Self(app.world_mut().query::<Actor>())
    }

    pub(crate) fn verify(
        &mut self,
        ecs: &World,
        model: &rustcity::World,
        home: usize,
        shown: usize,
    ) {
        let figures = ecs.resource::<Figures>();
        let mut seen = vec![false; model.residents.len()];
        let mut visible = 0;
        for (Commuter(id), position, state, mesh, layers) in self.0.iter(ecs) {
            assert!(!std::mem::replace(&mut seen[*id], true));
            let resident = &model.residents[*id];
            let expected =
                shown == model.residents.len() || (shown == 2 && resident.household == home);
            assert_eq!(*state == Visibility::Visible, expected);
            if expected {
                visible += 1;
                let (pose, coat) = roster::portrait(*id, resident.phase);
                assert_eq!(*position, pose);
                let valley = model.map == rustcity::Map::MappedLongyearCity;
                assert_eq!(mesh.0, figures.portraits[style(valley, *id)][coat]);
                assert_eq!(*layers, roster::LAYER);
            }
        }
        assert!(seen.into_iter().all(|present| present));
        assert_eq!(visible, shown);
    }
}
