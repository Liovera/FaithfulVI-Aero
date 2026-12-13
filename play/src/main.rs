//! PlayGTAVI.exe: opens the VODKA launcher, and while VODKA runs the game:
//!  - hides the launcher in the tray ("Grand Theft Auto VI" icon; left click opens the settings flyout)
//!  - tray menu: show launcher, stop game, exit game and launcher, settings flyout
//!  - Discord activity "Grand Theft Auto VI"
//! It also puts the title mod (faithfulvi_title.dll) into VODKA's mods folder before each launch.
//! Quits once the launcher is closed and no game runs.
#![windows_subsystem = "windows"]
use common::{t, wide, Settings, GAME_NAME};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

mod dialog;
mod discord;
mod procs;
mod update;

slint::include_modules!();

const MOD_FILE: &str = "faithfulvi_title.dll";

thread_local! {
    /// When the flyout last closed itself on losing focus
    static FLYOUT_CLOSED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// Shared with the Discord thread
pub struct Shared { pub game: Option<(u32, i64)>, pub discord: bool }

struct Playing {
    game: procs::Proc,
    launcher_hwnd: HWND,
    launcher_shown: bool,
    _tray: TrayIcon,
}

fn main() {
    // PlayGTAVI.exe /settings: just the settings flyout (for checking it without starting the game)
    if std::env::args().any(|a| a.eq_ignore_ascii_case("/settings")) {
        let s = Settings::load();
        let shared = Arc::new(Mutex::new(Shared { game: None, discord: s.discord }));
        let flyout = Flyout::new().unwrap();
        setup_flyout(&flyout, &Rc::new(RefCell::new(s)), &shared, &Rc::default());
        show_flyout(&flyout, procs::find_game().is_some());
        let _ = slint::run_event_loop();  // ends when the flyout closes
        return;
    }
    // PlayGTAVI.exe /menu: just the tray menu at the mouse (for checking it without starting the game)
    if std::env::args().any(|a| a.eq_ignore_ascii_case("/menu")) {
        let menu = TrayMenu::new().unwrap();
        setup_menu(&menu, &Rc::default());
        show_menu(&menu);
        let _ = slint::run_event_loop();  // ends when the menu closes
        return;
    }
    // VODKA runs the game inside vodka.exe, so any vodka.exe means the game is up
    if !procs::find("vodka.exe").is_empty() {
        common::message(t("Grand Theft Auto VI is already running.", "Grand Theft Auto VI zaten çalışıyor."), 0x40);
        return;
    }
    // A newer release? Its setup replaces this exe, so quit for it
    if update::offer() { return; }
    let settings = Settings::load();
    place_title_mod();
    let vodka = PathBuf::from(&settings.vodka_launcher);
    let launcher = match std::process::Command::new(&vodka).current_dir(vodka.parent().unwrap_or(Path::new("."))).spawn() {
        Ok(c) => c,
        Err(e) => {
            common::message(&format!("{}\n{}\n\n{e}", t("Could not open the VODKA launcher:", "VODKA başlatıcısı açılamadı:"), vodka.display()), 0x10);
            return;
        }
    };
    let launcher = Rc::new(RefCell::new(launcher));

    let shared = Arc::new(Mutex::new(Shared { game: None, discord: settings.discord }));
    discord::spawn(shared.clone());

    let flyout = Flyout::new().unwrap();
    let playing: Rc<RefCell<Option<Playing>>> = Rc::default();
    let settings_rc = Rc::new(RefCell::new(settings.clone()));
    setup_flyout(&flyout, &settings_rc, &shared, &playing);
    let menu = TrayMenu::new().unwrap();
    let action = Rc::new(std::cell::Cell::new(None));
    setup_menu(&menu, &action);

    let timer = slint::Timer::default();
    let mut next_scan = Instant::now();
    let fw = flyout.as_weak();
    let mw = menu.as_weak();
    let st = settings_rc.clone();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(200), move || {
        let mut p = playing.borrow_mut();
        // Not playing: look for the game every second, quit once the launcher is gone too
        if p.is_none() {
            if Instant::now() < next_scan { return; }
            next_scan = Instant::now() + Duration::from_secs(1);
            match procs::find_game() {
                Some(game) => {
                    shared.lock().unwrap().game = Some((game.pid, game.started_unix()));
                    *p = Some(start_playing(game));
                }
                None if launcher.borrow_mut().try_wait().map(|s| s.is_some()).unwrap_or(true) => {
                    let _ = slint::quit_event_loop();
                }
                None => {}
            }
            return;
        }
        let pl = p.as_mut().unwrap();
        if pl.game.exited() {
            shared.lock().unwrap().game = None;
            if let Some(f) = fw.upgrade() { let _ = f.hide(); }
            if !pl.launcher_hwnd.is_null() && unsafe { IsWindow(pl.launcher_hwnd) } != 0 {
                unsafe { ShowWindow(pl.launcher_hwnd, SW_RESTORE); }  // game closed: bring the launcher back
            }
            *p = None;
            return;
        }
        // Keep re-hiding: VODKA's own auto-minimize would otherwise make it visible again
        if st.borrow().tray_launcher && !pl.launcher_shown && !pl.launcher_hwnd.is_null() && unsafe { IsWindowVisible(pl.launcher_hwnd) } != 0 {
            unsafe { ShowWindow(pl.launcher_hwnd, SW_HIDE); }
        }
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            match e {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } => {
                    let Some(f) = fw.upgrade() else { continue };
                    // Clicking the icon takes focus from an open flyout, which then closes itself: that click means close
                    let just_closed = FLYOUT_CLOSED.get().is_some_and(|t| t.elapsed() < Duration::from_millis(400));
                    if f.window().is_visible() { let _ = f.hide(); } else if !just_closed { show_flyout(&f, true); }
                }
                TrayIconEvent::Click { button: MouseButton::Right, button_state: MouseButtonState::Up, .. } => {
                    if let Some(m) = mw.upgrade() { m.set_launcher_shown(pl.launcher_shown); show_menu(&m); }
                }
                _ => {}
            }
        }
        // A tray menu pick: run here, where the game is at hand
        let stop_text = t("Unsaved progress will be lost.", "Kaydedilmemiş ilerleme kaybolur.");
        let (yes, no) = (t("Yes", "Evet"), t("No", "Hayır"));
        match action.take() {
            Some(0) => {
                pl.launcher_shown = !pl.launcher_shown;
                if pl.launcher_shown { show_launcher(pl); } else if !pl.launcher_hwnd.is_null() { unsafe { ShowWindow(pl.launcher_hwnd, SW_HIDE); } }
            }
            Some(1) => {
                let targets = vec![(pl.game.pid, procs::find_window(pl.game.pid, "sgaWindowClass"))];
                dialog::ask(dialog::Ask { instruction: t("Stop Grand Theft Auto VI?", "Grand Theft Auto VI durdurulsun mu?"), text: stop_text, yes, no, default_no: true },
                    move |a| if a == Some(true) { procs::stop_gracefully(targets) });
            }
            Some(2) => {
                let mut targets = vec![(pl.game.pid, procs::find_window(pl.game.pid, "sgaWindowClass"))];
                targets.extend(procs::find("vodka-launcher.exe").into_iter().map(|pid| (pid, pl.launcher_hwnd)));
                dialog::ask(dialog::Ask { instruction: t("Close Grand Theft Auto VI and the VODKA launcher?", "Grand Theft Auto VI ve VODKA başlatıcısı kapatılsın mı?"),
                                          text: stop_text, yes, no, default_no: true },
                    move |a| if a == Some(true) { procs::stop_gracefully(targets) });
            }
            Some(3) => { if let Some(f) = fw.upgrade() { show_flyout(&f, true); } }
            _ => {}
        }
    });

    slint::run_event_loop_until_quit().unwrap();
}

