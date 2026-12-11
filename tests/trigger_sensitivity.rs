
use toastbar::config::{self, AppSettings};
use toastbar::triggers::{
    self, ConditionPolicy, ControlType, CursorPolicy, FocusInfo, TriggerCase,
};

#[test]
fn default_sensitivity_is_standard() {
    assert_eq!(AppSettings::default().trigger_sensitivity, 3);
}

#[test]
fn legacy_json_without_key_gets_standard() {
    let json = serde_json::to_string(&AppSettings::default()).expect("serialize");
    let mut value: serde_json::Value = serde_json::from_str(&json).expect("parse");
    value
        .as_object_mut()
        .expect("object")
        .remove("TriggerSensitivity");
    let legacy = serde_json::to_string(&value).expect("re-serialize");
    let settings: AppSettings = serde_json::from_str(&legacy).expect("legacy deserialize");
    assert_eq!(settings.trigger_sensitivity, 3);
}

#[test]
fn out_of_range_values_are_clamped() {
    for (raw, expected) in [(0u8, 1u8), (6, 5), (255, 5)] {
        let mut settings = AppSettings::default();
        settings.trigger_sensitivity = raw;
        config::normalize(&mut settings);
        assert_eq!(settings.trigger_sensitivity, expected, "raw={raw}");
    }
}

#[test]
fn policy_flags_per_level() {
    let l1 = ConditionPolicy::for_level(1);
    assert_eq!(l1.cursor, CursorPolicy::IbeamOnly);
    assert!(l1.point_required);
    assert!(l1.exclude_browsers && l1.exclude_clipboard_editors);
    assert!(l1.editable_only && l1.require_verified_selection);
    assert!(!l1.relax_control_types && !l1.focused_text_fallback);

    let l2 = ConditionPolicy::for_level(2);
    assert_eq!(l2.cursor, CursorPolicy::IbeamOrArrow);
    assert!(l2.exclude_browsers && !l2.exclude_clipboard_editors);
    assert!(l2.editable_only && l2.require_verified_selection);

    let l3 = ConditionPolicy::for_level(3);
    assert_eq!(l3.cursor, CursorPolicy::IbeamOrArrow);
    assert!(!l3.exclude_browsers && !l3.exclude_clipboard_editors);
    assert!(!l3.editable_only && !l3.require_verified_selection);
    assert!(!l3.relax_control_types && !l3.relaxed_selection);

    let l4 = ConditionPolicy::for_level(4);
    assert_eq!(l4.cursor, CursorPolicy::Skip);
    assert!(l4.point_required && l4.focused_text_fallback);
    assert!(l4.relax_control_types && l4.relaxed_selection);

    let l5 = ConditionPolicy::for_level(5);
    assert_eq!(l5.cursor, CursorPolicy::Skip);
    assert!(!l5.point_required && l5.focused_bounds_optional);
    assert!(l5.relax_control_types && l5.relaxed_selection);
}

#[test]
fn cursor_gate_per_level() {
    let l1 = ConditionPolicy::for_level(1);
    assert!(triggers::cursor_gate_accepts(&l1, true, false));
    assert!(!triggers::cursor_gate_accepts(&l1, false, true));
    let l2 = ConditionPolicy::for_level(2);
    let l3 = ConditionPolicy::for_level(3);
    assert!(triggers::cursor_gate_accepts(&l2, false, true));
    assert!(triggers::cursor_gate_accepts(&l3, false, true));
    let l4 = ConditionPolicy::for_level(4);
    let l5 = ConditionPolicy::for_level(5);
    assert!(triggers::cursor_gate_accepts(&l4, false, false));
    assert!(triggers::cursor_gate_accepts(&l5, false, false));
}

#[test]
fn point_gate_per_level() {
    let l1 = ConditionPolicy::for_level(1);
    let l3 = ConditionPolicy::for_level(3);
    assert!(triggers::point_gate_accepts(&l1, true, false));
    assert!(!triggers::point_gate_accepts(&l1, false, true));
    assert!(!triggers::point_gate_accepts(&l3, false, true));
    let l4 = ConditionPolicy::for_level(4);
    assert!(triggers::point_gate_accepts(&l4, false, true));
    assert!(!triggers::point_gate_accepts(&l4, false, false));
    let l5 = ConditionPolicy::for_level(5);
    assert!(triggers::point_gate_accepts(&l5, false, false));
}

fn classify_point(
    level: u8,
    hwnd_class: &str,
    point_control: Option<ControlType>,
    point_writable: bool,
    point_has_selection: bool,
    point_has_text_pattern: bool,
    verified: bool,
) -> triggers::TriggerDecision {
    triggers::classify(
        &ConditionPolicy::for_level(level),
        hwnd_class,
        "",
        "",
        (100, 100),
        None,
        point_control,
        point_writable,
        point_has_selection,
        point_has_text_pattern,
        false,
        true,
        verified,
        None,
    )
}

#[test]
fn browser_window_per_level() {
    for level in 1..=5u8 {
        let decision = classify_point(level, "Chrome_WidgetWin_1", Some(ControlType::Document), false, false, true, true);
        match level {
            1 | 2 => assert_eq!(decision.case, TriggerCase::Unsupported, "L{level}"),
            _ => {
                assert_eq!(decision.case, TriggerCase::OutsideSelection, "L{level}");
                assert!(decision.has_text);
            }
        }
    }
    let decision = classify_point(3, "Chrome_WidgetWin_1", Some(ControlType::Document), false, false, true, false);
    assert_eq!(decision.case, TriggerCase::Unsupported);
}

