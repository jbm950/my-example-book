use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Startup, Update},
    asset::{AssetServer, Assets, Handle, LoadState},
    camera::Camera2d,
    ecs::{
        component::Component,
        event::Event,
        message::Messages,
        observer::On,
        query::With,
        resource::Resource,
        system::{Commands, Query, Res, ResMut},
    },
    image::{Image, TextureAtlas, TextureAtlasLayout},
    input::{ButtonInput, keyboard::KeyCode},
    math::{UVec2, Vec3},
    sprite::{Sprite},
    transform::components::Transform,
};

const NUM_IMAGES: usize = 6;

#[derive(Resource)]
struct AssetHandles {
    shapes: Handle<Image>,
}

#[derive(Resource, Default)]
struct AssetsLoadStatus {
    shapes: bool,
}

#[derive(Event)]
struct AssetsLoaded;

#[derive(Component)]
struct AtlasIndexTarget;

fn exit_application(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit: ResMut<Messages<AppExit>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        app_exit.write(AppExit::Success);
    }
}

fn load_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(AssetHandles {
        shapes: asset_server.load("sprites/shapes-atlas.png"),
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
    if !assets_load_status.shapes {
        match asset_server.get_load_state(asset_handles.shapes.id()) {
            Some(LoadState::Loaded) => {
                commands.trigger(AssetsLoaded {});
                assets_load_status.shapes = true;
            }
            Some(LoadState::Failed(error)) => {
                println!("Failed to load shapes.png: {error:?}");
                assets_load_status.shapes = true;
                app_exit.write(AppExit::error());
            }
            _ => {}
        }
    }
}

fn render_sprites(
    _: On<AssetsLoaded>,
    mut commands: Commands,
    asset_handles: Res<AssetHandles>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let layout = TextureAtlasLayout::from_grid(UVec2::splat(16), 3, 2, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);

    commands.spawn((
        Sprite::from_atlas_image(
            asset_handles.shapes.clone(),
            TextureAtlas {
                layout: texture_atlas_layout.clone(),
                index: 0,
            },
        ),
        Transform::from_xyz(-100.0, 0.0, 0.0).with_scale(Vec3::splat(3.0)),
        AtlasIndexTarget {},
    ));

    commands.spawn((
        Sprite::from_atlas_image(
            asset_handles.shapes.clone(),
            TextureAtlas {
                layout: texture_atlas_layout,
                index: 3,
            },
        ),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(3.0)),
    ));
}

fn handle_inputs(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Sprite, With<AtlasIndexTarget>>,
) {
    for mut sprite in &mut query {
        let Some(atlas) = &mut sprite.texture_atlas else {
            continue;
        };

        if keyboard.just_pressed(KeyCode::KeyH) {
            atlas.index = (atlas.index + (NUM_IMAGES - 1)) % NUM_IMAGES;
        }

        if keyboard.just_pressed(KeyCode::KeyL) {
            atlas.index = (atlas.index + 1) % NUM_IMAGES;
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<AssetsLoadStatus>()
        .add_observer(render_sprites)
        .add_systems(Startup, (load_assets, setup_camera))
        .add_systems(
            Update,
            (check_asset_loading, handle_inputs, exit_application),
        )
        .run();
}
