use bevy::{
    app::{AppExit, Plugin, Update},
    asset::{AssetServer, Assets, Handle, LoadState},
    ecs::{
        message::MessageWriter,
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Res, ResMut},
    },
    image::{Image, TextureAtlasLayout},
    math::UVec2,
    state::{
        condition::in_state,
        state::{NextState, OnEnter},
    },
};
use tracing::error;

use crate::state::AppState;

pub struct GameAssetsPlugin;

impl Plugin for GameAssetsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(AppState::Loading), load_assets)
            .add_systems(Update, check_assets.run_if(in_state(AppState::Loading)));
    }
}

#[derive(Resource)]
pub struct GameAssets {
    pub sprites: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

fn load_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let layout = TextureAtlasLayout::from_grid(UVec2::splat(16), 3, 1, None, None);

    commands.insert_resource(GameAssets {
        sprites: asset_server.load("sprites/sprites.png"),
        layout: layouts.add(layout),
    });
}

fn check_assets(
    asset_server: Res<AssetServer>,
    assets: Res<GameAssets>,
    mut next_state: ResMut<NextState<AppState>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    match asset_server.get_load_state(assets.sprites.id()) {
        Some(LoadState::Loaded) => {
            next_state.set(AppState::Title);
        }
        Some(LoadState::Failed(error)) => {
            error!("Failed to load sprites: {error}");
            app_exit.write(AppExit::error());
        }
        _ => {}
    }
}