fn start_playing(game: procs::Proc) -> Playing {
    // The launcher's MainWindowHandle is a Tao helper window, so find the real Tauri one
    let launcher_hwnd = unsafe { FindWindowW(wide("Tauri Window").as_ptr(), wide("VODKA").as_ptr()) };
    // Left click opens the settings flyout, right click our Aero menu (both handled in the main timer)
    let tray = TrayIconBuilder::new()
        .with_icon(tray_icon::Icon::from_resource(1, None).expect("icon resource"))
        .with_tooltip(GAME_NAME)
        .build()
        .expect("tray icon");
    Playing { game, launcher_hwnd, launcher_shown: false, _tray: tray }
}

// ---------- tray menu ----------

/// The tray menu; a pick is put in `action` for the main timer
fn setup_menu(m: &TrayMenu, action: &Rc<std::cell::Cell<Option<i32>>>) {
    m.set_t_show(t("Show VODKA launcher", "VODKA başlatıcısını göster").into());
    m.set_t_hide(t("Hide VODKA launcher", "VODKA başlatıcısını gizle").into());
    m.set_t_stop(t("Stop game", "Oyunu durdur").into());
    m.set_t_exit(t("Exit game and launcher", "Oyundan ve başlatıcıdan çık").into());
    m.set_t_settings(t("FaithfulVI settings…", "FaithfulVI ayarları…").into());
    let (w, action) = (m.as_weak(), action.clone());
    m.on_activated(move |i| { let _ = w.unwrap().hide(); action.set(Some(i)); });
    let w = m.as_weak();
    m.on_dismiss(move || { let _ = w.unwrap().hide(); });
    close_on_blur(m, || {});
}

