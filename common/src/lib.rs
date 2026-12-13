//! Shared by PlayGTAVI.exe and the setup: language, settings, VODKA's config, message boxes, the Windows 7 frame helpers.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW;

pub const PRODUCT: &str = "FaithfulVI";
pub const GAME_NAME: &str = "Grand Theft Auto VI";
pub const DEFAULT_VODKA: &str = r"C:\Program Files\vodka-win64\vodka-launcher.exe";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// GitHub repo the update check reads releases from
pub const REPO: &str = "Liovera/FaithfulVI-Aero";

static TR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
/// Turkish when Windows' display language is Turkish
pub fn is_tr() -> bool {
    *TR.get_or_init(|| unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3FF == 0x1F)
}
/// Force a language (the setup's /tr and /en); only before the first t()
pub fn force_tr(tr: bool) { let _ = TR.set(tr); }
pub fn t<'a>(en: &'a str, tr: &'a str) -> &'a str { if is_tr() { tr } else { en } }

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// MB_ICONINFORMATION 0x40, MB_ICONERROR 0x10, MB_YESNO|MB_ICONWARNING|MB_DEFBUTTON2 0x134; returns the button id
pub fn message(text: &str, flags: u32) -> i32 {
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide(GAME_NAME).as_ptr(), flags | 0x40000 /* topmost */) }
}

fn appdata() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()) }

// ---------- our settings: %APPDATA%\FaithfulVI\settings.json ----------

pub fn settings_dir() -> PathBuf { appdata().join(PRODUCT) }
/// Where versions before the FaithfulVI name kept settings (read once, removed by uninstall)
pub fn old_settings_dir() -> PathBuf { appdata().join("Liovera GTA VI Launcher") }
fn settings_file() -> PathBuf { settings_dir().join("settings.json") }

#[derive(Clone, Debug, PartialEq)]
pub struct Settings { pub discord: bool, pub tray_launcher: bool, pub vodka_launcher: String, /** update the user said No to */ pub skip_update: String }

impl Settings {
    pub fn load() -> Settings {
        let v: Value = std::fs::read_to_string(settings_file())
            .or_else(|_| std::fs::read_to_string(old_settings_dir().join("settings.json")))
            .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({}));
        Settings {
            discord: v["discord"].as_bool().unwrap_or(true),
            tray_launcher: v["trayLauncher"].as_bool().unwrap_or(true),
            vodka_launcher: v["vodkaLauncher"].as_str().unwrap_or(DEFAULT_VODKA).to_string(),
            skip_update: v["skipUpdate"].as_str().unwrap_or_default().to_string(),
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(settings_dir())?;
        let v = json!({ "discord": self.discord, "trayLauncher": self.tray_launcher, "vodkaLauncher": self.vodka_launcher, "skipUpdate": self.skip_update });
        std::fs::write(settings_file(), serde_json::to_string_pretty(&v).unwrap())
    }
}

// ---------- VODKA's launcher settings ----------

pub fn vodka_config_path() -> PathBuf { appdata().join(r"app.skuza.vodka\launcher-config.json") }

/// A path from VODKA's launcher settings ("gameDir", "larpExe", "modsDir"), wherever it sits in the file
pub fn vodka_setting(key: &str) -> Option<String> {
    fn find<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
        match v {
            Value::Object(m) => m.get(key).and_then(Value::as_str).or_else(|| m.values().find_map(|c| find(c, key))),
            _ => None,
        }
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(vodka_config_path()).ok()?).ok()?;
    find(&v, key).filter(|s| !s.is_empty()).map(str::to_string)
}

/// VODKA's own mods folder, beside vodka.exe: the only place VODKA 0.7.0+ loads mods from
pub fn vodka_mods_dir() -> Option<PathBuf> {
    vodka_setting("larpExe").and_then(|e| Path::new(&e).parent().map(|p| p.join("mods")))
}

// ---------- our own Windows 7 frame ----------

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

/// Rounded corners for our own Windows 7 frame (the frame is drawn opaque by the UI). Windows 11 rounds the window
/// itself, antialiased and with its shadow; earlier Windows get a window region with the same corners, sized to the
/// window: call again when its size changes.
pub fn round_corners(h: HWND) {
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows_sys::Win32::UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::GetWindowRect};
    unsafe {
        let round = 2i32;  // DWMWCP_ROUND
        if DwmSetWindowAttribute(h, 33, &round as *const i32 as _, 4) == 0 { return; }
        let mut r = std::mem::zeroed();
        if GetWindowRect(h, &mut r) == 0 { return; }
        let d = (16 * GetDpiForWindow(h).max(96) / 96) as i32;  // 8 px radius, like the frame's drawn border
        // The system owns the region once it's set
        SetWindowRgn(h, CreateRoundRectRgn(0, 0, r.right - r.left + 1, r.bottom - r.top + 1, d, d), 1);
    }
}

/// `round_corners` once a size change has reached the native window (Slint resizes it a moment after its layout)
pub fn round_corners_soon<C: slint::ComponentHandle + 'static>(c: &C) {
    let w = c.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
        if let Some(h) = w.upgrade().and_then(|c| hwnd(c.window())) { round_corners(h); }
    });
}

/// Our own caption was pressed: let Windows move the window (with snapping), like a press on a native caption.
/// Runs after the press is handled. Slint never sees the release once Windows runs the move, so its grab is ended
/// first, or every later click would go to the caption.
pub fn start_drag<C: slint::ComponentHandle + 'static>(c: &C) {
    let w = c.as_weak();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let Some(c) = w.upgrade() else { return };
        let Some(h) = hwnd(c.window()) else { return };
        c.window().dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position: slint::LogicalPosition::new(0.0, 0.0), button: slint::platform::PointerEventButton::Left });
        use windows_sys::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::ReleaseCapture, WindowsAndMessaging::*}};
        unsafe {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            ReleaseCapture();
            PostMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, ((p.y as isize & 0xFFFF) << 16) | (p.x as isize & 0xFFFF));
        }
    });
}
