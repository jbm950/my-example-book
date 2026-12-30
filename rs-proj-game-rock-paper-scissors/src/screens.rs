use bevy::{
    app::{AppExit, Plugin, Startup, Update},
    camera::Camera2d,
    ecs::{
        message::MessageWriter,
        observer::On,
        resource::Resource,
        system::{Commands, ResMut},
    },
    state::state::NextState,
    ui_widgets::Activate,
};

use crate::{game::Round, state::AppState, ui::update_button_appearance};

mod results;
mod select;
mod title;

pub struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_camera)
            .add_plugins((
                title::TitlePlugin,
                select::SelectPlugin,
                results::ResultsPlugin,
            ))
            .add_systems(Update, update_button_appearance);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

#[derive(Resource)]
struct CurrentRound(Round);

fn play(_activate: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::Select);
}

fn exit(_activate: On<Activate>, mut app_exit: MessageWriter<AppExit>) {
    app_exit.write(AppExit::Success);
}