/// Opens the menu at the mouse, above and right of it like Windows' own, kept inside the work area
fn show_menu(m: &TrayMenu) {
    m.window().set_position(slint::PhysicalPosition::new(-10000, -10000));  // off screen until measured
    let _ = m.show();
    let w = m.as_weak();
    slint::Timer::single_shot(Duration::from_millis(30), move || {
        let Some(m) = w.upgrade() else { return };
        let Some(h) = common::hwnd(m.window()) else { return };
        unsafe {
            tool_window(h);
            let small = 3i32;  // Windows 7 menus are square: the least rounding DWM offers
            windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(h, 33, &small as *const i32 as _, 4);
            let mut c = POINT { x: 0, y: 0 };
            GetCursorPos(&mut c);
            let mut area: RECT = std::mem::zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut RECT as _, 0);
            let s = m.window().size();
            let (w, h2) = (s.width as i32, s.height as i32);
            let x = if c.x + w > area.right { c.x - w } else { c.x }.max(area.left);
            let y = if c.y - h2 < area.top { c.y } else { c.y - h2 }.min(area.bottom - h2);
            m.window().set_position(slint::PhysicalPosition::new(x, y));
            SetForegroundWindow(h);
        }
    });
}

/// No taskbar button, like a flyout or menu
unsafe fn tool_window(h: HWND) {
    let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
    if ex & WS_EX_TOOLWINDOW as isize == 0 {
        ShowWindow(h, SW_HIDE);
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex | WS_EX_TOOLWINDOW as isize);
        ShowWindow(h, SW_SHOW);
    }
}

/// Hides the window when it loses focus, like Windows' own flyouts and menus
/// (only once it has had focus: Windows may refuse focus to a process the user didn't just click)
fn close_on_blur<C: slint::ComponentHandle + 'static>(c: &C, on_close: impl Fn() + 'static) {
    let w = c.as_weak();
    let had_focus = std::cell::Cell::new(false);
    let timer = Box::leak(Box::new(slint::Timer::default()));
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
        let Some(c) = w.upgrade() else { return };
        if !c.window().is_visible() { had_focus.set(false); return; }
        if let Some(h) = common::hwnd(c.window()) {
            let focused = unsafe { GetForegroundWindow() } == h;
            if focused { had_focus.set(true); } else if had_focus.get() { let _ = c.hide(); on_close(); }
        }
    });
}

fn show_launcher(pl: &Playing) {
    if !pl.launcher_hwnd.is_null() {
        unsafe { ShowWindow(pl.launcher_hwnd, SW_RESTORE); SetForegroundWindow(pl.launcher_hwnd); }
    }
}

// ---------- settings flyout ----------

