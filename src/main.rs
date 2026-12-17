#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use toastbar::{
    actions, automation, clipboard, config, dpapi, hooks, i18n, instance, llm, overlay, popup,
    processing, settings, sounds, tray, triggers, updates,
};

use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetAncestor, GetClassNameW, GetCursorPos, GetWindowRect,
    PeekMessageW, TranslateMessage, MSG, PM_REMOVE, WM_QUIT, GA_ROOT,
    CURSORINFO, CURSOR_SHOWING, GetCursorInfo, IDC_IBEAM, IDC_ARROW, LoadCursorW,
};

struct LlmOutcome {
    action_index: usize,
    text: Result<String, String>,
    capture: Option<automation::CaptureResult>,
    anchor: (i32, i32, i32, i32),
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--overlay") {
        let state = read_state::<overlay::OverlayState>(&args, "--state");
        let dismiss = arg_value(&args, "--dismiss").unwrap_or_default();
        let code = overlay::run_overlay(state, PathBuf::from(dismiss));
        std::process::exit(code);
    }
    if args.iter().any(|a| a == "--settings") {
        let code = settings::run();
        std::process::exit(code);
    }
    if args.iter().any(|a| a == "--popup") {
        if let Some(state) = read_state_optional::<popup::PopupState>(&args, "--state") {
            popup::run(state);
        }
        return;
    }
    if args.iter().any(|a| a == "--processing") {
        let state = read_state::<processing::ProcessingState>(&args, "--state");
        let dismiss = arg_value(&args, "--dismiss").unwrap_or_default();
        processing::run_processing(state, PathBuf::from(dismiss));
        std::process::exit(0);
    }
    if !instance::acquire(args.iter().any(|a| a == "--restart")) {
        return;
    }
    run_parent();
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn read_state<T: serde::de::DeserializeOwned + Default>(args: &[String], name: &str) -> T {
    read_state_optional(args, name).unwrap_or_default()
}

fn read_state_optional<T: serde::de::DeserializeOwned>(args: &[String], name: &str) -> Option<T> {
    let path = arg_value(args, name)?;
    let json = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&json).ok()
}

