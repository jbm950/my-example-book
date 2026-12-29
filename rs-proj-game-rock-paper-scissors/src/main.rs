use bevy::{
    DefaultPlugins,
    app::{App, PluginGroup},
    image::ImagePlugin,
    state::app::AppExtStates,
};

mod assets;
pub mod game;
mod screens;
pub mod state;
pub mod ui;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .init_state::<state::AppState>()
        .add_plugins((assets::GameAssetsPlugin, screens::ScreensPlugin))
        .run();
}
