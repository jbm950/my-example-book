use bevy::{
    app::{Plugin, Startup, Update},
    camera::Camera2d,
    ecs::system::Commands,
};

use crate::ui::update_button_appearance;

mod title;

pub struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_camera)
            .add_plugins(title::TitlePlugin)
            .add_systems(Update, update_button_appearance);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
