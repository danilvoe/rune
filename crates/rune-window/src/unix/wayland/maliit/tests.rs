//! Unit tests for the Maliit input-context state machine.

use rune_dbus::Value;

use crate::event::{ElementState, Ime, WindowEvent};
use crate::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use crate::window::{ImePurpose, WindowId};

use super::machine::{
    Effect, InputEvent, MaliitMachine, MaliitTarget, ServerCall, qt_key_event, state_information,
    utf16_cursor_range,
};

fn target(id: u64, cursor: Option<(i32, i32, i32, i32)>) -> MaliitTarget {
    MaliitTarget {
        window_id: WindowId(id),
        purpose: ImePurpose::Normal,
        cursor,
        reset: false,
    }
}

fn events(effects: &[Effect]) -> Vec<(WindowId, WindowEvent)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Event(wid, event) => Some((*wid, event.clone())),
            Effect::Call(_) => None,
        })
        .collect()
}

#[test]
fn activate_updates_and_shows_on_first_focus() {
    let mut machine = MaliitMachine::new();
    let effects = machine.step(InputEvent::Sync(Some(target(1, Some((10, 20, 30, 40))))));
    assert!(machine.is_active());
    assert!(matches!(effects[0], Effect::Call(ServerCall::Activate)));
    match &effects[1] {
        Effect::Call(ServerCall::UpdateWidget { info, focus_changed }) => {
            assert!(focus_changed);
            assert_eq!(info.get("focusState"), Some(&Value::Bool(true)));
            match info.get("cursorRectangle") {
                Some(Value::Struct(fields)) => assert_eq!(
                    fields,
                    &vec![
                        Value::I32(10),
                        Value::I32(20),
                        Value::I32(30),
                        Value::I32(40)
                    ]
                ),
                other => panic!("unexpected cursorRectangle: {other:?}"),
            }
        }
        other => panic!("unexpected effect: {other:?}"),
    }
    assert!(matches!(effects[2], Effect::Call(ServerCall::Show)));
    assert_eq!(events(&effects), vec![(WindowId(1), WindowEvent::Ime(Ime::Enabled))]);
}

#[test]
fn cursor_update_keeps_keyboard_shown() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let effects = machine.step(InputEvent::Sync(Some(target(1, Some((1, 2, 3, 4))))));
    match effects.as_slice() {
        [Effect::Call(ServerCall::UpdateWidget { focus_changed, .. })] => {
            assert!(!focus_changed);
        }
        other => panic!("unexpected effects: {other:?}"),
    }
}

#[test]
fn deactivate_hides_and_disables_window() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let effects = machine.step(InputEvent::Sync(None));
    assert!(!machine.is_active());
    assert_eq!(
        events(&effects),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Disabled))]
    );
    assert!(matches!(effects[1], Effect::Call(ServerCall::Hide)));
    match effects.last() {
        Some(Effect::Call(ServerCall::UpdateWidget { info, focus_changed })) => {
            assert!(focus_changed);
            assert_eq!(info.get("focusState"), Some(&Value::Bool(false)));
        }
        other => panic!("unexpected last effect: {other:?}"),
    }
}

#[test]
fn commit_clears_preedit_before_committing() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let _ = machine.step(InputEvent::Preedit("ab".into(), Some((1, 1))));
    let effects = machine.step(InputEvent::Commit("abc".into()));
    assert_eq!(
        events(&effects),
        vec![
            (WindowId(1), WindowEvent::Ime(Ime::Preedit(String::new(), None))),
            (WindowId(1), WindowEvent::Ime(Ime::Commit("abc".into())))
        ]
    );
}

#[test]
fn utf16_cursor_maps_surrogate_pairs_to_utf8_bytes() {
    assert_eq!(utf16_cursor_range("привет", 2), Some((4, 4)));
    assert_eq!(utf16_cursor_range("a😀b", 3), Some((5, 5)));
    assert_eq!(utf16_cursor_range("", 0), None);
    assert_eq!(utf16_cursor_range("abc", -1), None);
}

#[test]
fn qt_backspace_maps_to_named_key_event() {
    let event = qt_key_event(6, 0x01_000003, "", false).unwrap();
    assert_eq!(event.state, ElementState::Pressed);
    assert_eq!(event.physical_key, PhysicalKey::Code(KeyCode::Backspace));
    assert_eq!(event.logical_key, Key::Named(NamedKey::Backspace));
    assert!(qt_key_event(7, 0x01_000004, "", false).is_some());
    assert!(qt_key_event(5, 0x01_000003, "", false).is_none());
}

#[test]
fn password_target_sets_hidden_text_hints() {
    let mut target = target(1, None);
    target.purpose = ImePurpose::Password;
    let info = state_information(&target);
    assert_eq!(info.get("hiddenText"), Some(&Value::Bool(true)));
    assert_eq!(info.get("predictionEnabled"), Some(&Value::Bool(false)));
    assert_eq!(info.get("maliit-inputmethod-hints"), Some(&Value::I32(0x47)));
}

