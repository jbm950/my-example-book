use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Startup, Update},
    camera::Camera2d,
    color::Color,
    ecs::{
        hierarchy::ChildOf,
        message::Messages,
        system::{Commands, Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode},
    ui::{BackgroundColor, FlexDirection, Node, Val, widget::Text},
};

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    let root = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            ..Default::default()
        })
        .id();

    commands.spawn((
        Text::new("Window 1 - Green"),
        Node {
            width: Val::Percent(50.0),
            height: Val::Percent(100.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgb(0.0, 1.0, 0.0)),
        ChildOf(root),
    ));

    let right_container = commands
        .spawn((
            Node {
                width: Val::Percent(50.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();

    commands.spawn((
        Text::new("Window 2 - Red"),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(50.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgb(1.0, 0.0, 0.0)),
        ChildOf(right_container),
    ));

    commands.spawn((
        Text::new("Window 3 - Purple"),
        Node {
            width: Val::Percent(100.0),
            // Fixed height.
            height: Val::Px(40.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgb(1.0, 0.0, 1.0)),
        ChildOf(right_container),
    ));

    commands.spawn((
        Text::new("Window 4 - Blue"),
        Node {
            width: Val::Percent(100.0),
            // Can let it fill remaining space rather than specify a height
            // directly
            flex_grow: 1.0,
            ..Default::default()
        },
        BackgroundColor(Color::srgb(0.0, 0.0, 1.0)),
        ChildOf(right_container),
    ));
}

fn exit_application(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit: ResMut<Messages<AppExit>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        app_exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, exit_application)
        .run();
}
