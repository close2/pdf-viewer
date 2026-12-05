//! The question `--choose` puts after the dialog where the reader's level is `ask` (RFC 0017
//! section 4.3, ADR 4542): the system's `TaskDialog`, a second system window and still not ours.
//!
//! `TaskDialog` is exported by version 6 of the common controls alone, and a process has that
//! version only where an activation context names it — `quorra-print`'s embedded manifest
//! (`build.rs`) does. This crate is also linked into `viewer_ffi.dll`, whose host is a C program or
//! a window this crate does not link and whose manifest it cannot write, and a static import of
//! `TaskDialog` there stopped the host before its first line with `STATUS_ENTRYPOINT_NOT_FOUND`
//! (ADR 4641). So the function is looked up when the question is put: where the process's
//! `comctl32` exports it the question is a `TaskDialog`, and where it does not it is a
//! `MessageBoxW`, which every version of `user32` has.

use windows::Win32::Foundation::{FreeLibrary, HINSTANCE, HWND};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::UI::Controls::{
    TASKDIALOG_COMMON_BUTTON_FLAGS, TD_WARNING_ICON, TDCBF_NO_BUTTON, TDCBF_YES_BUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_ICONWARNING, MB_SETFOREGROUND, MB_TASKMODAL, MB_YESNO, MessageBoxW,
};
use windows::core::{HRESULT, HSTRING, PCWSTR, s, w};

use crate::Error;

/// `TaskDialog`'s signature as `CommCtrl.h` declares it: owner, instance, title, main
/// instruction, content, common buttons, icon, and where the pressed button is written.
type TaskDialogFn = unsafe extern "system" fn(
    HWND,
    HINSTANCE,
    PCWSTR,
    PCWSTR,
    PCWSTR,
    TASKDIALOG_COMMON_BUTTON_FLAGS,
    PCWSTR,
    *mut i32,
) -> HRESULT;

/// [`ask_reader`]'s safe face: `true` where the reader answered Yes.
pub(crate) fn ask(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
    // SAFETY: `ask_reader` passes the dialog strings it owns for the length of the call, no owner
    // window, calls `TaskDialog` only through the export of that name while its library is
    // loaded, and reads back only the button the call wrote.
    unsafe { ask_reader(title, question, detail) }
}

/// `TaskDialog` with Yes and No and the warning icon where this process's `comctl32` exports it,
/// and [`message_box`] where it does not.
unsafe fn ask_reader(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
    // `comctl32` is not a known DLL, so the search is held to the system directory and a
    // `comctl32.dll` beside the host is not loaded; an activation context's redirection to
    // version 6 is applied before any search, so the flag keeps it.
    let Ok(library) = LoadLibraryExW(w!("comctl32.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else {
        return message_box(title, question, detail);
    };
    let answer = match GetProcAddress(library, s!("TaskDialog")) {
        // The export named `TaskDialog` is the function `CommCtrl.h` declares, whose signature
        // `TaskDialogFn` restates, and it is called before the library is released.
        Some(found) => task_dialog(
            std::mem::transmute::<*const (), TaskDialogFn>(found as *const ()),
            title,
            question,
            detail,
        ),
        None => message_box(title, question, detail),
    };
    // The answer is the reader's whatever the release says, and a library left loaded loses
    // nothing, so its error is not the job's.
    let _ = FreeLibrary(library);
    answer
}

/// The question put through `comctl32`'s own `TaskDialog`.
unsafe fn task_dialog(
    task_dialog: TaskDialogFn,
    title: &str,
    question: &str,
    detail: &str,
) -> Result<bool, Error> {
    let (title, question, detail) = (
        HSTRING::from(title),
        HSTRING::from(question),
        HSTRING::from(detail),
    );
    let mut pressed = 0_i32;
    task_dialog(
        HWND::default(),
        HINSTANCE::default(),
        PCWSTR(title.as_ptr()),
        PCWSTR(question.as_ptr()),
        PCWSTR(detail.as_ptr()),
        TDCBF_YES_BUTTON | TDCBF_NO_BUTTON,
        TD_WARNING_ICON,
        &raw mut pressed,
    )
    .ok()
    .map_err(super::failed("TaskDialog"))?;
    Ok(pressed == IDYES.0)
}

/// `MessageBoxW` with Yes and No and the warning icon, the question above the detail.
unsafe fn message_box(title: &str, question: &str, detail: &str) -> Result<bool, Error> {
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
