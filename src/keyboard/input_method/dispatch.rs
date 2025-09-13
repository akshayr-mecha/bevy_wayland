use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::GlobalListContents,
    protocol::{
        wl_registry::{self, WlRegistry},
        wl_seat::WlSeat,
    },
};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2,
    zwp_input_method_v2::{self, ZwpInputMethodV2},
};

use crate::prelude::InputMethodState;

impl Dispatch<WlRegistry, GlobalListContents> for InputMethodState {
    fn event(
        _: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        qh: &QueueHandle<InputMethodState>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            if interface == "wl_seat" {
                registry.bind::<WlSeat, (), InputMethodState>(name, version, qh, ());
            }
        }
    }
}

impl Dispatch<ZwpInputMethodV2, ()> for InputMethodState {
    fn event(
        state: &mut Self,
        _proxy: &ZwpInputMethodV2,
        event: <ZwpInputMethodV2 as wayland_client::Proxy>::Event,
        _data: &(),
        _conn: &wayland_client::Connection,
        _qhandle: &wayland_client::QueueHandle<Self>,
    ) {
        match event {
            zwp_input_method_v2::Event::Activate => {
                state.set_active(true);
            }
            zwp_input_method_v2::Event::Deactivate => {
                state.set_active(false);
            }
            zwp_input_method_v2::Event::SurroundingText {
                text,
                cursor,
                anchor,
            } => {
                state.set_surrounding_text(Some((text.to_string(), cursor, anchor)));
            }
            zwp_input_method_v2::Event::ContentType { hint, purpose } => {
                state.set_content_type((
                    if let Ok(hint) = hint.into_result() {
                        Some(hint)
                    } else {
                        None
                    },
                    if let Ok(purpose) = purpose.into_result() {
                        Some(purpose)
                    } else {
                        None
                    },
                ));
            }

            _ => {}
        }
    }
}

delegate_noop!(InputMethodState: ignore WlSeat);
delegate_noop!(InputMethodState: ignore ZwpInputMethodManagerV2);
