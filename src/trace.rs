use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Once;
use std::sync::OnceLock;

static INIT: Once = Once::new();

static VERBOSE: OnceLock<bool> = OnceLock::new();

pub fn verbose() -> bool {
    *VERBOSE.get_or_init(|| {
        std::env::var("TOASTBAR_VERBOSE")
            .map(|v| v.eq_ignore_ascii_case("1") || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn log_path() -> Option<std::path::PathBuf> {
    std::env::var("TOASTBAR_LOG")
        .ok()
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.join("toastbar.log")))
        })
}

pub fn init_file() -> bool {
    INIT.call_once(|| {
        if let Some(path) = log_path() {
            let _ = OpenOptions::new().create(true).append(true).open(path);
        }
    });
    true
}

pub fn log(msg: impl AsRef<str>) {
    let _ = init_file();
    if let Some(path) = log_path() {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "[{ts}] {}", msg.as_ref());
        }
    }
}
