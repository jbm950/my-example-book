use bevy::{
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        query::{Has, With},
        system::Query,
    },
    picking::hover::Hovered,
    text::{FontSize, TextColor, TextFont},
    ui::{AlignItems, BackgroundColor, JustifyContent, Node, Pressed, Val, widget::Text},
    ui_widgets::Button,
};

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.30, 0.30, 0.30);
const PRESSED_BUTTON: Color = Color::srgb(0.20, 0.50, 0.20);

pub fn button(label: &'static str) -> impl Bundle {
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
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..Default::default()
            },
            TextColor(Color::WHITE),
        )],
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
