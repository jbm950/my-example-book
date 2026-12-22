use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Startup, Update},
    asset::{AssetServer, Assets, Handle, LoadState},
    ecs::{
        message::Messages,
        resource::Resource,
        system::{Commands, Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode},
    shader::Shader,
};

#[derive(Resource)]
struct ExampleAssets {
    existing: Handle<Shader>,
    missing: Handle<Shader>,
}

#[derive(Resource, Default)]
struct ReportedAssets {
    existing: bool,
    missing: bool,
}

fn exit_application(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit: ResMut<Messages<AppExit>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        app_exit.write(AppExit::Success);
    }
}

fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(ExampleAssets {
        existing: asset_server.load("example.wgsl"),
        missing: asset_server.load("missing.wgsl"),
    });
}

fn check_asset_loading(
    asset_server: Res<AssetServer>,
    shaders: Res<Assets<Shader>>,
    example_assets: Res<ExampleAssets>,
    mut reported: ResMut<ReportedAssets>,
) {
    if !reported.existing {
        match asset_server.get_load_state(example_assets.existing.id()) {
            Some(LoadState::Loaded) => {
                if let Some(shader) = shaders.get(&example_assets.existing) {
                    println!("Loaded example.wgsl:");
                    println!("{}", shader.source.as_str());
                    reported.existing = true;
                }
            }
            Some(LoadState::Failed(error)) => {
                println!("Failed to load example.wgsl: {error:?}");
                reported.existing = true;
            }
            _ => {}
        }
    }

    if !reported.missing {
        match asset_server.get_load_state(example_assets.missing.id()) {
            Some(LoadState::Loaded) => {
                println!("Loaded missing.wgsl");
                reported.missing = true;
            }
            Some(LoadState::Failed(error)) => {
                println!("Failed to load missing.wgsl: {error:?}");
                reported.missing = true;
            }
            _ => {}
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<ReportedAssets>()
        .add_systems(Startup, load_assets)
        .add_systems(Update, (check_asset_loading, exit_application))
        .run();
}
