use bevy::{
    app::Plugin,
    ecs::{children, system::Commands},
    state::{state::OnEnter, state_scoped::DespawnOnExit},
    ui_widgets::observe,
};

use crate::{
    screens::{exit, play},
    state::AppState,
    ui::{label, menu_button, screen_root_node},
};

pub(super) struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(AppState::Title), setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::Title),
        screen_root_node(),
        children![
            label("Rock, Paper, Scissors!"),
            (menu_button("Play"), observe(play)),
            (menu_button("Exit"), observe(exit))
        ],
    ));
}
