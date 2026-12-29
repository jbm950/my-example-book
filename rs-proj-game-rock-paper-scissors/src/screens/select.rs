use bevy::{
    app::Plugin,
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        observer::On,
        system::{Commands, Res, ResMut},
    },
    state::{
        state::{NextState, OnEnter},
        state_scoped::DespawnOnExit,
    },
    text::{FontSize, TextColor, TextFont},
    ui::{AlignItems, FlexDirection, JustifyContent, Node, Val, widget::Text},
    ui_widgets::{Activate, observe},
};

use crate::{
    assets::GameAssets,
    game::{Choice, Round},
    screens::CurrentRound,
    state::AppState,
    ui::choice_button,
};

pub(super) struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(AppState::Select), setup);
    }
}

fn setup(mut commands: Commands, assets: Res<GameAssets>) {
    commands.spawn((
        DespawnOnExit(AppState::Select),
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
            prompt_text(),
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(15.0),
                    ..Default::default()
                },
                children![
                    (choice_button(&assets, Choice::Rock), observe(select_rock)),
                    (choice_button(&assets, Choice::Paper), observe(select_paper)),
                    (
                        choice_button(&assets, Choice::Scissors),
                        observe(select_scissors)
                    ),
                ],
            )
        ],
    ));
}

fn prompt_text() -> impl Bundle {
    (
        Text::new("Make a selection!"),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
    )
}

fn select_rock(
    _activate: On<Activate>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    commands.insert_resource(CurrentRound(Round {
        player: Choice::Rock,
        computer: Choice::random(),
    }));

    next_state.set(AppState::Results);
}

fn select_paper(
    _activate: On<Activate>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    commands.insert_resource(CurrentRound(Round {
        player: Choice::Paper,
        computer: Choice::random(),
    }));

    next_state.set(AppState::Results);
}

fn select_scissors(
    _activate: On<Activate>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    commands.insert_resource(CurrentRound(Round {
        player: Choice::Scissors,
        computer: Choice::random(),
    }));

    next_state.set(AppState::Results);
}
