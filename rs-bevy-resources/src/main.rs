use bevy::{
    DefaultPlugins,
    app::{App, AppExit, Update},
    ecs::{
        message::MessageWriter,
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Res, ResMut},
    },
};

#[derive(Resource)]
struct Counter {
    value: u32,
}

fn increment_counter(mut counter: ResMut<Counter>) {
    counter.value += 1;
}

fn read_counter(counter: Res<Counter>, mut app_exit: MessageWriter<AppExit>) {
    println!("Counter value: {}", counter.value);

    if counter.value == 7 {
        app_exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(Counter { value: 0 })
        .add_systems(Update, (increment_counter, read_counter).chain())
        .run();
}