fn setup_flyout(f: &Flyout, settings: &Rc<RefCell<Settings>>, shared: &Arc<Mutex<Shared>>, playing: &Rc<RefCell<Option<Playing>>>) {
    f.on_resized({ let w = f.as_weak(); move || common::round_corners_soon(&w.unwrap()) });
    f.set_t_discord(t("Discord activity", "Discord etkinliği").into());
    f.set_t_discord2(t("Show Grand Theft Auto VI on your Discord profile", "Discord profilinde Grand Theft Auto VI'yı göster").into());
    f.set_t_tray(t("Hide VODKA while playing", "Oynarken VODKA'yı gizle").into());
    f.set_t_tray2(t("Keep the VODKA launcher in the tray until the game closes", "Oyun kapanana kadar VODKA başlatıcısını tepside tut").into());
    f.set_version(common::VERSION.into());
    let s = settings.borrow();
    f.set_discord(s.discord);
    f.set_tray(s.tray_launcher);

    let (w, st, sh, pl) = (f.as_weak(), settings.clone(), shared.clone(), playing.clone());
    f.on_changed(move || {
        let f = w.unwrap();
        let mut s = st.borrow_mut();
        s.discord = f.get_discord();
        s.tray_launcher = f.get_tray();
        let _ = s.save();
        sh.lock().unwrap().discord = s.discord;
        if !s.tray_launcher {
            if let Some(p) = pl.borrow().as_ref() { show_launcher(p); }
        }
    });
    let w = f.as_weak();
    f.on_dismiss(move || { let _ = w.unwrap().hide(); });

    close_on_blur(f, || FLYOUT_CLOSED.set(Some(Instant::now())));
}

fn show_flyout(f: &Flyout, running: bool) {
    f.set_running(running);
    f.set_status(if running { t("Running", "Çalışıyor") } else { t("Not running", "Çalışmıyor") }.into());
    f.window().set_position(slint::PhysicalPosition::new(-10000, -10000));  // off screen until measured
    let _ = f.show();
    // Slint makes the native window on the next event loop turn: place it then
    let w = f.as_weak();
    slint::Timer::single_shot(Duration::from_millis(30), move || { if let Some(f) = w.upgrade() { place_flyout(&f); } });
}

fn place_flyout(f: &Flyout) {
    let Some(h) = common::hwnd(f.window()) else { return };
    unsafe {
        tool_window(h);
        common::round_corners(h);
        // Bottom right of the work area, above the tray
        let mut area: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut RECT as _, 0);
        let size = f.window().size();
        let margin = (12.0 * f.window().scale_factor()) as i32;
        f.window().set_position(slint::PhysicalPosition::new(area.right - size.width as i32 - margin, area.bottom - size.height as i32 - margin));
        SetForegroundWindow(h);
    }
}

// ---------- title mod ----------

/// VODKA 0.7.0+ starts the game with a clean environment, so the title mod goes into VODKA's documented mods
/// folder beside vodka.exe (also listed on its Mods page). Refreshed each launch so VODKA updates can't lose it.
fn place_title_mod() {
    let here = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_default();
    let ours = here.join("mods").join(MOD_FILE);
    std::env::set_var("LARP_MODS_DIR", here.join("mods"));  // VODKA before 0.7.0: inherited by the launcher and the game
    let Some(dir) = common::vodka_mods_dir() else { return };
    let dest = dir.join(MOD_FILE);
    // Before the FaithfulVI name the mod was liovera_title.dll: drop it, keeping it off if it was disabled on the Mods page
    let _ = std::fs::remove_file(dir.join("liovera_title.dll"));
    if std::fs::rename(dir.join("liovera_title.dll.disabled"), dir.join(format!("{MOD_FILE}.disabled"))).is_ok() { return; }
    let Ok(src) = std::fs::read(&ours) else { return };
    // Disabled on VODKA's Mods page (renamed to .disabled): respect that
    if dir.join(format!("{MOD_FILE}.disabled")).exists() || std::fs::read(&dest).ok().as_deref() == Some(&src[..]) { return; }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&dest, &src);
}
