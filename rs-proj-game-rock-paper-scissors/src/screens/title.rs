use bevy::{
    app::{AppExit, Plugin},
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        message::MessageWriter,
        observer::On,
        system::{Commands, ResMut},
    },
    state::{
        state::{NextState, OnEnter},
        state_scoped::DespawnOnExit,
    },
    text::{FontSize, TextColor, TextFont},
    ui::{AlignItems, FlexDirection, JustifyContent, Node, Val, widget::Text},
    ui_widgets::{Activate, observe},
};

use crate::{state::AppState, ui::menu_button};

pub(super) struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(AppState::Title), setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::Title),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(15.0),
            ..Default::default()
        },
        children![
            title_text(),
            (menu_button("Play"), observe(play)),
            (menu_button("Exit"), observe(exit))
        ],
    ));
}

fn title_text() -> impl Bundle {
    (
        Text::new("Rock, Paper, Scissors!"),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
    )
}

fn play(_activate: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::Select);
}

fn exit(_activate: On<Activate>, mut app_exit: MessageWriter<AppExit>) {
    app_exit.write(AppExit::Success);
}
