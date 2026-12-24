use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Startup, Update},
    camera::Camera2d,
    color::Color,
    ecs::{
        message::Messages,
        system::{Commands, Query, Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode},
    text::{FontSize, TextColor, TextFont},
    ui::{Node, PositionType, Val::Px, widget::Text},
};

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Text::new("Hello World!"),
        TextFont {
            font_size: FontSize::Px(40.0),
            ..Default::default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Px(20.0),
            left: Px(20.0),
            ..Default::default()
        },
    ));
}

fn update_text(keyboard: Res<ButtonInput<KeyCode>>, mut query: Query<&mut Text>) {
    if keyboard.just_pressed(KeyCode::Space) {
        let mut text = query.single_mut().unwrap();
        text.0 = "Space pressed!".to_string();
    }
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
        .add_systems(Update, (update_text, exit_application))
        .run();
}
