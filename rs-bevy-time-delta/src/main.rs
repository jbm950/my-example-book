use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Update},
    ecs::{
        message::MessageWriter,
        resource::Resource,
        system::{Res, ResMut},
    },
    time::Time,
};

#[derive(Resource)]
struct TimeAccumulator {
    elapsed: f32,
    interval: f32, // Seconds
}

fn check_time(
    time: Res<Time>,
    mut accumulator: ResMut<TimeAccumulator>,
    mut app_exit: MessageWriter<AppExit>,
) {
    accumulator.elapsed += time.delta_secs();

    while accumulator.elapsed >= accumulator.interval {
        accumulator.elapsed -= accumulator.interval;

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
        .insert_resource(TimeAccumulator {
            elapsed: 0.0,
            interval: 1.0,
        })
        .add_systems(Update, check_time)
        .run();
}