#[test]
fn password_target_never_publishes_cursor_rectangle() {
    let mut target = target(1, Some((10, 20, 30, 40)));
    target.purpose = ImePurpose::Password;
    let info = state_information(&target);
    assert_eq!(info.get("cursorRectangle"), None);
    assert_eq!(info.get("hiddenText"), Some(&Value::Bool(true)));
}

#[test]
fn get_key_maps_letters_to_keyboard_input() {
    let key = qt_key_event(6, 65, "a", false).unwrap();
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let effects = machine.step(InputEvent::Key(key));
    assert!(matches!(
        events(&effects).as_slice(),
        [(WindowId(1), WindowEvent::KeyboardInput { event, .. })] if event.text.as_deref() == Some("a")
    ));
}

#[test]
fn hide_then_same_target_sync_keeps_keyboard_hidden() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let hidden = machine.step(InputEvent::Hide);
    assert_eq!(
        events(&hidden),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Disabled))]
    );
    let again = machine.step(InputEvent::Hide);
    assert!(events(&again).is_empty(), "repeated hide must not emit Disabled twice");
    let effects = machine.step(InputEvent::Sync(Some(target(1, None))));
    assert!(
        !effects.iter().any(|e| matches!(
            e,
            Effect::Call(ServerCall::Show) | Effect::Event(_, WindowEvent::Ime(Ime::Enabled))
        )),
        "routine sync must not re-show a server-hidden keyboard: {effects:?}"
    );
}

#[test]
fn hide_then_none_sync_deactivates_before_refocus() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let _ = machine.step(InputEvent::Hide);
    let deactivated = machine.step(InputEvent::Sync(None));
    assert!(!machine.is_active());
    assert!(!deactivated.iter().any(|e| matches!(e, Effect::Call(ServerCall::Show))));
    let effects = machine.step(InputEvent::Sync(Some(target(1, None))));
    assert!(matches!(effects[0], Effect::Call(ServerCall::Activate)));
    assert!(effects.iter().any(|e| matches!(e, Effect::Call(ServerCall::Show))));
    assert_eq!(
        events(&effects),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Enabled))]
    );
}

#[test]
fn hide_then_cursor_sync_updates_widget_without_showing() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let _ = machine.step(InputEvent::Hide);
    let effects = machine.step(InputEvent::Sync(Some(target(1, Some((1, 2, 3, 4))))));
    match effects.as_slice() {
        [Effect::Call(ServerCall::UpdateWidget { focus_changed, .. })] => {
            assert!(!focus_changed);
        }
        other => panic!("unexpected effects: {other:?}"),
    }
    assert!(events(&effects).is_empty());
}

#[test]
fn hide_then_reset_sync_shows_keyboard_again() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let _ = machine.step(InputEvent::Hide);
    let mut reset = target(1, None);
    reset.reset = true;
    let effects = machine.step(InputEvent::Sync(Some(reset)));
    assert!(matches!(effects[0], Effect::Call(ServerCall::Reset)));
    match &effects[1] {
        Effect::Call(ServerCall::UpdateWidget { focus_changed, .. }) => {
            assert!(focus_changed);
        }
        other => panic!("unexpected effect: {other:?}"),
    }
    assert!(matches!(effects[2], Effect::Call(ServerCall::Show)));
    assert_eq!(
        events(&effects),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Enabled))]
    );
}

#[test]
fn hide_then_purpose_change_sync_shows_keyboard_again() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let _ = machine.step(InputEvent::Hide);
    let mut password = target(1, None);
    password.purpose = ImePurpose::Password;
    let effects = machine.step(InputEvent::Sync(Some(password)));
    assert!(matches!(effects[0], Effect::Call(ServerCall::Reset)));
    match &effects[1] {
        Effect::Call(ServerCall::UpdateWidget { info, focus_changed }) => {
            assert!(focus_changed);
            assert_eq!(info.get("hiddenText"), Some(&Value::Bool(true)));
        }
        other => panic!("unexpected effect: {other:?}"),
    }
    assert!(matches!(effects[2], Effect::Call(ServerCall::Show)));
    assert_eq!(
        events(&effects),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Enabled))]
    );
}

#[test]
fn activation_lost_then_same_target_res_activates() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let lost = machine.step(InputEvent::ActivationLost);
    assert!(!machine.is_active());
    assert_eq!(
        events(&lost),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Disabled))]
    );
    let effects = machine.step(InputEvent::Sync(Some(target(1, None))));
    assert!(matches!(effects[0], Effect::Call(ServerCall::Activate)));
    assert_eq!(
        events(&effects),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Enabled))]
    );
}

#[test]
fn disconnected_emits_disabled_once() {
    let mut machine = MaliitMachine::new();
    let _ = machine.step(InputEvent::Sync(Some(target(1, None))));
    let effects = machine.step(InputEvent::Disconnected);
    assert_eq!(
        events(&effects),
        vec![(WindowId(1), WindowEvent::Ime(Ime::Disabled))]
    );
    assert!(events(&machine.step(InputEvent::Disconnected)).is_empty());
}
