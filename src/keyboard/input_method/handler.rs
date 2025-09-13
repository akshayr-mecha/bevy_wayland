use bevy::prelude::*;
use std::fmt::Debug;
use wayland_backend::protocol::WEnumError;
use wayland_client::{
    Connection, EventQueue, globals,
    protocol::{wl_output::WlOutput, wl_seat::WlSeat},
};
pub use wayland_protocols::wp::text_input::zv3::client::zwp_text_input_v3::{
    ChangeCause, ContentHint, ContentPurpose,
};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2, zwp_input_method_v2::ZwpInputMethodV2,
};

#[derive(Resource)]
pub struct InputMethodState {
    input_method: ZwpInputMethodV2,
    active: bool,
    content_type: (Option<ContentHint>, Option<ContentPurpose>),
    surrounding_text: Option<(String, u32, u32)>,
}

impl Debug for InputMethodState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputMethodState")
            .field("active", &self.active)
            .field("content_type", &self.content_type)
            .field("surrounding_text", &self.surrounding_text)
            .finish()
    }
}

impl InputMethodState {
    pub fn new(input_method: ZwpInputMethodV2) -> Self {
        Self {
            input_method,
            active: false,
            content_type: (None, None),
            surrounding_text: None,
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn set_content_type(
        &mut self,
        content_type: (Option<ContentHint>, Option<ContentPurpose>),
    ) {
        self.content_type = content_type;
    }

    pub fn set_surrounding_text(&mut self, text: Option<(String, u32, u32)>) {
        self.surrounding_text = text;
    }
}

#[derive(Debug)]
pub enum InputMethodEvent {
    Activate,
    Deactivate,
    Done,
    SurroundingText {
        text: String,
        cursor: u32,
        anchor: u32,
    },
    TextChangeCause {
        cause: Result<ChangeCause, WEnumError>,
    },
    ContentType {
        hint: Result<ContentHint, WEnumError>,
        purpose: Result<ContentPurpose, WEnumError>,
    },
    Unavailable,
}

#[derive(Resource)]
pub struct InputMethodQueue(pub EventQueue<InputMethodState>);

pub fn init_input_method() -> (InputMethodState, EventQueue<InputMethodState>) {
    let conn = Connection::connect_to_env()
        .map_err(|_| "could not connect to wayland socket, try setting WAYLAND_DISPLAY.")
        .unwrap();

    let (globals, mut event_queue) =
        globals::registry_queue_init::<InputMethodState>(&conn).unwrap();

    let qh = event_queue.handle();

    let input_method_manager = globals
        .bind::<ZwpInputMethodManagerV2, _, _>(&qh, 1..=1, ())
        .map_err(|_| "compositor does not implement input method (v2).")
        .unwrap();

    let seat = globals
        .bind::<WlSeat, _, _>(&qh, 1..=1, ())
        .map_err(|_| "failed to retrieve the seat from global.")
        .unwrap();

    let input_method = input_method_manager.get_input_method(&seat, &qh, ());

    println!("input method {:?}", input_method);

    let mut state = InputMethodState::new(input_method);

    let _ = event_queue.roundtrip(&mut state);

    (state, event_queue)
}