fn run_parent() {
    let (mut settings, _) = config::load();
    config::normalize(&mut settings);
    hooks::configure_hotkey(settings.hotkey_modifiers, settings.hotkey_virtual_key);

    let settings_path = config::config_path();
    let mut last_settings_mtime = std::fs::metadata(&settings_path)
        .and_then(|m| m.modified())
        .ok();

    let (event_tx, event_rx) = std::sync::mpsc::channel::<hooks::TriggerEvent>();
    hooks::set_event_sender(event_tx);
    let _ = hooks::install();

    let mut tray_icon = tray::Tray::build(&settings.language).ok();

    let pid = std::process::id();
    let state_path = std::env::temp_dir().join(format!("toastbar-overlay-state-{pid}.json"));
    let dismiss_path = std::env::temp_dir().join(format!("toastbar-overlay-dismiss-{pid}.flag"));
    let popup_state_path = std::env::temp_dir().join(format!("toastbar-popup-state-{pid}.json"));
    let processing_state_path = std::env::temp_dir().join(format!("toastbar-processing-state-{pid}.json"));
    let processing_dismiss_path = std::env::temp_dir().join(format!("toastbar-processing-dismiss-{pid}.flag"));
    let (llm_tx, llm_rx) = std::sync::mpsc::channel::<LlmOutcome>();
    let (update_tx, update_rx) = std::sync::mpsc::channel::<Option<updates::PendingUpdate>>();
    let (trigger_tx, trigger_rx) = std::sync::mpsc::channel::<Option<TriggerOutcome>>();
    let mut trigger_inflight = false;
    if !config::is_packaged() {
        std::thread::spawn(move || {
            let _ = update_tx.send(updates::check(env!("CARGO_PKG_VERSION")));
        });
    }

    let mut pending_update: Option<updates::PendingUpdate> = None;
    let mut child: Option<Child> = None;
    let mut settings_child: Option<Child> = None;
    let mut popup_child: Option<Child> = None;
    let mut processing_child: Option<Child> = None;
    let mut visible: Vec<usize> = Vec::new();
    let mut last_capture: Option<automation::CaptureResult> = None;
    let mut last_trigger = Instant::now().checked_sub(std::time::Duration::from_secs(1)).unwrap();
    let mut last_dismiss = last_trigger;
    let mut spawned_at = last_trigger;
    let mut quit = false;
    let mut show_settings = false;
    let mut apply_update = false;

    while !quit {
        if let Ok(Some(update)) = update_rx.try_recv() {
            pending_update = Some(update);
            refresh_tray(&mut tray_icon, &settings, &pending_update);
        }
        if let Some(c) = child.as_mut() {
            if let Ok(Some(status)) = c.try_wait() {
                let code = status.code().unwrap_or(0);
                child = None;
                if code >= 100 && code < 200 {
                    let effective = config::effective_actions(&settings);
                    let mut rerun_after = false;
                    if let Some(index) = visible.get((code - 100) as usize).copied() {
                        if let Some(action) = effective.get(index).cloned() {
                            let point = cursor_point();
                            let anchor = overlay_rect()
                                .map(|r| (r.left, r.top, r.right, r.bottom))
                                .unwrap_or((point.0, point.1 - 56, point.0 + 400, point.1));
                            let used_llm = execute(
                                &action,
                                last_capture.as_ref(),
                                &settings,
                                &llm_tx,
                                index,
                                anchor,
                                &processing_state_path,
                                &processing_dismiss_path,
                                &mut processing_child,
                            );
                            if !used_llm && settings.sound_enabled {
                                sounds::play(sounds::SoundKind::Action);
                            }
                            rerun_after = action.action_type() == actions::ActionType::SelectAll;
                        }
                    }
                    visible.clear();
                    last_dismiss = Instant::now();
                    if rerun_after {
                        trigger_inflight = true;
                        let worker_settings = settings.clone();
                        let worker_tx = trigger_tx.clone();
                        let worker_state_path = state_path.to_path_buf();
                        let worker_dismiss_path = dismiss_path.to_path_buf();
                        std::thread::spawn(move || {
                            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                run_trigger_pipeline(
                                    hooks::TriggerEvent::ActionRerun,
                                    &worker_settings,
                                    &worker_state_path,
                                    &worker_dismiss_path,
                                )
                            }))
                            .unwrap_or(None);
                            let _ = worker_tx.send(outcome);
                        });
                    }
                }
            }
        }

        if let Some(stamp) = last_settings_mtime {
            if let Ok(meta) = std::fs::metadata(&settings_path) {
                if let Ok(mt) = meta.modified() {
                    if mt != stamp {
                        last_settings_mtime = Some(mt);
                        let (loaded, _) = config::load();
                        settings = loaded;
                        hooks::configure_hotkey(
                            settings.hotkey_modifiers,
                            settings.hotkey_virtual_key,
                        );
                        refresh_tray(&mut tray_icon, &settings, &pending_update);
                    }
                }
            }
        }

        if let Some(c) = settings_child.as_mut() {
            if let Ok(Some(_)) = c.try_wait() {
                settings_child = None;
                let (loaded, _) = config::load();
                settings = loaded;
                hooks::configure_hotkey(settings.hotkey_modifiers, settings.hotkey_virtual_key);
                refresh_tray(&mut tray_icon, &settings, &pending_update);
            }
        }

        if let Some(c) = popup_child.as_mut() {
            if let Ok(Some(_)) = c.try_wait() {
                popup_child = None;
            }
        }
        if let Some(c) = processing_child.as_mut() {
            if let Ok(Some(_)) = c.try_wait() {
                processing_child = None;
            }
        }

        while let Ok(outcome) = llm_rx.try_recv() {
            let ok = outcome.text.is_ok();
            retire_processing_pill(&mut processing_child, &processing_dismiss_path);
            if ok {
                apply_llm_result(outcome, &settings, &popup_state_path, &mut popup_child);
                if settings.sound_enabled {
                    sounds::play(sounds::SoundKind::Action);
                }
            } else {
                show_error_popup(outcome, &settings, &popup_state_path, &mut popup_child);
            }
        }

        let mut has_msg = false;
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, None::<HWND>, 0, 0, PM_REMOVE) }.0 != 0 {
            has_msg = true;
            if msg.message == WM_QUIT {
                quit = true;
                break;
            }
            let _ = unsafe { TranslateMessage(&msg) };
            let _ = unsafe { DispatchMessageW(&msg) };
        }
        if !has_msg {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        while let Ok(outcome) = trigger_rx.try_recv() {
            trigger_inflight = false;
            if let Some(o) = outcome {
                last_capture = Some(o.capture);
                visible = o.visible;
                spawned_at = Instant::now();
                if let Some(c) = o.child {
                    child = Some(c);
                }
            }
        }

        while let Ok(event) = event_rx.try_recv() {
            match event {
                hooks::TriggerEvent::Escape
                | hooks::TriggerEvent::ClipboardShortcut
                | hooks::TriggerEvent::RightClickDown => {
                    dismiss(&dismiss_path, &mut last_dismiss, child.is_some());
                    dismiss_processing_pill(&mut processing_child, &processing_dismiss_path);
                }
                hooks::TriggerEvent::MouseDown => {
                    let spawned_ms = spawned_at.elapsed().as_millis();
                    let since_trigger_ms = Instant::now().duration_since(last_trigger).as_millis();
                    if child.is_some()
                        && spawned_ms > 300
                        && since_trigger_ms >= 600
                    {
                        dismiss_processing_pill(&mut processing_child, &processing_dismiss_path);
                        let mut pos = POINT { x: 0, y: 0 };
                        let _ = unsafe { GetCursorPos(&mut pos) };
                        match overlay_rect() {
                            Some(rect) => {
                                if pos.x < rect.left
                                    || pos.x > rect.right
                                    || pos.y < rect.top
                                    || pos.y > rect.bottom
                                {
                                    dismiss(&dismiss_path, &mut last_dismiss, true);
                                }
                            }
                            None => {
                                dismiss(&dismiss_path, &mut last_dismiss, true);
                            }
                        }
                    }
                }
                hooks::TriggerEvent::DoubleClickIntermediate => {}
                event => handle_trigger(
                    event,
                    &settings,
                    child.is_some(),
                    &mut trigger_inflight,
                    &trigger_tx,
                    &mut last_trigger,
                    &mut last_dismiss,
                    &state_path,
                    &dismiss_path,
                ),
            }
        }

        tray::pump(&mut quit, &mut show_settings, &mut apply_update);
        if apply_update {
            apply_update = false;
            let applied = match pending_update.as_ref() {
                Some(update) => updates::apply(update),
                None => false,
            };
            if applied {
                pending_update = None;
                quit = true;
            }
        }
        if show_settings {
            show_settings = false;
            if settings_child.is_none() {
                settings_child = spawn_child("--settings", &[]);
            }
        }
    }

    if let Some(mut c) = settings_child.take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    hooks::uninstall();
    let _ = std::fs::remove_file(&state_path);
    let _ = std::fs::remove_file(&dismiss_path);
    let _ = std::fs::remove_file(&popup_state_path);
    drop(tray_icon);
}

