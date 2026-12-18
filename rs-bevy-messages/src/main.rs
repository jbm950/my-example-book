use bevy::{
    app::{App, Update},
    ecs::{
        message::{Message, MessageReader, MessageWriter},
        schedule::IntoScheduleConfigs,
    },
};

#[derive(Message)]
struct Greeting {
    message: String,
}

fn send_greeting(mut writer: MessageWriter<Greeting>) {
    writer.write(Greeting {
        message: "Hello from sender!".to_string(),
    });
}

fn receive_greeting(mut reader: MessageReader<Greeting>) {
    for greeting in reader.read() {
        println!("{}", greeting.message);
    }
}

fn main() {
    App::new()
        .add_message::<Greeting>()
        .add_systems(Update, (send_greeting, receive_greeting).chain())
        .run();
}
