use crate::prelude::*;
use bevy::prelude::*;
use rustix::event::{PollFd, PollFlags, poll};

pub struct InputMethodPlugin;

impl Plugin for InputMethodPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let (state, event_queue) = init_input_method();
        app.insert_resource(state);
        app.insert_resource(InputMethodQueue(event_queue));
        app.add_systems(Update, dispatch_events);
    }
}

fn dispatch_events(mut state: ResMut<InputMethodState>, mut queue: ResMut<InputMethodQueue>) {
    queue.0.dispatch_pending(&mut state).unwrap();

    if let Some(r) = queue.0.prepare_read() {
        let fd = r.connection_fd();
        let pollfd = PollFd::new(&fd, PollFlags::IN);
        if poll(&mut [pollfd], 0).unwrap() > 0 {
            let _ = r.read();
            queue.0.dispatch_pending(&mut state).unwrap();
        }
    }
    // Flush outgoing messages
    let _ = queue.0.flush();
}
