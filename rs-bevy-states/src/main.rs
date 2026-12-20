use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Update},
    ecs::{
        message::Messages,
        schedule::IntoScheduleConfigs,
        system::{Res, ResMut},
    },
    input::{ButtonInput, keyboard::KeyCode},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter, OnExit, States},
    },
};

#[derive(States, Debug, Default, Clone, Copy, Eq, Hash, PartialEq)]
enum AppState {
    #[default]
    State0,
    State1,
    State2,
    State3,
}

fn global_transitions(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut app_exit: ResMut<Messages<AppExit>>,
) {
    for key in keyboard.get_just_pressed() {
        match key {
            KeyCode::Escape => {
                app_exit.write(AppExit::Success);
            }
            KeyCode::Space => next_state.set(AppState::State0),
            KeyCode::KeyV => next_state.set(AppState::State1),
            _ => {} // Ignore other keys
        }
    }
}

fn state_1_transitions(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyN) {
        next_state.set(AppState::State2)
    }
}

fn state_2_transitions(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyN) {
        next_state.set(AppState::State3)
    }
}

fn state_3_transitions(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyN) {
        next_state.set(AppState::State1)
    }
}

fn state_0_enter() {
    println!("Entered State 0")
}

fn state_0_exit() {
    println!("Exited State 0")
}

fn state_1_enter() {
    println!("Entered State 1")
}

fn state_1_exit() {
    println!("Exited State 1")
}

fn state_2_enter() {
    println!("Entered State 2")
}

fn state_2_exit() {
    println!("Exited State 2")
}

fn state_3_enter() {
    println!("Entered State 3")
}

fn state_3_exit() {
    println!("Exited State 3")
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<AppState>()
        .add_systems(
            Update,
            (
                global_transitions,
                state_1_transitions.run_if(in_state(AppState::State1)),
                state_2_transitions.run_if(in_state(AppState::State2)),
                state_3_transitions.run_if(in_state(AppState::State3)),
            ),
        )
        .add_systems(OnEnter(AppState::State0), state_0_enter)
        .add_systems(OnExit(AppState::State0), state_0_exit)
        .add_systems(OnEnter(AppState::State1), state_1_enter)
        .add_systems(OnExit(AppState::State1), state_1_exit)
        .add_systems(OnEnter(AppState::State2), state_2_enter)
        .add_systems(OnExit(AppState::State2), state_2_exit)
        .add_systems(OnEnter(AppState::State3), state_3_enter)
        .add_systems(OnExit(AppState::State3), state_3_exit)
        .run();
}
