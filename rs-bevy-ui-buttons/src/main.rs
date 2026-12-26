use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
    camera::Camera2d,
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        observer::On,
        query::{Has, With},
        system::{Commands, Query},
    },
    picking::hover::Hovered,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, FlexDirection, JustifyContent, Node, Pressed, Val,
        widget::Text,
    },
    ui_widgets::{Activate, Button, observe},
};

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.30, 0.30, 0.30);
const PRESSED_BUTTON: Color = Color::srgb(0.20, 0.50, 0.20);

fn setup_buttons(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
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
            button("Button 1", "Clicked Button 1!"),
            button("Button 2", "Clicked Button 2!"),
        ],
    ));
}

fn button(label: &'static str, message: &'static str) -> impl Bundle {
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
        observe(move |_activate: On<Activate>| {
            println!("{}", message);
        }),
    )
}

fn update_button_appearance(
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

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_buttons)
        .add_systems(Update, update_button_appearance)
        .run();
}