fn cursor_is_text_ish() -> (bool, bool) {
    let mut info = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetCursorInfo(&mut info) }.is_err() {
        return (false, false);
    }
    let showing = (info.flags.0 & CURSOR_SHOWING.0) == CURSOR_SHOWING.0;
    let ibeam = unsafe { LoadCursorW(None, IDC_IBEAM) }.ok();
    let arrow = unsafe { LoadCursorW(None, IDC_ARROW) }.ok();
    let ib_match = showing && ibeam.as_ref().map(|i| i == &info.hCursor).unwrap_or(false);
    let arrow_match = showing && arrow.as_ref().map(|i| i == &info.hCursor).unwrap_or(false);
    (ib_match, arrow_match)
}

fn point_is_text_target(p: Option<automation::PointElement>) -> bool {
    match p {
        Some(p) => match p.control_type {
            triggers::ControlType::Edit
            | triggers::ControlType::ComboBox
            | triggers::ControlType::Document
            | triggers::ControlType::Text => true,
            triggers::ControlType::Pane => p.has_selection || p.has_text_pattern,
            _ => {
                p.writable
                    || p.has_selection
                    || p.has_text_pattern
                    || matches!(
                        p.parent_control_type,
                        Some(triggers::ControlType::Edit | triggers::ControlType::Document)
                    )
            }
        },
        None => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_trigger(
    event: hooks::TriggerEvent,
    settings: &config::AppSettings,
    overlay_visible: bool,
    trigger_inflight: &mut bool,
    trigger_tx: &std::sync::mpsc::Sender<Option<TriggerOutcome>>,
    last_trigger: &mut Instant,
    last_dismiss: &mut Instant,
    state_path: &std::path::Path,
    dismiss_path: &std::path::Path,
) {
    if overlay_visible || *trigger_inflight {
        return;
    }
    let enabled = match event {
        hooks::TriggerEvent::MouseUp => settings.enable_drag_trigger,
        hooks::TriggerEvent::DoubleClickRelease | hooks::TriggerEvent::TripleClickRelease => {
            settings.enable_double_click_trigger
        }
        hooks::TriggerEvent::LongPress => settings.enable_long_press_trigger,
        hooks::TriggerEvent::KeyboardSelection => settings.enable_keyboard_selection_trigger,
        hooks::TriggerEvent::CustomHotkey => true,
        _ => false,
    };
    if !enabled {
        return;
    }
    let is_hotkey = matches!(event, hooks::TriggerEvent::CustomHotkey);
    let policy = triggers::ConditionPolicy::for_level(settings.trigger_sensitivity);
    let now = Instant::now();
    let since_last = now.duration_since(*last_trigger).as_millis();
    if since_last < 80 {
        return;
    }
    *last_trigger = now;
    let since_dismiss = now.duration_since(*last_dismiss).as_millis();
    if since_dismiss < 150 {
        return;
    }
    if !is_hotkey {
        let (ibeam, arrow) = cursor_is_text_ish();
        let accepted = triggers::cursor_gate_accepts(&policy, ibeam, arrow);
        if !accepted {
            return;
        }
    }

    *trigger_inflight = true;
    let worker_settings = settings.clone();
    let worker_tx = trigger_tx.clone();
    let worker_state_path = state_path.to_path_buf();
    let worker_dismiss_path = dismiss_path.to_path_buf();
    std::thread::spawn(move || {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_trigger_pipeline(event, &worker_settings, &worker_state_path, &worker_dismiss_path)
        }))
        .unwrap_or(None);
        let _ = worker_tx.send(outcome);
    });
}

