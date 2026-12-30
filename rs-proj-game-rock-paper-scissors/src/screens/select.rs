use bevy::{
    app::Plugin,
    ecs::{
        children,
        observer::On,
        system::{Commands, Res, ResMut},
    },
    state::{
        state::{NextState, OnEnter},
        state_scoped::DespawnOnExit,
    },
    ui::{FlexDirection, Node, Val},
    ui_widgets::{Activate, observe},
};

use crate::{
    assets::GameAssets,
    game::{Choice, Round},
    screens::CurrentRound,
    state::AppState,
    ui::{choice_button, label, screen_root_node},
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
        screen_root_node(),
        children![
            label("Make a selection!"),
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

fn select_rock(
    _activate: On<Activate>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    start_round(Choice::Rock, &mut commands, &mut next_state);
}

fn select_paper(
    _activate: On<Activate>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    start_round(Choice::Paper, &mut commands, &mut next_state);
}

fn select_scissors(
    _activate: On<Activate>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    start_round(Choice::Scissors, &mut commands, &mut next_state);
}

fn start_round(player: Choice, commands: &mut Commands, next_state: &mut NextState<AppState>) {
    commands.insert_resource(CurrentRound(Round {
        player,
        computer: Choice::random(),
    }));

    next_state.set(AppState::Results);
}
