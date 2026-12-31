use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
    camera::{Camera2d, visibility::Visibility},
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        entity::Entity,
        observer::On,
        query::{Has, With},
        system::{Commands, Query},
    },
    picking::hover::Hovered,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, FlexDirection, InteractionDisabled, JustifyContent, Node,
        Pressed, Val, widget::Text,
    },
    ui_widgets::{Activate, Button, observe},
};

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const DISABLED_BUTTON: Color = Color::srgb(0.08, 0.08, 0.08);
const HOVERED_BUTTON: Color = Color::srgb(0.30, 0.30, 0.30);
const PRESSED_BUTTON: Color = Color::srgb(0.20, 0.50, 0.20);

fn setup_buttons(mut commands: Commands) {
    commands.spawn(Camera2d);

    let button1 = commands.spawn(target_button("Button 1")).id();
    let button2 = commands.spawn(target_button("Button 2")).id();
    let button3 = commands.spawn(target_button("Button 3")).id();

    let bottom_row = commands
        .spawn(button_row())
        .add_children(&[button1, button2, button3])
        .id();

    let top_row = commands
        .spawn((
            button_row(),
            children![
                (button("Toggle Visibility"), visibility_observer(button1)),
                (
                    button("Add/Remove"),
                    add_remove_observer(bottom_row, Some(button2))
                ),
                (button("Enable/Disable"), enabled_observer(button3))
            ],
        ))
        .id();

    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(15.0),
            ..Default::default()
        })
        .add_children(&[top_row, bottom_row]);
}

fn button(label: &'static str) -> impl Bundle {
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

fn target_button(label: &'static str) -> impl Bundle {
    (
        button(label),
        observe(move |_: On<Activate>| {
            println!("Clicked {label}!");
        }),
    )
}

fn visibility_observer(target: Entity) -> impl Bundle {
    observe(
        move |_: On<Activate>, mut visibility: Query<&mut Visibility>| {
            if let Ok(mut visibility) = visibility.get_mut(target) {
                visibility.toggle_inherited_hidden();
            }
        },
    )
}

fn add_remove_observer(row: Entity, mut target: Option<Entity>) -> impl Bundle {
    observe(move |_: On<Activate>, mut commands: Commands| {
        if let Some(entity) = target.take() {
            commands.entity(entity).despawn();
        } else {
            let entity = commands.spawn(target_button("Button 2")).id();
            commands.entity(row).insert_child(1, entity);
            target = Some(entity);
        }
    })
}

fn enabled_observer(target: Entity) -> impl Bundle {
    observe(
        move |_: On<Activate>,
              mut commands: Commands,
              disabled: Query<(), With<InteractionDisabled>>| {
            if disabled.contains(target) {
                commands.entity(target).remove::<InteractionDisabled>();
            } else {
                commands.entity(target).insert(InteractionDisabled);
            }
        },
    )
}

fn update_button_appearance(
    mut buttons: Query<
        (
            &Hovered,
            Has<Pressed>,
            Has<InteractionDisabled>,
            &mut BackgroundColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, disabled, mut background) in &mut buttons {
        background.0 = if disabled {
            DISABLED_BUTTON
        } else if pressed {
            PRESSED_BUTTON
        } else if hovered.get() {
            HOVERED_BUTTON
        } else {
            NORMAL_BUTTON
        };
    }
}

fn button_row() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: Val::Px(15.0),
        ..Default::default()
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_buttons)
        .add_systems(Update, update_button_appearance)
        .run();
}
