use bevy::{
    app::{App, Update},
    ecs::{event::Event, observer::On, system::Commands},
};

#[derive(Event)]
struct Greeting {
    message: String,
}

fn send_greeting(mut commands: Commands) {
    commands.trigger(Greeting {
        message: "Hello from sender!".to_string(),
    });
}

fn receive_greeting(event: On<Greeting>) {
    println!("{}", event.message);
}

fn main() {
    App::new()
        .add_observer(receive_greeting)
        .add_systems(Update, send_greeting)
        .update();
}