#[test]
fn clipboard_editor_per_level() {
    for level in 1..=5u8 {
        let decision = classify_point(level, "Notepad++", None, false, false, false, false);
        match level {
            1 => assert_eq!(decision.case, TriggerCase::Unsupported, "L{level}"),
            _ => {
                assert_eq!(decision.case, TriggerCase::InputField, "L{level}");
                assert!(decision.is_editable && decision.has_text);
            }
        }
    }
}

#[test]
fn shell_classes_excluded_at_every_level_and_hotkey() {
    for level in 1..=5u8 {
        let decision = triggers::classify(
            &ConditionPolicy::for_level(level),
            "SysListView32",
            "",
            "",
            (10, 10),
            None,
            None,
            false,
            false,
            false,
            false,
            true,
            true,
            None,
        );
        assert_eq!(decision.case, TriggerCase::Unsupported, "L{level}");
    }
    assert_eq!(
        triggers::hotkey_decision(true, true, true).case,
        TriggerCase::Unsupported
    );
}

#[test]
fn empty_field_stays_quiet_at_l1_l2() {
    for level in [1u8, 2] {
        let decision = classify_point(level, "", Some(ControlType::Edit), true, false, false, false);
        assert_eq!(decision.case, TriggerCase::Unsupported, "L{level}");
    }
    let decision = classify_point(3, "", Some(ControlType::Edit), true, false, false, false);
    assert_eq!(decision.case, TriggerCase::InputField);
    assert!(!decision.has_text);
}

#[test]
fn relax_control_types_only_at_l4_l5() {
    for level in 1..=5u8 {
        let decision = classify_point(level, "", Some(ControlType::Other), false, false, true, false);
        match level {
            1..=3 => assert_eq!(decision.case, TriggerCase::Unsupported, "L{level}"),
            _ => {
                assert_eq!(decision.case, TriggerCase::OutsideSelection, "L{level}");
                assert!(!decision.has_text);
            }
        }
    }
}

#[test]
fn l5_focused_element_anchors_without_point() {
    let info = FocusInfo {
        control_type: ControlType::Edit,
        writable: true,
        has_text_pattern: true,
        has_selection: true,
        bounds: Some((0, 0, 10, 10)),
    };
    let l4 = triggers::classify(
        &ConditionPolicy::for_level(4),
        "",
        "",
        "",
        (9999, 9999),
        Some(info),
        None,
        false,
        false,
        false,
        false,
        true,
        true,
        None,
    );
    assert_eq!(l4.case, TriggerCase::Unsupported);
    let l5 = triggers::classify(
        &ConditionPolicy::for_level(5),
        "",
        "",
        "",
        (9999, 9999),
        Some(info),
        None,
        false,
        false,
        false,
        false,
        true,
        true,
        None,
    );
    assert_eq!(l5.case, TriggerCase::InputField);
    assert!(l5.is_editable && l5.has_text);
}

#[test]
fn keyboard_events_anchor_to_focused_element() {
    let info = FocusInfo {
        control_type: ControlType::Edit,
        writable: true,
        has_text_pattern: true,
        has_selection: true,
        bounds: None,
    };
    for level in 1..=5u8 {
        let decision = triggers::classify(
            &ConditionPolicy::for_level(level),
            "",
            "",
            "",
            (9999, 9999),
            Some(info),
            None,
            false,
            false,
            false,
            true,
            true,
            true,
            None,
        );
        assert_eq!(decision.case, TriggerCase::InputField, "L{level}");
    }
}

#[test]
fn hotkey_exemption_ignores_sensitivity_gates() {
    let decision = triggers::hotkey_decision(false, true, true);
    assert_eq!(decision.case, TriggerCase::InputField);
    assert!(decision.is_editable && decision.has_text);
    let decision = triggers::hotkey_decision(false, false, true);
    assert_eq!(decision.case, TriggerCase::OutsideSelection);
    assert!(!decision.is_editable && decision.has_text);
}

#[test]
fn hotkey_without_selection_leaves_no_visible_actions() {
    let mut settings = AppSettings::default();
    config::normalize(&mut settings);
    let decision = triggers::hotkey_decision(false, false, false);
    assert_eq!(decision.case, TriggerCase::OutsideSelection);
    assert!(!decision.has_text);
    let visible: Vec<_> = settings
        .actions
        .iter()
        .filter(|a| toastbar::actions::is_visible(a, decision.is_editable, decision.has_text, true))
        .collect();
    assert!(visible.is_empty());
}

#[test]
fn clipboard_fallback_enabled_at_l4_l5() {
    for level in 1..=3u8 {
        assert!(
            !ConditionPolicy::for_level(level).clipboard_fallback,
            "L{level} must keep the fallback off"
        );
    }
    assert!(ConditionPolicy::for_level(4).clipboard_fallback);
    assert!(ConditionPolicy::for_level(5).clipboard_fallback);
}

#[test]
fn clipboard_fallback_excluded_processes() {
    for name in [
        "windowsterminal.exe",
        "cmd.exe",
        "conhost.exe",
        "powershell.exe",
        "pwsh.exe",
        "mintty.exe",
        "conemu64.exe",
        "alacritty.exe",
        "wezterm-gui.exe",
        "hyper.exe",
        "1password.exe",
        "bitwarden.exe",
        "keepass.exe",
        "keepassxc.exe",
    ] {
        assert!(triggers::is_clipboard_fallback_excluded(name), "{name}");
    }
    assert!(triggers::is_clipboard_fallback_excluded("WINDOWSTERMINAL.EXE"));
    assert!(triggers::is_clipboard_fallback_excluded("KeepAssXC.exe"));
    for name in ["chrome.exe", "notepad.exe", "explorer.exe", "msedge.exe"] {
        assert!(!triggers::is_clipboard_fallback_excluded(name), "{name}");
    }
}