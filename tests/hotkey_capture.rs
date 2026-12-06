use egui::{Event, Key, Modifiers};
use std::collections::HashSet;

use toastbar::settings::capture_hotkey;

fn held(keys: &[Key]) -> HashSet<Key> {
    keys.iter().copied().collect()
}

fn key_event(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

#[test]
fn ctrl_alt_plus_letter_keeps_all_held_modifiers() {
    let keys = held(&[Key::ControlLeft, Key::AltLeft, Key::T]);
    let (mods, key) = capture_hotkey(&keys, &[]);
    assert_eq!(key, Some(Key::T));
    assert_eq!(mods, 0x03);
}

#[test]
fn right_hand_modifiers_are_detected() {
    let keys = held(&[Key::ControlRight, Key::AltRight, Key::G]);
    let (mods, key) = capture_hotkey(&keys, &[]);
    assert_eq!(key, Some(Key::G));
    assert_eq!(mods, 0x03);
}

#[test]
fn shift_combination_uses_shift_bit() {
    let keys = held(&[Key::ShiftLeft, Key::Enter]);
    let (mods, key) = capture_hotkey(&keys, &[]);
    assert_eq!(key, Some(Key::Enter));
    assert_eq!(mods, 0x04);
}

#[test]
fn modifiers_without_main_key_do_not_complete_capture() {
    let keys = held(&[Key::ControlLeft, Key::AltLeft]);
    let (mods, key) = capture_hotkey(&keys, &[]);
    assert_eq!(key, None);
    assert_eq!(mods, 0x03);
}

#[test]
fn plain_key_without_modifiers() {
    let keys = held(&[Key::Space]);
    let (mods, key) = capture_hotkey(&keys, &[]);
    assert_eq!(key, Some(Key::Space));
    assert_eq!(mods, 0x00);
}

#[test]
fn event_fallback_covers_press_and_release_within_one_frame() {
    let events = vec![
        key_event(Key::ControlLeft, true),
        key_event(Key::AltLeft, true),
        key_event(Key::T, true),
        key_event(Key::T, false),
        key_event(Key::AltLeft, false),
        key_event(Key::ControlLeft, false),
    ];
    let (mods, key) = capture_hotkey(&HashSet::new(), &events);
    assert_eq!(key, Some(Key::T));
    assert_eq!(mods, 0x00);
}

#[test]
fn escape_is_returned_so_caller_can_cancel() {
    let keys = held(&[Key::Escape]);
    let (_, key) = capture_hotkey(&keys, &[]);
    assert_eq!(key, Some(Key::Escape));
}