#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerCase {
    Unsupported,
    InputField,
    OutsideSelection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerDecision {
    pub case: TriggerCase,
    pub is_editable: bool,
    pub has_text: bool,
}

impl TriggerDecision {
    pub const UNSUPPORTED: Self = Self {
        case: TriggerCase::Unsupported,
        is_editable: false,
        has_text: false,
    };

    pub fn input_field(has_text: bool) -> Self {
        Self {
            case: TriggerCase::InputField,
            is_editable: true,
            has_text,
        }
    }

    pub fn outside_selection(has_text: bool) -> Self {
        Self {
            case: TriggerCase::OutsideSelection,
            is_editable: false,
            has_text,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlType {
    Edit,
    ComboBox,
    Document,
    Pane,
    Text,
    Group,
    Other,
}

#[derive(Debug, Clone, Copy)]
pub struct FocusInfo {
    pub control_type: ControlType,
    pub writable: bool,
    pub has_text_pattern: bool,
    pub has_selection: bool,
    pub bounds: Option<(i32, i32, i32, i32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorPolicy {
    IbeamOnly,
    IbeamOrArrow,
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConditionPolicy {
    pub cursor: CursorPolicy,
    pub point_required: bool,
    pub focused_text_fallback: bool,
    pub focused_bounds_optional: bool,
    pub exclude_browsers: bool,
    pub exclude_clipboard_editors: bool,
    pub editable_only: bool,
    pub relax_control_types: bool,
    pub require_verified_selection: bool,
    pub relaxed_selection: bool,
    pub clipboard_fallback: bool,
}

impl ConditionPolicy {
    pub fn for_level(level: u8) -> Self {
        match level {
            1 => Self {
                cursor: CursorPolicy::IbeamOnly,
                point_required: true,
                focused_text_fallback: false,
                focused_bounds_optional: false,
                exclude_browsers: true,
                exclude_clipboard_editors: true,
                editable_only: true,
                relax_control_types: false,
                require_verified_selection: true,
                relaxed_selection: false,
                clipboard_fallback: false,
            },
            2 => Self {
                cursor: CursorPolicy::IbeamOrArrow,
                point_required: true,
                focused_text_fallback: false,
                focused_bounds_optional: false,
                exclude_browsers: true,
                exclude_clipboard_editors: false,
                editable_only: true,
                relax_control_types: false,
                require_verified_selection: true,
                relaxed_selection: false,
                clipboard_fallback: false,
            },
            3 => Self {
                cursor: CursorPolicy::IbeamOrArrow,
                point_required: true,
                focused_text_fallback: false,
                focused_bounds_optional: false,
                exclude_browsers: false,
                exclude_clipboard_editors: false,
                editable_only: false,
                relax_control_types: false,
                require_verified_selection: false,
                relaxed_selection: false,
                clipboard_fallback: false,
            },
            4 => Self {
                cursor: CursorPolicy::Skip,
                point_required: true,
                focused_text_fallback: true,
                focused_bounds_optional: false,
                exclude_browsers: false,
                exclude_clipboard_editors: false,
                editable_only: false,
                relax_control_types: true,
                require_verified_selection: false,
                relaxed_selection: true,
                clipboard_fallback: false,
            },
            _ => Self {
                cursor: CursorPolicy::Skip,
                point_required: false,
                focused_text_fallback: true,
                focused_bounds_optional: true,
                exclude_browsers: false,
                exclude_clipboard_editors: false,
                editable_only: false,
                relax_control_types: true,
                require_verified_selection: false,
                relaxed_selection: true,
                clipboard_fallback: true,
            },
        }
    }
}

const EXCLUDED_ROOT_CLASSES: [&str; 4] = [
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "Progman",
    "WorkerW",
];

const EXCLUDED_CONTROL_CLASSES: [&str; 4] = [
    "SHELLDLL_DefView",
    "SysListView32",
    "DirectUIHWND",
    "NamespaceTreeControl",
];

const BROWSER_CLASSES: [&str; 4] = [
    "Chrome_WidgetWin_1",
    "Chrome_WidgetWin_2",
    "Chrome_RenderWidgetHostHWND",
    "MozillaWindowClass",
];

const CLIPBOARD_EDITOR_CLASSES: [&str; 3] = ["Notepad++", "EmEditorMainFrame3", "EmEditorMainFrame4"];
const CLIPBOARD_EDITOR_PROCESSES: [&str; 3] = ["notepad++", "emeditor", "sublime_text"];
const CLIPBOARD_FALLBACK_EXCLUDED_PROCESSES: [&str; 14] = [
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
];

fn eq_ignore_case(value: &str, candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|c| value.eq_ignore_ascii_case(c))
}

pub fn is_excluded(hwnd_class: &str, root_class: &str) -> bool {
    eq_ignore_case(root_class, &EXCLUDED_ROOT_CLASSES)
        || eq_ignore_case(hwnd_class, &EXCLUDED_CONTROL_CLASSES)
}

pub fn is_browser(hwnd_class: &str) -> bool {
    eq_ignore_case(hwnd_class, &BROWSER_CLASSES)
}

pub fn is_clipboard_fallback_editor(hwnd_class: &str, root_class: &str, process_name: &str) -> bool {
    eq_ignore_case(hwnd_class, &CLIPBOARD_EDITOR_CLASSES)
        || eq_ignore_case(root_class, &CLIPBOARD_EDITOR_CLASSES)
        || eq_ignore_case(process_name, &CLIPBOARD_EDITOR_PROCESSES)
}

pub fn is_clipboard_fallback_excluded(process_name: &str) -> bool {
    eq_ignore_case(process_name, &CLIPBOARD_FALLBACK_EXCLUDED_PROCESSES)
}

pub fn cursor_gate_accepts(policy: &ConditionPolicy, ibeam: bool, arrow: bool) -> bool {
    match policy.cursor {
        CursorPolicy::Skip => true,
        CursorPolicy::IbeamOnly => ibeam,
        CursorPolicy::IbeamOrArrow => ibeam || arrow,
    }
}

pub fn point_gate_accepts(
    policy: &ConditionPolicy,
    point_text_like: bool,
    focused_has_text: bool,
) -> bool {
    if !policy.point_required {
        return true;
    }
    if point_text_like {
        return true;
    }
    policy.focused_text_fallback && focused_has_text
}

pub fn hotkey_decision(excluded: bool, is_editable: bool, has_selection: bool) -> TriggerDecision {
    if excluded {
        TriggerDecision::UNSUPPORTED
    } else if is_editable {
        TriggerDecision::input_field(has_selection)
    } else {
        TriggerDecision::outside_selection(has_selection)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn classify(
    policy: &ConditionPolicy,
    hwnd_class: &str,
    root_class: &str,
    process_name: &str,
    point: (i32, i32),
    focused: Option<FocusInfo>,
    point_control: Option<ControlType>,
    point_writable: bool,
    point_has_selection: bool,
    point_has_text_pattern: bool,
    is_keyboard: bool,
    selection_intent: bool,
    outside_selection_verified: bool,
    point_parent_control: Option<ControlType>,
) -> TriggerDecision {
    if is_excluded(hwnd_class, root_class) {
        return TriggerDecision::UNSUPPORTED;
    }

    if let Some(info) = focused {
        let allowed = matches!(
            info.control_type,
            ControlType::Edit
                | ControlType::Document
                | ControlType::ComboBox
                | ControlType::Text
                | ControlType::Pane
        ) || (info.control_type == ControlType::Other && info.writable && info.has_text_pattern)
            || (policy.relax_control_types
                && (info.writable || info.has_text_pattern || info.has_selection));
        if allowed {
            let inside = if is_keyboard || policy.focused_bounds_optional {
                true
            } else {
                match info.bounds {
                    Some((l, t, r, b)) => {
                        point.0 >= l && point.0 <= r && point.1 >= t && point.1 <= b
                    }
                    None => false,
                }
            };
            if inside {
                if info.writable {
                    return field_decision(policy, info.has_selection);
                }
                return outside_decision(policy, selection_intent, outside_selection_verified);
            }
        }
    }

    if let Some(control_type) = point_control {
        match control_type {
            ControlType::Edit | ControlType::ComboBox => {
                return field_decision(policy, point_has_selection);
            }
            ControlType::Document => {
                return if point_writable {
                    field_decision(policy, point_has_selection)
                } else {
                    outside_decision(policy, selection_intent, outside_selection_verified)
                };
            }
            ControlType::Pane if point_has_selection || point_has_text_pattern => {
                return field_decision(policy, point_has_selection);
            }
            _ if policy.relax_control_types
                && (point_writable || point_has_selection || point_has_text_pattern) =>
            {
                return if point_writable {
                    field_decision(policy, point_has_selection)
                } else {
                    outside_decision(policy, selection_intent, outside_selection_verified)
                };
            }
            _ => {}
        }
        if let Some(parent) = point_parent_control {
            match parent {
                ControlType::Edit => return field_decision(policy, point_has_selection),
                ControlType::Document => {
                    return if point_writable {
                        field_decision(policy, point_has_selection)
                    } else {
                        outside_decision(policy, selection_intent, outside_selection_verified)
                    };
                }
                ControlType::Group if control_type == ControlType::Text => {
                    return outside_decision(policy, selection_intent, outside_selection_verified);
                }
                _ => {}
            }
        }
    }

    if !policy.exclude_browsers && is_browser(hwnd_class) {
        return outside_decision(policy, selection_intent, outside_selection_verified);
    }
    if !policy.exclude_clipboard_editors
        && is_clipboard_fallback_editor(hwnd_class, root_class, process_name)
    {
        return TriggerDecision::input_field(true);
    }
    TriggerDecision::UNSUPPORTED
}

fn outside_or_unsupported(selection_intent: bool, verified: bool) -> TriggerDecision {
    if !selection_intent {
        return TriggerDecision::outside_selection(false);
    }
    if verified {
        TriggerDecision::outside_selection(true)
    } else {
        TriggerDecision::UNSUPPORTED
    }
}

fn field_decision(policy: &ConditionPolicy, has_text: bool) -> TriggerDecision {
    if policy.require_verified_selection && !has_text {
        return TriggerDecision::UNSUPPORTED;
    }
    TriggerDecision::input_field(has_text)
}

fn outside_decision(
    policy: &ConditionPolicy,
    selection_intent: bool,
    verified: bool,
) -> TriggerDecision {
    if policy.editable_only {
        return TriggerDecision::UNSUPPORTED;
    }
    if policy.relaxed_selection {
        return TriggerDecision::outside_selection(verified);
    }
    outside_or_unsupported(selection_intent, verified)
}
