use super::handler::init_virtual_keyboard;
use super::handler::{VirtualKeyboardQueue, VirtualKeyboardState};
use bevy::prelude::*;
pub struct VirtualKeyboardPlugin;

impl Plugin for VirtualKeyboardPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let (state, event_queue) = init_virtual_keyboard();
        app.insert_non_send_resource(state);
        app.insert_resource(VirtualKeyboardQueue(event_queue));
        app.add_systems(Update, dispatch_events);
    }
}

fn dispatch_events(
    mut state: NonSendMut<VirtualKeyboardState>,
    mut queue: ResMut<VirtualKeyboardQueue>,
) {
    queue.0.dispatch_pending(&mut state).unwrap();
    let _ = queue.0.flush().expect("wayland connection closed");
}
