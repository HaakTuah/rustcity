//! The desktop and WebAssembly client share the same plugins and local inputs.
mod host;
mod hud;
mod inputs;
mod landscape;
mod room;
mod storage;
mod wardrobe;

// The generated graph is linked only into unit tests. It is never a map fallback.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../examples/replay_session/sample.rs"]
mod sample;

use bevy::{picking::mesh_picking::MeshPickingSettings, prelude::*};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "RustCity  /  The island and the valley".into(),
            canvas: Some("#town".into()),
            fit_canvas_to_parent: true,
            resolution: (1280, 800).into(),
            resize_constraints: bevy::window::WindowResizeConstraints {
                min_width: 748.,
                min_height: 700.,
                ..default()
            },
            ..default()
        }),
        ..default()
    }))
    .insert_resource(MeshPickingSettings {
        require_markers: true,
        ..default()
    });
    inputs::install(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args_os().any(|arg| arg == "--frame-times") {
        app.add_plugins(bevy::diagnostic::FrameTimeDiagnosticsPlugin::default())
            .add_systems(Last, frame_times);
    }

    match host::Town::open(false) {
        Ok(town) => {
            app.insert_resource(town).add_plugins((
                host::Play,
                landscape::Landscape,
                hud::Hud,
                room::Room,
            ));
        }
        Err(reason) => {
            error!("RUSTCITY_OPEN failed={reason}");
            app.insert_resource(ClearColor(Color::srgb_u8(15, 42, 46)))
                .add_systems(
                    Startup,
                    move |mut commands: Commands, assets: Res<AssetServer>| {
                        commands.spawn(Camera2d);
                        commands.spawn((
                            Node {
                                margin: UiRect::all(px(40)),
                                ..default()
                            },
                            Text::new(format!("Could not open RustCity. {reason}")),
                            TextFont {
                                font: assets
                                    .load("embedded://rustcity_window/fonts/DMSans.ttf")
                                    .into(),
                                font_size: FontSize::Px(24.),
                                ..default()
                            },
                        ));
                    },
                );
        }
    }
    app.run();
}

/// Local frame spacing includes CPU, queue waits and presentation. This
/// reports Bevy's existing real-time measurement, never a simulation input.
#[cfg(not(target_arch = "wasm32"))]
fn frame_times(store: Res<bevy::diagnostic::DiagnosticsStore>) {
    use bevy::diagnostic::FrameTimeDiagnosticsPlugin as Timing;
    if let Some(ms) = store.get(&Timing::FRAME_TIME).and_then(|s| s.value()) {
        info!("RUSTCITY_FRAME ms={ms:.3}");
    }
}