struct TriggerOutcome {
    capture: automation::CaptureResult,
    child: Option<Child>,
    visible: Vec<usize>,
}

fn run_trigger_pipeline(
    event: hooks::TriggerEvent,
    settings: &config::AppSettings,
    state_path: &std::path::Path,
    dismiss_path: &std::path::Path,
) -> Option<TriggerOutcome> {
    let is_hotkey = matches!(event, hooks::TriggerEvent::CustomHotkey | hooks::TriggerEvent::ActionRerun);
    let policy = triggers::ConditionPolicy::for_level(settings.trigger_sensitivity);
    std::thread::sleep(std::time::Duration::from_millis(200));
    let process_name = automation::foreground_process_name();
    let mut capture = automation::capture();
    let needs_fallback = capture
        .as_ref()
        .is_none_or(|c| c.selected_text.trim().is_empty());
    let fallback_allowed = needs_fallback
        && (policy.clipboard_fallback || is_hotkey)
        && process_name
            .as_deref()
            .is_some_and(|name| !triggers::is_clipboard_fallback_excluded(name));
    let mut synthesized = false;
    if fallback_allowed {
        if let Some(text) = clipboard::capture_via_clipboard() {
            if !text.trim().is_empty() {
                match capture.as_mut() {
                    Some(c) => {
                        c.selected_text = text;
                        c.has_selection = true;
                    }
                    None => {
                        capture = Some(automation::CaptureResult {
                            element_name: String::new(),
                            class_name: String::new(),
                            control_type: 0,
                            selected_text: text,
                            document_text: String::new(),
                            value_text: String::new(),
                            selection_rect: None,
                            is_editable: false,
                            has_selection: true,
                        });
                        synthesized = true;
                    }
                }
            }
        }
    }
    let capture = match capture {
        Some(c) => c,
        None => {
            return None;
        }
    };
    let raw_point = cursor_point();
    let point_info = automation::point_element(raw_point);
    if !is_hotkey {
        let point_text_like = point_is_text_target(point_info);
        let focused_has_text = !capture.selected_text.trim().is_empty()
            || !capture.value_text.trim().is_empty()
            || !capture.document_text.trim().is_empty();
        if !triggers::point_gate_accepts(&policy, point_text_like, focused_has_text) {
            return None;
        }
    }
    let hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::WindowFromPoint(POINT { x: raw_point.0, y: raw_point.1 }) };
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    let selection_bounds = automation::selection_bounds();
    let verification = capture.has_selection || selection_bounds.is_some();
    let focused_rect = automation::focused_element_rect();
    let selection_rect = capture.selection_rect.map(|r| (r.left, r.top, r.right, r.bottom));
    let bounds = selection_rect.or_else(|| focused_rect.map(|r| (r.left, r.top, r.right, r.bottom)));
    let focused = if synthesized {
        None
    } else {
        Some(triggers::FocusInfo {
            control_type: automation::control_type_of(capture.control_type),
            writable: capture.is_editable,
            has_text_pattern: capture.has_selection || !capture.document_text.is_empty(),
            has_selection: capture.has_selection,
            bounds,
        })
    };
    let is_keyboard = matches!(event, hooks::TriggerEvent::KeyboardSelection | hooks::TriggerEvent::CustomHotkey | hooks::TriggerEvent::LongPress);
    let decision = if is_hotkey {
        let decision = triggers::hotkey_decision(
            triggers::is_excluded(&class_of(hwnd), &class_of(root)),
            capture.is_editable,
            capture.has_selection,
        );
        decision
    } else {
        triggers::classify(
            &policy,
            &class_of(hwnd),
            &class_of(root),
            process_name.as_deref().unwrap_or(""),
            raw_point,
            focused,
            point_info.map(|p| p.control_type),
            point_info.map(|p| p.writable).unwrap_or(false),
            point_info.map(|p| p.has_selection).unwrap_or(false),
            point_info.map(|p| p.has_text_pattern).unwrap_or(false),
            is_keyboard,
            true,
            verification,
            point_info.and_then(|p| p.parent_control_type),
        )
    };
    if decision.case == triggers::TriggerCase::Unsupported {
        return None;
    }
    let effective = config::effective_actions(settings);
    let allow_llm = !settings.encrypted_api_key.is_empty();
    let actions = visible_actions(&effective, allow_llm, decision);
    if actions.is_empty() {
        return None;
    }
    let child = spawn_overlay(state_path, dismiss_path, &actions, raw_point, settings.overlay_icon_only, settings.theme);
    let visible = actions.into_iter().map(|(i, _)| i).collect();
    Some(TriggerOutcome {
        capture,
        child,
        visible,
    })
}

