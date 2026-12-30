use bevy::{
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        query::{Has, With},
        system::Query,
    },
    image::TextureAtlas,
    picking::hover::Hovered,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, FlexDirection, JustifyContent, Node, Pressed, Val,
        widget::{ImageNode, Text},
    },
    ui_widgets::Button,
};

use crate::{assets::GameAssets, game::Choice};

pub fn label(text: &'static str) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(24.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
    )
}

pub fn screen_root_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: Val::Px(15.0),
        ..Default::default()
    }
}

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.30, 0.30, 0.30);
const PRESSED_BUTTON: Color = Color::srgb(0.20, 0.50, 0.20);

pub fn menu_button(text: &'static str) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            width: Val::Px(200.0),
            height: Val::Px(60.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..Default::default()
        },
        BackgroundColor(NORMAL_BUTTON),
        children![label(text)],
    )
}

pub fn choice_button(assets: &GameAssets, choice: Choice) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            width: Val::Px(120.0),
            height: Val::Px(120.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..Default::default()
        },
        BackgroundColor(NORMAL_BUTTON),
        children![choice_image(assets, choice)],
    )
}

pub fn choice_image(assets: &GameAssets, choice: Choice) -> impl Bundle {
    let index = match choice {
        Choice::Scissors => 0,
        Choice::Rock => 1,
        Choice::Paper => 2,
    };

    (
        ImageNode::from_atlas_image(
            assets.sprites.clone(),
            TextureAtlas {
                layout: assets.layout.clone(),
                index,
            },
        ),
        Node {
            width: Val::Px(96.0),
            height: Val::Px(96.0),
            ..Default::default()
        },
    )
}

pub fn update_button_appearance(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, mut background) in &mut buttons {
        background.0 = if pressed {
            PRESSED_BUTTON
        } else if hovered.get() {
            HOVERED_BUTTON
        } else {
            NORMAL_BUTTON
        };
    }
}
