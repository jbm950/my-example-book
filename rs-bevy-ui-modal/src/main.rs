use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
    camera::Camera2d,
    color::Color,
    ecs::{
        bundle::Bundle,
        children,
        component::Component,
        observer::On,
        query::{Has, With},
        resource::Resource,
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res, ResMut, Single},
    },
    input_focus::tab_navigation::TabIndex,
    picking::hover::Hovered,
    text::{FontSize, TextColor, TextFont},
    ui::{
        AlignItems, BackgroundColor, FlexDirection, GlobalZIndex, JustifyContent, Node,
        PositionType, Pressed, Val, widget::Text,
    },
    ui_widgets::{Activate, Button, ModalDialog, ModalDialogBarrier, observe},
};

#[derive(Resource, Default)]
struct Counter(i32);

#[derive(Component)]
struct CounterText;

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.30, 0.30, 0.30);
const PRESSED_BUTTON: Color = Color::srgb(0.20, 0.50, 0.20);

fn setup_screen(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..Default::default()
        },
        children![
            (
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..Default::default()
                },
                children![
                    (
                        button("Increment"),
                        observe(|_: On<Activate>, mut counter: ResMut<Counter>| { counter.0 += 1 })
                    ),
                    (
                        CounterText,
                        Text::new("0"),
                        TextFont {
                            font_size: FontSize::Px(24.0),
                            ..Default::default()
                        }
                    ),
                    (
                        button("Decrement"),
                        observe(|_: On<Activate>, mut counter: ResMut<Counter>| { counter.0 -= 1 })
                    )
                ]
            ),
            (button("Pause"), observe(spawn_popup))
        ],
    ));
}

fn button(label: &'static str) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            width: Val::Px(200.0),
            height: Val::Px(60.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..Default::default()
        },
        BackgroundColor(NORMAL_BUTTON),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..Default::default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

fn update_button_appearance(
    mut buttons: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for (hovered, pressed, mut background) in &mut buttons {
        background.0 = if pressed {
            PRESSED_BUTTON
        } else if hovered.get() {
            HOVERED_BUTTON
        } else {
            NORMAL_BUTTON
        };
    }
}

fn update_counter_text(mut text: Single<&mut Text, With<CounterText>>, counter: Res<Counter>) {
    text.0 = counter.0.to_string();
}

fn spawn_popup(_: On<Activate>, mut commands: Commands) {
    let barrier = commands.spawn_empty().id();

    commands.entity(barrier).insert((
        ModalDialogBarrier,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..Default::default()
        },
        GlobalZIndex(10),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        children![(
            ModalDialog,
            Node {
                width: Val::Px(300.0),
                height: Val::Px(200.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(15.0),
                ..Default::default()
            },
            BackgroundColor(Color::srgb(0.2, 0.2, 0.25)),
            children![
                (
                    Text::new("Paused"),
                    TextFont {
                        font_size: FontSize::Px(24.0),
                        ..Default::default()
                    },
                    TextColor(Color::WHITE)
                ),
                (
                    button("Resume"),
                    TabIndex(0),
                    observe(move |_: On<Activate>, mut commands: Commands| {
                        commands.entity(barrier).despawn();
                    })
                )
            ],
        )],
    ));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<Counter>()
        .add_systems(Startup, setup_screen)
        .add_systems(Update, update_button_appearance)
        .add_systems(
            Update,
            update_counter_text.run_if(resource_changed::<Counter>),
        )
        .run();
}