fn visible_actions(
    actions: &[config::ActionProfile],
    allow_llm: bool,
    decision: triggers::TriggerDecision,
) -> Vec<(usize, config::ActionProfile)> {
    let mut out = Vec::new();
    for (index, action) in actions.iter().enumerate() {
        let visible = actions::is_visible(action, decision.is_editable, decision.has_text, allow_llm);
        if visible {
            out.push((index, action.clone()));
        }
    }
    out
}

fn spawn_overlay(
    state_path: &std::path::Path,
    dismiss_path: &std::path::Path,
    actions: &[(usize, config::ActionProfile)],
    point: (i32, i32),
    icon_only: bool,
    theme: config::Theme,
) -> Option<Child> {
    let dpi = monitor_dpi_for(point);
    let point = to_logical_with_dpi(point, dpi);
    let buttons: Vec<overlay::OverlayButton> = actions
        .iter()
        .map(|(_, a)| {
            let mode = if icon_only && !a.icon.is_empty() {
                config::ButtonDisplayMode::IconOnly
            } else {
                a.display_mode
            };
            match mode {
                config::ButtonDisplayMode::TextOnly => overlay::OverlayButton {
                    text: a.name.clone(),
                    icon: None,
                },
                config::ButtonDisplayMode::IconOnly => overlay::OverlayButton {
                    text: String::new(),
                    icon: if a.icon.is_empty() {
                        None
                    } else {
                        Some(a.icon.clone())
                    },
                },
                config::ButtonDisplayMode::TextAndIcon => overlay::OverlayButton {
                    text: a.name.clone(),
                    icon: if a.icon.is_empty() {
                        None
                    } else {
                        Some(a.icon.clone())
                    },
                },
            }
        })
        .collect();
    let content_w = buttons
        .iter()
        .map(|b| {
            let text = if b.text.is_empty() {
                0.0
            } else {
                b.text.chars().count() as f32 * 7.0 + 20.0
            };
            let icon = if b.icon.is_some() { 18.0 } else { 0.0 };
            (text + icon).max(44.0)
        })
        .sum::<f32>();
    let width = content_w + 10.0 * (buttons.len().saturating_sub(1) as f32) + 24.0;
    let area = to_logical_rect(popup::work_area(), dpi);
    let width_i = width as i32;
    let x = (point.0 - width_i / 2).clamp(
        area.left + 4,
        (area.right - width_i - 4).max(area.left + 4),
    );
    let y = if point.1 - 56 >= area.top + 4 {
        point.1 - 56
    } else {
        (point.1 + 12)
            .min(area.bottom - 52)
            .max(area.top + 4)
    };
    let state = overlay::OverlayState {
        buttons: buttons.clone(),
        x,
        y,
        width,
        theme,
    };
    let _ = std::fs::remove_file(dismiss_path);
    let json = serde_json::to_string(&state).unwrap_or_default();
    if std::fs::write(state_path, json).is_err() {
        return None;
    }
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return None,
    };
    Command::new(exe)
        .arg("--overlay")
        .arg("--state")
        .arg(state_path)
        .arg("--dismiss")
        .arg(dismiss_path)
        .spawn()
        .ok()
}

