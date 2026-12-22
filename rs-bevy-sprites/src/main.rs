use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Startup, Update},
    asset::{AssetServer, Handle, LoadState},
    camera::Camera2d,
    ecs::{
        event::Event,
        message::Messages,
        observer::On,
        resource::Resource,
        system::{Commands, Res, ResMut},
    },
    image::Image,
    input::{ButtonInput, keyboard::KeyCode},
    math::{Quat, Vec3},
    sprite::Sprite,
    transform::components::Transform,
};

#[derive(Resource)]
struct AssetHandles {
    spaceship: Handle<Image>,
}

#[derive(Resource, Default)]
struct AssetsLoadStatus {
    spaceship: bool,
}

#[derive(Event)]
struct AssetsLoaded {}

fn exit_application(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit: ResMut<Messages<AppExit>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        app_exit.write(AppExit::Success);
    }
}

fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(AssetHandles {
        spaceship: asset_server.load("sprites/spaceship.png"),
    });
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn check_asset_loading(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    asset_handles: Res<AssetHandles>,
    mut assets_load_status: ResMut<AssetsLoadStatus>,
    mut app_exit: ResMut<Messages<AppExit>>,
) {
    if !assets_load_status.spaceship {
        match asset_server.get_load_state(asset_handles.spaceship.id()) {
            Some(LoadState::Loaded) => {
                commands.trigger(AssetsLoaded {});
                assets_load_status.spaceship = true;
            }
            Some(LoadState::Failed(error)) => {
                println!("Failed to load spaceship.png: {error:?}");
                assets_load_status.spaceship = true;
                app_exit.write(AppExit::error());
            }
            _ => {}
        }
    }
}

fn render_sprites(_: On<AssetsLoaded>, mut commands: Commands, asset_handles: Res<AssetHandles>) {
    commands.spawn((
        Sprite::from_image(asset_handles.spaceship.clone()),
        Transform::from_xyz(-100.0, 0.0, 0.0),
    ));

    commands.spawn((
        Sprite::from_image(asset_handles.spaceship.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(3.0)),
    ));

    commands.spawn((
        Sprite::from_image(asset_handles.spaceship.clone()),
        Transform::from_xyz(100.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
    ));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<AssetsLoadStatus>()
        .add_observer(render_sprites)
        .add_systems(Startup, (load_assets, setup_camera))
        .add_systems(Update, (check_asset_loading, exit_application))
        .run();
}
