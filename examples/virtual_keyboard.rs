use std::time::Duration;

use bevy::{prelude::*, window::WindowResolution, winit::WinitPlugin};
use bevy_wayland::prelude::{virtual_keyboard::VirtualKeyboardState, *};
use wayland_client::protocol::wl_keyboard::KeyState;
use xkbcommon::xkb::{KEYSYM_NO_FLAGS, Keysym, KeysymFlags, keysym_from_name};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .build()
                .disable::<WinitPlugin>()
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(540.0, 300.0),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
            WaylandPlugin,
        ))
        .add_systems(Startup, setup)
        .add_plugins(VirtualKeyboardPlugin)
        // System to exit on Escape key press
        .add_systems(Update, exit_on_esc)
        .add_systems(Startup, setup)
        .add_observer(global_click)
        .run();
}

fn exit_on_esc(keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::Escape) {
        std::process::exit(0);
    }
}

#[derive(Component)]
struct RootNode;

#[derive(Component)]
struct TextNode;

fn setup(mut commands: Commands, assets: Res<AssetServer>, windows: Query<Entity, With<Window>>) {
    for entity in &windows {
        commands.entity(entity).insert((LayerShellSettings {
            anchor: Anchor::BOTTOM,
            layer: Layer::Top,
            keyboard_interactivity: KeyboardInteractivity::None,
            ..Default::default()
        },));
    }
    // ui camera
    commands.spawn(Camera2d);
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::WHITE),
        RootNode,
        children![(
            Text::new("Click anywhere to send 'A' keyboard event"),
            TextColor(Color::BLACK),
            TextNode
        )],
    ));
}

fn global_click(
    mut trigger: Trigger<Pointer<Click>>,
    q_click_area: Query<(), Or<(With<RootNode>, With<TextNode>)>>,
    mut virtual_keyboard_state: NonSendMut<VirtualKeyboardState>,
) {
    if let Ok(()) = q_click_area.get(trigger.target) {
        trigger.propagate(false);
        virtual_keyboard_state.notify_keyboard_keysym(
            Keysym::from_char('A').raw() as i32,
            KeyState::Pressed.into(),
        );
        virtual_keyboard_state.notify_keyboard_keysym(
            Keysym::from_char('A').raw() as i32,
            KeyState::Released.into(),
        );
    }
}