fn spawn_child(mode: &str, args: &[String]) -> Option<Child> {
    let exe = std::env::current_exe().ok()?;
    let mut command = Command::new(exe);
    command.arg(mode);
    for arg in args {
        command.arg(arg);
    }
    command.spawn().ok()
}

#[allow(clippy::too_many_arguments)]
fn execute(
    action: &config::ActionProfile,
    capture: Option<&automation::CaptureResult>,
    settings: &config::AppSettings,
    llm_tx: &std::sync::mpsc::Sender<LlmOutcome>,
    index: usize,
    anchor: (i32, i32, i32, i32),
    processing_state_path: &std::path::Path,
    processing_dismiss_path: &std::path::Path,
    processing_child: &mut Option<Child>,
) -> bool {
    let effective_capture = match automation::capture() {
        Some(fresh) if !fresh.selected_text.trim().is_empty() => Some(fresh),
        _ => capture.cloned(),
    };
    let selected = effective_capture.as_ref().map(|c| c.selected_text.clone()).unwrap_or_default();
    let action_type = action.action_type();
    match action_type {
        actions::ActionType::DirectCopy => {
            clipboard::copy_to_clipboard(&selected);
        }
        actions::ActionType::Cut => {
            clipboard::copy_to_clipboard(&selected);
            clipboard::send_vk(0x2E);
        }
        actions::ActionType::Paste => {
            clipboard::paste();
        }
        actions::ActionType::SimulateKey => {
            if let Some(vk) = actions::simulate_key_vk(&action.prompt_format) {
                clipboard::send_vk(vk);
            }
        }
        actions::ActionType::SelectAll => {
            clipboard::select_all();
        }
        actions::ActionType::Browser => {
            clipboard::browser_search(&selected);
        }
        _ => {
            let (prompt, system) = actions::build_prompt(action, &selected);
            let api_key = dpapi::unprotect(&settings.encrypted_api_key).unwrap_or_default();
            let request = llm::LlmRequest {
                base_url: settings.api_base_url.clone(),
                api_key,
                model: settings.model_name.clone(),
                prompt,
                system,
            };
            let tx = llm_tx.clone();
            let captured = effective_capture;
            std::thread::spawn(move || {
                let text = llm::call(&request);
                let _ = tx.send(LlmOutcome {
                    action_index: index,
                    text,
                    capture: captured,
                    anchor,
                });
            });
            let pill_text = i18n::text(&settings.language, "Str_Processing");
            spawn_processing_pill(
                settings,
                &pill_text,
                anchor,
                processing_state_path,
                processing_dismiss_path,
                processing_child,
            );
            return true;
        }
    }
    false
}

fn dismiss_processing_pill(child: &mut Option<Child>, path: &std::path::Path) {
    if child.is_some() {
        let _ = std::fs::write(path, "1");
    }
}

