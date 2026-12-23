//! Windows 7 Aero task dialogs, our own window in place of a MessageBox
use crate::Dialog;
use common::t;
use slint::ComponentHandle;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct Ask<'a> {
    pub instruction: &'a str,
    pub text: &'a str,
    pub yes: &'a str,
    /// Empty: a single button
    pub no: &'a str,
    /// Enter answers No (for destructive questions)
    pub default_no: bool,
}

/// Shows the dialog over everything, centred; `done` gets Some(true) for yes, Some(false) for no, None when closed.
/// Needs the event loop running (see `ask_now` before it starts).
pub fn ask(a: Ask, done: impl FnOnce(Option<bool>) + 'static) {
    let d = Dialog::new().unwrap();
    d.set_window_title(common::GAME_NAME.into());
    d.set_instruction(a.instruction.into());
    d.set_text(a.text.into());
    d.set_yes(a.yes.into());
    d.set_no(a.no.into());
    d.set_default_no(a.default_no);
    d.set_t_close(t("setup.close").into());
    d.on_resized({ let w = d.as_weak(); move || common::round_corners_soon(&w.unwrap()) });
    // The closure holds the dialog and its GlassLab glass until it's answered, then lets go of them
    let glass = common::own_glass!(&d);
    d.on_drag(glass.dragger());
    let state = Cell::new(Some((d.clone_strong(), done, glass)));
    d.on_answer(move |a| {
        let Some((d, done, _glass)) = state.take() else { return };
        let _ = d.hide();
        done(match a { 1 => Some(true), 0 => Some(false), _ => None });
    });
    // Alt+F4 or the taskbar's close: an answer too, else ask_now would wait for one forever
    d.window().on_close_requested({ let w = d.as_weak(); move || { w.unwrap().invoke_answer(-1); slint::CloseRequestResponse::HideWindow } });
    let _ = d.show();
    // Slint makes the native window on the next event loop turn: corners and position then
    let w = d.as_weak();
    slint::Timer::single_shot(Duration::from_millis(30), move || {
        let Some(d) = w.upgrade() else { return };
        let Some(h) = common::hwnd(d.window()) else { return };
        common::round_corners(h);
        unsafe {
            let mut area: RECT = std::mem::zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut RECT as _, 0);
            let s = d.window().size();
            d.window().set_position(slint::PhysicalPosition::new(
                (area.left + area.right - s.width as i32) / 2, (area.top + area.bottom - s.height as i32) / 2));
            SetForegroundWindow(h);
        }
    });
}

/// `ask`, before the launcher's event loop starts: runs one just for the dialog
pub fn ask_now(a: Ask) -> Option<bool> {
    let answer = Rc::new(Cell::new(None));
    let set = answer.clone();
    ask(a, move |x| { set.set(x); let _ = slint::quit_event_loop(); });
    let _ = slint::run_event_loop_until_quit();
    answer.get()
}
