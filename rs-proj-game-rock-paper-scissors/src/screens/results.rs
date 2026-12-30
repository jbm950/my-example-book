use bevy::{
    app::Plugin,
    ecs::{
        bundle::Bundle,
        children,
        system::{Commands, Res},
    },
    state::{state::OnEnter, state_scoped::DespawnOnExit},
    ui::{AlignItems, FlexDirection, Node, Val},
    ui_widgets::observe,
};

use crate::{
    assets::GameAssets,
    game::{Choice, Outcome},
    screens::{CurrentRound, exit, play},
    state::AppState,
    ui::{choice_image, label, menu_button, screen_root_node},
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
        screen_root_node(),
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

    label(results_text)
}

fn choice_display(text: &'static str, choice: Choice, assets: &GameAssets) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(15.0),
            ..Default::default()
        },
        children![label(text), choice_image(assets, choice)],
    )
}
