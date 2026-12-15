use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Update},
    ecs::{
        message::Messages,
        system::{Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode},
};

fn print_keys(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit: ResMut<Messages<AppExit>>) {
    // Initial press
    for key in keyboard.get_just_pressed() {
        match key {
            KeyCode::Escape => {
                app_exit.write(AppExit::Success);
            }
            KeyCode::KeyW => println!("W just pressed"),
            KeyCode::KeyS => println!("S just pressed"),
            _ => {}, // Ignore other keys
        }
    }

    // Held Keys
    for key in keyboard.get_pressed() {
        match key {
            KeyCode::KeyW => println!("W held"),
            KeyCode::KeyS => println!("S held"),
            _ => {}, // Ignore other keys
        }
    }

    // Trigger on release
    for key in keyboard.get_just_released() {
        match key {
            KeyCode::KeyW => println!("W released"),
            KeyCode::KeyS => println!("S released"),
            _ => {}, // Ignore other keys
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Update, print_keys)
        .run();
}
