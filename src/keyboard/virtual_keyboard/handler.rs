use bevy::prelude::*;
use enumflags2::{BitFlag, BitFlags, bitflags};
use wayland_client::{
    Connection, EventQueue, globals,
    protocol::{
        wl_keyboard::{self, KeyState},
        wl_seat::WlSeat,
    },
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};
use xkbcommon::xkb::{Context, Keycode, Keymap, Keysym, STATE_LAYOUT_EFFECTIVE, State};

use super::dispatch::{get_keymap_as_file, init_xkb_objects};
use std::os::fd::AsFd;

const LEFT_SHIFT: i32 = 42;
const ALTGR: i32 = 100;

#[bitflags]
#[derive(PartialEq, Eq, Copy, Clone)]
#[repr(u32)]
// Modifiers passed to the virtual_keyboard protocol. They are based on
// wayland's wl_keyboard, which doesn't document them.
enum Modifiers {
    Shift = 1,
    CapsLock = 2,
    Ctrl = 4,
    Alt = 8,
    Super = 64,
    AltGr = 128,
}

pub struct VirtualKeyboardState {
    pub(crate) virtual_keyboard: ZwpVirtualKeyboardV1,
    pub(crate) mods: u32,
    pub(crate) xkb_context: Context,
    pub(crate) xkb_keymap: Keymap,
    pub(crate) xkb_state: State,
}

impl VirtualKeyboardState {
    pub fn new(
        virtual_keyboard: ZwpVirtualKeyboardV1,
        xkb_context: Context,
        xkb_keymap: Keymap,
        xkb_state: State,
    ) -> Self {
        Self {
            virtual_keyboard,
            mods: Modifiers::empty().bits(),
            xkb_context,
            xkb_keymap,
            xkb_state,
        }
    }
}

impl Drop for VirtualKeyboardState {
    fn drop(&mut self) {
        self.virtual_keyboard.destroy();
    }
}

impl VirtualKeyboardState {
    // Keycode mappings as can be found in the file `/usr/include/linux/input-event-codes.h`.
    fn get_modifier_from_keycode(&self, keycode: i32) -> Option<Modifiers> {
        match keycode {
            LEFT_SHIFT | 54 => Some(Modifiers::Shift), // left and right Shift
            58 => Some(Modifiers::CapsLock),
            29 | 97 => Some(Modifiers::Ctrl), // left and right Ctrl
            56 => Some(Modifiers::Alt),
            125 | 126 => Some(Modifiers::Super), // left and right Super
            ALTGR => Some(Modifiers::AltGr),
            _ => None,
        }
    }

    fn get_keycode_from_keysym(&self, keysym: Keysym) -> Option<(u32, u32)> {
        const EVDEV_OFFSET: u32 = 8;
        let layout = self.xkb_state.serialize_layout(STATE_LAYOUT_EFFECTIVE);
        let max_keycode = self.xkb_keymap.max_keycode();
        for keycode in (self.xkb_keymap.min_keycode().raw()..max_keycode.raw()).map(Keycode::new) {
            let n_levels = self.xkb_keymap.num_levels_for_key(keycode, layout);
            for level in 0..n_levels {
                let syms = self
                    .xkb_keymap
                    .key_get_syms_by_level(keycode, layout, level);
                for sym in syms {
                    if *sym == keysym {
                        return Some((u32::from(keycode) - EVDEV_OFFSET, level));
                    }
                }
            }
        }
        None
    }
    pub fn notify_keyboard_keycode(&mut self, keycode: i32, state: u32) {
        let pressed_key: u32 = KeyState::Pressed.into();
        match self.get_modifier_from_keycode(keycode) {
            // Caps lock is managed differently as it's the only
            // modifier key that is still active after being released
            Some(Modifiers::CapsLock) => {
                if state == pressed_key {
                    self.mods ^= BitFlags::from_flag(Modifiers::CapsLock).bits();
                    self.virtual_keyboard.modifiers(self.mods, 0, 0, 0)
                }
            }
            // Other modifier keys
            Some(modifier) => {
                if state == pressed_key {
                    self.mods |= BitFlags::from_flag(modifier).bits()
                } else {
                    self.mods &= !BitFlags::from_flag(modifier).bits()
                }
                self.virtual_keyboard.modifiers(self.mods, 0, 0, 0)
            }
            // non-modifier key
            _ => {
                println!("sent keyboard event");
                self.virtual_keyboard.key(100, keycode as u32, state)
            }
        }
    }

    pub fn notify_keyboard_keysym(&mut self, keysym: i32, state: u32) {
        if let Some((keycode, level)) = self.get_keycode_from_keysym(Keysym::new(keysym as u32)) {
            match level {
                0 => {}
                1 => self.notify_keyboard_keycode(LEFT_SHIFT, state),
                2 => self.notify_keyboard_keycode(ALTGR, state),
                _ => println!(
                    "Received unsupported key level during keysym conversion: {}",
                    level
                ),
            }
            self.notify_keyboard_keycode(keycode as i32, state);
        } else {
            println!("Could not find keycode for keysym: {}", keysym);
        }
    }
}

#[derive(Resource)]
pub struct VirtualKeyboardQueue(pub EventQueue<VirtualKeyboardState>);

pub fn init_virtual_keyboard() -> (VirtualKeyboardState, EventQueue<VirtualKeyboardState>) {
    let conn = Connection::connect_to_env()
        .map_err(|_| "could not connect to wayland socket, try setting WAYLAND_DISPLAY.")
        .unwrap();

    let (globals, mut event_queue) =
        globals::registry_queue_init::<VirtualKeyboardState>(&conn).unwrap();

    let qh = event_queue.handle();

    let virtual_keyboard_manager = globals
        .bind::<ZwpVirtualKeyboardManagerV1, _, _>(&qh, 1..=1, ())
        .map_err(|_| "compositor does not implement virtual keyboard (v1).")
        .unwrap();

    let seat = globals
        .bind::<WlSeat, _, _>(&qh, 7..=9, ())
        .map_err(|_| "failed to retrieve the seat from global.")
        .unwrap();

    let virtual_keyboard = virtual_keyboard_manager.create_virtual_keyboard(&seat, &qh, ());

    let (xkb_context, xkb_keymap, xkb_state) = init_xkb_objects();
    let (file, size) = get_keymap_as_file(&xkb_state);
    virtual_keyboard.keymap(wl_keyboard::KeymapFormat::XkbV1.into(), file.as_fd(), size);

    let mut state = VirtualKeyboardState::new(virtual_keyboard, xkb_context, xkb_keymap, xkb_state);

    let _ = event_queue.roundtrip(&mut state);

    (state, event_queue)
}
