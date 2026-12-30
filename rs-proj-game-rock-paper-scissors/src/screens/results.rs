use bevy::{
    app::{AppExit, Plugin},
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        message::MessageWriter,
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
    game::{Choice, Outcome},
    screens::CurrentRound,
    state::AppState,
    ui::{choice_image, menu_button},
};

pub(super) struct ResultsPlugin;

impl Plugin for ResultsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(AppState::Results), setup);
    }
}

fn setup(mut commands: Commands, current_round: Res<CurrentRound>, assets: Res<GameAssets>) {
    commands.spawn((
        DespawnOnExit(AppState::Results),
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
            results_display(&current_round, &assets),
            (menu_button("Play again?"), observe(play)),
            (menu_button("Exit"), observe(exit))
        ],
    ));
}

fn results_display(current_round: &CurrentRound, assets: &GameAssets) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(15.0),
            ..Default::default()
        },
        children![
            results_text(current_round.0.outcome()),
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(30.0),
                    ..Default::default()
                },
                children![
                    choice_display("Player:", current_round.0.player, assets),
                    choice_display("Computer:", current_round.0.computer, assets)
                ],
            ),
        ],
    )
}

fn results_text(outcome: Outcome) -> impl Bundle {
    let results_text = match outcome {
        Outcome::Win => "You Won!",
        Outcome::Lose => "You Lost!",
        Outcome::Tie => "It was a Tie!",
    };

    (
        Text::new(results_text),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
    )
}

fn choice_display(label: &'static str, choice: Choice, assets: &GameAssets) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(15.0),
            ..Default::default()
        },
        children![
            (
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..Default::default()
                },
                TextColor(Color::WHITE),
            ),
            choice_image(assets, choice)
        ],
    )
}

fn play(_activate: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::Select);
}

fn exit(_activate: On<Activate>, mut app_exit: MessageWriter<AppExit>) {
    app_exit.write(AppExit::Success);
}
