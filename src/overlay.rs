use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Key, Pos2, Rect, Sense, Shadow,
    Stroke, ViewportBuilder, Vec2,
};
use serde::{Deserialize, Serialize};

use crate::themes::{popup_palette, PopupPalette};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OverlayButton {
    pub text: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OverlayState {
    pub buttons: Vec<OverlayButton>,
    pub x: i32,
    pub y: i32,
    pub width: f32,
    #[serde(default)]
    pub theme: crate::config::Theme,
}

const PILL_H: f32 = 48.0;
const PILL_RADIUS: u8 = 22;
const AUTO_HIDE_SECS: u64 = 10;

mod win32_dwm {
    use std::os::raw::c_void;

    #[link(name = "dwmapi")]
    extern "system" {
        pub fn DwmExtendFrameIntoClientArea(
            hwnd: *mut c_void,
            margins: *const DwmMargins,
        ) -> i32;
        pub fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attr: u32,
            data: *const c_void,
            size: u32,
        ) -> i32;
    }

    pub const DWMWA_BORDER_COLOR: u32 = 34;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct DwmMargins {
        pub cx_left_window: i32,
        pub cy_top_window: i32,
        pub cx_right_window: i32,
        pub cy_bottom_window: i32,
    }

    pub const NO_SHADOW: DwmMargins = DwmMargins {
        cx_left_window: -1,
        cy_top_window: -1,
        cx_right_window: -1,
        cy_bottom_window: -1,
    };

    #[link(name = "user32")]
    extern "system" {
        pub fn SetWindowLongPtrW(hwnd: *mut c_void, index: i32, new_style: isize) -> isize;
        pub fn GetWindowLongPtrW(hwnd: *mut c_void, index: i32) -> isize;
        pub fn CreateRoundRectRgn(x1: i32, y1: i32, x2: i32, y2: i32, w: i32, h: i32) -> isize;
        pub fn SetWindowRgn(hwnd: *mut c_void, hrgn: isize, bredraw: i32) -> i32;
        pub fn GetDpiForWindow(hwnd: *mut c_void) -> u32;
        pub fn GetWindowRect(hwnd: *mut c_void, rect: *mut RECT) -> i32;
        pub fn SetWindowPos(
            hwnd: *mut c_void,
            insert_after: *mut c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct RECT {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    pub const GWL_EXSTYLE: i32 = -20;
    pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
    pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    pub const SWP_NOZORDER: u32 = 0x0004;
    pub const SWP_NOACTIVATE: u32 = 0x0010;
}

pub fn run_overlay(state: OverlayState, dismiss_path: std::path::PathBuf) -> i32 {
    let vb = ViewportBuilder::default()
        .with_title("ToastBar action bar")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_resizable(false)
        .with_maximized(false)
        .with_position((state.x as f32, state.y as f32))
        .with_inner_size(egui::vec2(state.width, PILL_H));

    let opts = eframe::NativeOptions {
        viewport: vb,
        ..Default::default()
    };

    let exit_code = std::sync::Arc::new(std::sync::Mutex::new(0i32));
    let app = OverlayApp::new(state, dismiss_path, exit_code.clone());
    let _ = eframe::run_native(
        "toastbar-overlay",
        opts,
        Box::new(move |cc: &eframe::CreationContext<'_>| {
            let mut fonts = FontDefinitions::default();
            let mut mdl2_fonts: Vec<String> = Vec::new();
            if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\segmdl2.ttf") {
                fonts.font_data.insert("segmdl2".to_string(), std::sync::Arc::new(FontData::from_owned(data)));
                mdl2_fonts.push("segmdl2".to_string());
            }
            if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
                fonts.font_data.insert("seguisym".to_string(), std::sync::Arc::new(FontData::from_owned(data)));
                mdl2_fonts.push("seguisym".to_string());
            }
            if !mdl2_fonts.is_empty() {
                fonts.families.insert(FontFamily::Name("MDL2".into()), mdl2_fonts);
            }
            cc.egui_ctx.set_fonts(fonts);
            let mut app = app;
            app.attach(cc);
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    );
    let code = *exit_code.lock().unwrap();
    code
}

struct OverlayApp {
    state: OverlayState,
    dismiss_path: std::path::PathBuf,
    closed: bool,
    last_activity: std::time::Instant,
    hwnd: usize,
    exit_code: std::sync::Arc<std::sync::Mutex<i32>>,
    pal: PopupPalette,
}

impl OverlayApp {
    fn new(
        state: OverlayState,
        dismiss_path: std::path::PathBuf,
        exit_code: std::sync::Arc<std::sync::Mutex<i32>>,
    ) -> Self {
        let pal = popup_palette(state.theme);
        Self {
            state,
            dismiss_path,
            closed: false,
            last_activity: std::time::Instant::now(),
            hwnd: 0,
            exit_code,
            pal,
        }
    }

    fn attach(&mut self, cc: &eframe::CreationContext<'_>) {
        #[cfg(target_os = "windows")]
        if let Some(window) = cc.winit_window() {
            use winit::platform::windows::WindowExtWindows as _;
            window.set_undecorated_shadow(false);
        }
        #[cfg(target_os = "windows")]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = cc.window_handle() {
                if let RawWindowHandle::Win32(w) = handle.as_raw() {
                    self.hwnd = w.hwnd.get() as usize;
                }
            }
        }
    }

    fn configure_window(&self) {
        let hwnd = self.hwnd as *mut std::os::raw::c_void;
        if hwnd.is_null() {
            return;
        }
        unsafe {
            let _ = win32_dwm::DwmExtendFrameIntoClientArea(hwnd, &win32_dwm::NO_SHADOW);
            let border_none: u32 = 0xFFFF_FFFE;
            let _ = win32_dwm::DwmSetWindowAttribute(
                hwnd,
                win32_dwm::DWMWA_BORDER_COLOR,
                &border_none as *const _ as *const std::os::raw::c_void,
                4,
            );
            let want = win32_dwm::GetWindowLongPtrW(hwnd, win32_dwm::GWL_EXSTYLE) as u32
                | win32_dwm::WS_EX_NOACTIVATE
                | win32_dwm::WS_EX_TOOLWINDOW;
            let _ = win32_dwm::SetWindowLongPtrW(hwnd, win32_dwm::GWL_EXSTYLE, want as isize);
            let dpi = win32_dwm::GetDpiForWindow(hwnd) as f32 / 96.0;
            let w = (self.state.width * dpi).round() as i32;
            let h = (PILL_H * dpi).round() as i32;
            let r = (PILL_RADIUS as f32 * 2.0 * dpi).round() as i32;
            let region = win32_dwm::CreateRoundRectRgn(0, 0, w, h, r, r);
            let _ = win32_dwm::SetWindowRgn(hwnd, region, 1);
        }
    }

    fn resize_window(&mut self, desired_width_points: f32) {
        let hwnd = self.hwnd as *mut std::os::raw::c_void;
        if hwnd.is_null() {
            return;
        }
        unsafe {
            let mut cur = win32_dwm::RECT::default();
            if win32_dwm::GetWindowRect(hwnd, &mut cur) == 0 {
                return;
            }
            let dpi = win32_dwm::GetDpiForWindow(hwnd) as f32 / 96.0;
            let new_w = (desired_width_points * dpi).round() as i32;
            if new_w > 0 && new_w != cur.right - cur.left {
                let wa = crate::popup::work_area();
                let max_left = (wa.right - new_w - 4).max(wa.left + 4);
                let left = ((cur.left + cur.right) / 2 - new_w / 2).clamp(wa.left + 4, max_left);
                let _ = win32_dwm::SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    left,
                    cur.top,
                    new_w,
                    cur.bottom - cur.top,
                    win32_dwm::SWP_NOZORDER | win32_dwm::SWP_NOACTIVATE,
                );
            }
            self.state.width = desired_width_points;
        }
    }

    fn close(&mut self, root_ui: &mut egui::Ui, code: i32) {
        if self.closed {
            return;
        }
        self.closed = true;
        *self.exit_code.lock().unwrap() = code;
        root_ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for OverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.configure_window();
        root_ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        if self.dismiss_path.exists() {
            let _ = std::fs::remove_file(&self.dismiss_path);
            self.close(root_ui, 0);
            return;
        }
        if self.closed {
            return;
        }
        if root_ui.input(|i| i.key_pressed(Key::Escape)) {
            self.close(root_ui, 0);
            return;
        }

        let rect = root_ui.ctx().viewport_rect();
        let hovering = root_ui.input(|i| {
            i.pointer
                .interact_pos()
                .map(|p| rect.contains(p))
                .unwrap_or(false)
        });
        if hovering {
            self.last_activity = std::time::Instant::now();
        } else if self.last_activity.elapsed() >= std::time::Duration::from_secs(AUTO_HIDE_SECS) {
            self.close(root_ui, 0);
            return;
        }
        root_ui.painter().add(
            Shadow {
                offset: [0, 0],
                blur: 18,
                spread: 0,
                color: self.pal.glow,
            }
            .as_shape(rect, CornerRadius::same(PILL_RADIUS)),
        );
        root_ui
            .painter()
            .rect_filled(rect, CornerRadius::same(PILL_RADIUS), self.pal.card_bg);
        let inset = rect.shrink(2.0);
        root_ui.painter().rect_stroke(
            inset,
            CornerRadius::same(PILL_RADIUS),
            Stroke::new(1.5, self.pal.border),
            egui::StrokeKind::Inside,
        );

        let buttons = self.state.buttons.clone();
        let mut widths = Vec::new();
        let mut galleys = Vec::new();
        let mut icon_galleys = Vec::new();
        for button in &buttons {
            let galley = if button.text.is_empty() {
                None
            } else {
                Some(root_ui.painter().layout_no_wrap(button.text.clone(), FontId::proportional(11.0), self.pal.button_fg))
            };
            let icon_galley = button.icon.as_ref().and_then(|icon| {
                let galley = root_ui.painter().layout_no_wrap(
                    icon.clone(),
                    FontId::new(13.0, FontFamily::Name("MDL2".into())),
                    self.pal.button_fg,
                );
                Some(galley)
            });
            let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
            let icon_w = icon_galley.as_ref().map(|g| g.size().x + 6.0).unwrap_or(0.0);
            let pad = if galley.is_some() { 20.0 } else { 0.0 };
            widths.push((text_w + icon_w + pad).max(44.0));
            galleys.push(galley);
            icon_galleys.push(icon_galley);
        }
        let gap = 10.0;
        let total = widths.iter().sum::<f32>() + gap * (buttons.len().saturating_sub(1) as f32);
        let desired = total + 24.0;
        if (desired - self.state.width).abs() > 0.5 {
            self.resize_window(desired);
            root_ui.ctx().request_repaint();
        }
        let content_y = rect.center().y;
        let mut x = rect.min.x + (rect.width() - total) * 0.5;
        let mut picked: Option<usize> = None;

        for i in 0..buttons.len() {
            if i > 0 {
                let gap_start = x;
                x += gap;
                root_ui.painter().vline(
                    gap_start + gap * 0.5,
                    (content_y - 7.0)..=(content_y + 7.0),
                    Stroke::new(1.0, self.pal.divider),
                );
            }
            let w = widths[i];
            let btn_rect = Rect::from_min_size(Pos2::new(x, content_y - 18.0), Vec2::new(w, 36.0));
            let clicked = root_ui
                .scope_builder(
                    egui::UiBuilder::new().max_rect(btn_rect),
                    |ui| {
                        let (_rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
                        resp.clicked()
                    },
                )
                .inner;
            let hovered = root_ui.input(|input| {
                input
                    .pointer
                    .interact_pos()
                    .map(|p| btn_rect.contains(p))
                    .unwrap_or(false)
            });
            let pressed = hovered
                && root_ui.input(|input| input.pointer.button_down(egui::PointerButton::Primary));
            let fill = if pressed {
                self.pal.button_pressed_bg
            } else if hovered {
                self.pal.button_hover_bg
            } else {
                Color32::TRANSPARENT
            };
            root_ui
                .painter()
                .rect_filled(btn_rect, CornerRadius::same(16), fill);
            let text_color = if hovered { self.pal.button_hover_fg } else { self.pal.button_fg };
            let icon_galley = &icon_galleys[i];
            let galley = &galleys[i];
            let icon_w = icon_galley.as_ref().map(|g| g.size().x + 6.0).unwrap_or(0.0);
            let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
            let content_w = icon_w + text_w;
            let mut cursor_x = btn_rect.center().x - content_w * 0.5;
            if let Some(g) = icon_galley {
                let pos = Pos2::new(cursor_x, content_y - g.size().y * 0.5);
                root_ui.painter().galley(pos, g.clone(), text_color);
                cursor_x += icon_w;
            }
            if let Some(g) = galley {
                let pos = Pos2::new(cursor_x, content_y - g.size().y * 0.5);
                root_ui.painter().galley(pos, g.clone(), text_color);
            }
            if clicked {
                picked = Some(i);
            }
            x += w;
        }

        if let Some(index) = picked {
            self.close(root_ui, 100 + index as i32);
        }
    }
}
