use std::time::Duration;

use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Update},
    ecs::{
        message::MessageWriter,
        resource::Resource,
        system::{Res, ResMut},
    },
    time::{Time, Timer, TimerMode},
};

#[derive(Resource)]
struct IntervalTimer(Timer);

fn check_time(
    time: Res<Time>,
    mut timer: ResMut<IntervalTimer>,
    mut app_exit: MessageWriter<AppExit>,
) {
    timer.0.tick(time.delta());

    if timer.0.just_finished() {
        let app_elapsed = time.elapsed_secs();
        println!(
            "Interval Reached! Application Elapsed: {} seconds",
            app_elapsed
        );

        if app_elapsed >= 5.0 {
            app_exit.write(AppExit::Success);
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(IntervalTimer(Timer::new(
            Duration::from_secs(1),
            TimerMode::Repeating,
        )))
        .add_systems(Update, check_time)
        .run();
}