fn retire_processing_pill(child: &mut Option<Child>, path: &std::path::Path) {
    if child.is_none() {
        return;
    }
    let _ = std::fs::write(path, "1");
    let start = Instant::now();
    while child.is_some() && start.elapsed() < std::time::Duration::from_millis(400) {
        if let Some(c) = child.as_mut() {
            if let Ok(Some(_)) = c.try_wait() {
                *child = None;
                return;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    if let Some(mut c) = child.take() {
        let _ = c.kill();
    }
}

fn spawn_processing_pill(
    settings: &config::AppSettings,
    text: &str,
    anchor: (i32, i32, i32, i32),
    state_path: &std::path::Path,
    dismiss_path: &std::path::Path,
    processing_child: &mut Option<Child>,
) {
    let cursor = cursor_point();
    let dpi = monitor_dpi_for(cursor);
    let logical = to_logical_rect(
        popup::RectData {
            left: anchor.0,
            top: anchor.1,
            right: anchor.2,
            bottom: anchor.3,
        },
        dpi,
    );
    let width = (text.chars().count() as f32 * 7.0 + 54.0).max(120.0).min(280.0);
    let state = processing::ProcessingState {
        x: logical.left,
        y: logical.top,
        width,
        height: 40.0,
        text: text.to_string(),
        theme: settings.theme,
    };
    if let Ok(json) = serde_json::to_string(&state) {
        if std::fs::write(state_path, json).is_ok() {
            let _ = std::fs::remove_file(dismiss_path);
            let child = spawn_child(
                "--processing",
                &[
                    String::from("--state"),
                    state_path.to_string_lossy().into_owned(),
                    String::from("--dismiss"),
                    dismiss_path.to_string_lossy().into_owned(),
                ],
            );
            if let Some(c) = child {
                *processing_child = Some(c);
            }
        }
    }
}

fn show_error_popup(
    outcome: LlmOutcome,
    settings: &config::AppSettings,
    popup_path: &std::path::Path,
    popup_child: &mut Option<Child>,
) {
    let error = match outcome.text {
        Ok(_) => return,
        Err(e) => e,
    };
    if popup_child.is_some() {
        return;
    }
    let cursor_raw = cursor_point();
    let dpi = monitor_dpi_for(cursor_raw);
    let selection = outcome
        .capture
        .as_ref()
        .and_then(|c| c.selection_rect)
        .map(|r| {
            to_logical_rect(
                popup::RectData {
                    left: r.left,
                    top: r.top,
                    right: r.right,
                    bottom: r.bottom,
                },
                dpi,
            )
        });
    let action_bar = to_logical_rect(
        popup::RectData {
            left: outcome.anchor.0,
            top: outcome.anchor.1,
            right: outcome.anchor.2,
            bottom: outcome.anchor.3,
        },
        dpi,
    );
    let cursor = to_logical_with_dpi(cursor_raw, dpi);
    let size = (420, 180);
    let (x, y) = popup::calculate_position(
        settings.popup_placement,
        cursor,
        selection,
        Some(action_bar),
        to_logical_rect(popup::work_area(), dpi),
        size,
    );
    let state = popup::PopupState {
        text: error.clone(),
        mode: settings.popup_placement,
        cursor,
        selection,
        action_bar: Some(action_bar),
        x,
        y,
        width: size.0 as f32,
        height: size.1 as f32,
        auto_close_seconds: if settings.popup_auto_close_enabled {
            Some(settings.popup_auto_close_seconds)
        } else {
            None
        },
        theme: settings.theme,
        error: Some(error),
    };
    if let Ok(json) = serde_json::to_string(&state) {
        if std::fs::write(popup_path, json).is_ok() {
            let child = spawn_child(
                "--popup",
                &[String::from("--state"), popup_path.to_string_lossy().into_owned()],
            );
            if let Some(c) = child {
                *popup_child = Some(c);
            }
        }
    }
}

fn apply_llm_result(
    outcome: LlmOutcome,
    settings: &config::AppSettings,
    popup_path: &std::path::Path,
    popup_child: &mut Option<Child>,
) {
    let text = match outcome.text {
        Ok(text) => text,
        Err(_) => return,
    };
    let effective = config::effective_actions(settings);
    let action = match effective.get(outcome.action_index) {
        Some(action) => action.clone(),
        None => return,
    };
    match action.action_type() {
        actions::ActionType::Replace => {
            automation::replace_selection(&text);
        }
        actions::ActionType::Copy => {
            clipboard::copy_to_clipboard(&text);
        }
        _ => {
            if popup_child.is_some() {
                return;
            }
            let cursor_raw = cursor_point();
            let dpi = monitor_dpi_for(cursor_raw);
            let selection = outcome
                .capture
                .as_ref()
                .and_then(|c| c.selection_rect)
                .map(|r| {
                    to_logical_rect(
                        popup::RectData {
                            left: r.left,
                            top: r.top,
                            right: r.right,
                            bottom: r.bottom,
                        },
                        dpi,
                    )
                });
            let action_bar = to_logical_rect(
                popup::RectData {
                    left: outcome.anchor.0,
                    top: outcome.anchor.1,
                    right: outcome.anchor.2,
                    bottom: outcome.anchor.3,
                },
                dpi,
            );
            let cursor = to_logical_with_dpi(cursor_raw, dpi);
            let size = (420, 180);
            let (x, y) = popup::calculate_position(
                settings.popup_placement,
                cursor,
                selection,
                Some(action_bar),
                to_logical_rect(popup::work_area(), dpi),
                size,
            );
            let state = popup::PopupState {
                text: text.clone(),
                mode: settings.popup_placement,
                cursor,
                selection,
                action_bar: Some(action_bar),
                x,
                y,
                width: size.0 as f32,
                height: size.1 as f32,
                auto_close_seconds: if settings.popup_auto_close_enabled {
                    Some(settings.popup_auto_close_seconds)
                } else {
                    None
                },
                theme: settings.theme,
                error: None,
            };
            if let Ok(json) = serde_json::to_string(&state) {
                if std::fs::write(popup_path, json).is_ok() {
                    let child = spawn_child(
                        "--popup",
                        &[String::from("--state"), popup_path.to_string_lossy().into_owned()],
                    );
                    if let Some(c) = child {
                        *popup_child = Some(c);
                    }
                }
            }
        }
    }
}

fn dismiss(path: &std::path::Path, last_dismiss: &mut Instant, overlay_running: bool) {
    if !overlay_running {
        return;
    }
    let _ = std::fs::write(path, "1");
    *last_dismiss = Instant::now();
}

fn refresh_tray(
    handle: &mut Option<tray::Tray>,
    settings: &config::AppSettings,
    pending: &Option<updates::PendingUpdate>,
) {
    if let Some(t) = handle {
        t.apply_text(
            &settings.language,
            pending.as_ref().map(|u| u.version.as_str()),
        );
    }
}

fn cursor_point() -> (i32, i32) {
    let mut point = POINT { x: 0, y: 0 };
    let _ = unsafe { GetCursorPos(&mut point) };
    (point.x, point.y)
}

fn monitor_dpi_for(pt: (i32, i32)) -> u32 {
    let monitor = unsafe {
        windows::Win32::Graphics::Gdi::MonitorFromPoint(
            POINT { x: pt.0, y: pt.1 },
            windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST,
        )
    };
    if !monitor.0.is_null() {
        let mut xi = 0u32;
        let mut yi = 0u32;
        let ok = unsafe {
            windows::Win32::UI::HiDpi::GetDpiForMonitor(
                monitor,
                windows::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI,
                &mut xi,
                &mut yi,
            )
        };
        if ok.is_ok() && xi > 0 {
            return xi;
        }
    }
    unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() }
}

fn to_logical_with_dpi(pt: (i32, i32), dpi: u32) -> (i32, i32) {
    if dpi > 0 && dpi != 96 {
        (
            (pt.0 as i64 * 96 / dpi as i64) as i32,
            (pt.1 as i64 * 96 / dpi as i64) as i32,
        )
    } else {
        pt
    }
}

fn to_logical_rect(r: popup::RectData, dpi: u32) -> popup::RectData {
    let (l, t) = to_logical_with_dpi((r.left, r.top), dpi);
    let (rt, b) = to_logical_with_dpi((r.right, r.bottom), dpi);
    popup::RectData {
        left: l,
        top: t,
        right: rt,
        bottom: b,
    }
}

fn class_of(hwnd: HWND) -> String {
    if hwnd.0.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n as usize])
}

fn overlay_rect() -> Option<RECT> {
    let hwnd = unsafe {
        windows::Win32::UI::WindowsAndMessaging::FindWindowW(
            windows::core::PCWSTR::null(),
            windows::core::w!("ToastBar action bar"),
        )
    }
    .ok()?;
    let mut rect = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    Some(rect)
}
