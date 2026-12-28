use bevy::{DefaultPlugins, app::App, state::app::AppExtStates};

mod assets;
pub mod game;
pub mod state;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<state::AppState>()
        .add_plugins(assets::GameAssetsPlugin)
        .run();
}
