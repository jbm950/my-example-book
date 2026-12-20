use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Plugin, Startup, Update},
    ecs::{
        component::Component,
        message::Messages,
        query::{Added, Changed},
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode},
};

fn exit_application(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit: ResMut<Messages<AppExit>>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        app_exit.write(AppExit::Success);
    }
}

struct CounterPlugin;

impl Plugin for CounterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_initial_counter).add_systems(
            Update,
            (
                spawn_counter,
                increment_counter,
                fake_increment,
                detect_added,
                detect_changed,
            )
                .chain(),
        );
    }
}

#[derive(Component)]
struct Counter {
    value: u32,
}

fn setup_initial_counter(mut commands: Commands) {
    commands.spawn(Counter { value: 0 });
}

fn spawn_counter(keyboard: Res<ButtonInput<KeyCode>>, mut commands: Commands) {
    if keyboard.just_pressed(KeyCode::KeyN) {
        commands.spawn(Counter { value: 0 });
    }
}

fn increment_counter(keyboard: Res<ButtonInput<KeyCode>>, mut query: Query<&mut Counter>) {
    if keyboard.just_pressed(KeyCode::Space) {
        for mut counter in &mut query {
            counter.value += 1;
        }
    }
}

// Change detection works on components who were mutably accessed rather than detecting values
// actually changing
fn fake_increment(keyboard: Res<ButtonInput<KeyCode>>, mut query: Query<&mut Counter>) {
    if keyboard.just_pressed(KeyCode::KeyF) {
        for mut counter in &mut query {
            counter.value += 0;
        }
    }
}

// Detects newly added components
fn detect_added(query: Query<&Counter, Added<Counter>>) {
    for counter in &query {
        println!("Counter added: value: {}", counter.value);
    }
}

// Detects newly added or modified components
fn detect_changed(query: Query<&Counter, Changed<Counter>>) {
    for counter in &query {
        println!("Counter changed: value: {}", counter.value);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(CounterPlugin)
        .add_systems(Update, exit_application)
        .run();
}
