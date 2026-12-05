//! The question `--choose` puts after the dialog where the reader's level is `ask` (RFC 0017
//! section 4.3, ADR 4542): the system's `TaskDialog`, a second system window and still not ours.
//!
//! `TaskDialog` is version 6 of the common controls, which a process has only where its manifest
//! names them; `build.rs` embeds that manifest through the MSVC linker. A build by another linker
//! has no manifest, so it asks with `MessageBoxW`, which every version of `user32` has: importing
//! `TaskDialog` there would stop the program from starting at all.

#[cfg(not(target_env = "msvc"))]
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_ICONWARNING, MB_SETFOREGROUND, MB_TASKMODAL, MB_YESNO, MessageBoxW,
};
#[cfg(target_env = "msvc")]
use windows::Win32::UI::{
    Controls::{TD_WARNING_ICON, TDCBF_NO_BUTTON, TDCBF_YES_BUTTON, TaskDialog},
    WindowsAndMessaging::IDYES,
};
use windows::core::HSTRING;

use crate::Error;

/// [`ask_reader`]'s safe face: `true` where the reader answered Yes.
pub(crate) fn ask(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
    // SAFETY: `ask_reader` passes the dialog strings it owns for the length of the call, no owner
    // window, and reads back only the button the call wrote.
    unsafe { ask_reader(title, question, detail) }
}

/// `TaskDialog` with Yes and No and the warning icon.
#[cfg(target_env = "msvc")]
unsafe fn ask_reader(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
    let mut pressed = 0_i32;
    TaskDialog(
        None,
        None,
        &HSTRING::from(title),
        &HSTRING::from(question),
        &HSTRING::from(detail),
        TDCBF_YES_BUTTON | TDCBF_NO_BUTTON,
        TD_WARNING_ICON,
        Some(&raw mut pressed),
    )
    .map_err(super::failed("TaskDialog"))?;
    Ok(pressed == IDYES.0)
}

/// `MessageBoxW` with Yes and No and the warning icon, the question above the detail.
#[cfg(not(target_env = "msvc"))]
unsafe fn ask_reader(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
    let pressed = MessageBoxW(
        None,
        &HSTRING::from(format!("{question}\n\n{detail}")),
        &HSTRING::from(title),
        MB_YESNO | MB_ICONWARNING | MB_TASKMODAL | MB_SETFOREGROUND,
    );
    if pressed.0 == 0 {
        return Err(super::last_error("MessageBoxW"));
    }
    Ok(pressed == IDYES)
}
