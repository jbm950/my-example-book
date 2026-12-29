use bevy::{DefaultPlugins, app::App, state::app::AppExtStates};

mod assets;
pub mod game;
mod screens;
pub mod state;
pub mod ui;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<state::AppState>()
        .add_plugins((assets::GameAssetsPlugin, screens::ScreensPlugin))
        .run();
}
