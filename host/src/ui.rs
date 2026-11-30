//! Native Windows dialogs for the installer, so double-clicking the exe shows no console.

use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use windows_sys::core::HRESULT;
use windows_sys::Win32::Foundation::{HWND, LPARAM, S_FALSE, S_OK, WPARAM};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::Controls::{
    TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TDCBF_CLOSE_BUTTON, TDE_FOOTER, TDF_ALLOW_DIALOG_CANCELLATION,
    TDF_USE_COMMAND_LINKS, TDF_USE_HICON_MAIN, TDM_SET_ELEMENT_TEXT, TDN_BUTTON_CLICKED,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    LoadIconW, MessageBoxW, SendMessageW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK,
};

const TITLE: &str = "SoundCloud Discord Presence";
const COPY_PAGE: i32 = 101;
const COPY_FOLDER: i32 = 102;

/// What the copy buttons put on the clipboard.
static TO_COPY: OnceLock<(String, String)> = OnceLock::new();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn message(text: &str, error: bool) {
    let (title, text) = (wide(TITLE), wide(text));
    let icon = if error { MB_ICONERROR } else { MB_ICONINFORMATION };
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | icon) };
}

/// After installing: explains how to add the extension, with buttons that copy what to paste.
pub fn setup_guide(browser: &str, page: &str, folder: &str) {
    let steps = format!(
        "1. Open {page} in {browser}\n\
         2. Turn on Developer mode (top right)\n\
         3. Click Load unpacked and paste the extension folder\n\
         4. Play something on soundcloud.com\n\n\
         You only do this once. Your browser starts SoundCloud RPC by itself from now on."
    );
    // TaskDialogIndirect needs Common Controls 6 (see app.manifest). Loaded at runtime so the
    // exe still starts if it is missing; then a plain message box shows the same steps.
    type TaskDialogIndirect =
        unsafe extern "system" fn(*const TASKDIALOGCONFIG, *mut i32, *mut i32, *mut i32) -> HRESULT;
    let comctl = unsafe { LoadLibraryW(wide("comctl32.dll").as_ptr()) };
    let Some(proc) = (unsafe { GetProcAddress(comctl, c"TaskDialogIndirect".as_ptr().cast()) }) else {
        return message(&format!("SoundCloud RPC is installed. Now add the browser extension:\n\n{steps}\n\nExtension folder:\n{folder}"), false);
    };
    let task_dialog: TaskDialogIndirect = unsafe { std::mem::transmute(proc) };

    let _ = TO_COPY.set((page.to_string(), folder.to_string()));
    let title = wide(TITLE);
    let main = wide("Installed! One more step: add the browser extension");
    let content = wide(&steps);
    let footer = wide("Updating? Just click the reload icon on the extension instead.");
    let copy_page = wide(&format!("Copy {page}\nThen paste it into {browser}'s address bar"));
    let copy_folder = wide("Copy extension folder\nThen paste it into the Load unpacked window's address bar");
    let buttons = [
        TASKDIALOG_BUTTON { nButtonID: COPY_PAGE, pszButtonText: copy_page.as_ptr() },
        TASKDIALOG_BUTTON { nButtonID: COPY_FOLDER, pszButtonText: copy_folder.as_ptr() },
    ];

    let mut cfg: TASKDIALOGCONFIG = unsafe { std::mem::zeroed() };
    cfg.cbSize = size_of::<TASKDIALOGCONFIG>() as u32;
    cfg.hInstance = unsafe { GetModuleHandleW(null()) };
    cfg.dwFlags = TDF_USE_COMMAND_LINKS | TDF_USE_HICON_MAIN | TDF_ALLOW_DIALOG_CANCELLATION;
    cfg.dwCommonButtons = TDCBF_CLOSE_BUTTON;
    cfg.pszWindowTitle = title.as_ptr();
    cfg.Anonymous1.hMainIcon = unsafe { LoadIconW(cfg.hInstance, 1 as _) }; // icon from app.rc
    cfg.pszMainInstruction = main.as_ptr();
    cfg.pszContent = content.as_ptr();
    cfg.pszFooter = footer.as_ptr();
    cfg.cButtons = buttons.len() as u32;
    cfg.pButtons = buttons.as_ptr();
    cfg.pfCallback = Some(on_event);
    unsafe { task_dialog(&cfg, null_mut(), null_mut(), null_mut()) };
}

unsafe extern "system" fn on_event(hwnd: HWND, msg: u32, wparam: WPARAM, _: LPARAM, _: isize) -> HRESULT {
    if msg as i32 != TDN_BUTTON_CLICKED {
        return S_OK;
    }
    let Some((page, folder)) = TO_COPY.get() else { return S_OK };
    let text = match wparam as i32 {
        COPY_PAGE => page,
        COPY_FOLDER => folder,
        _ => return S_OK, // Close button: let the dialog close
    };
    let note = if crate::copy_to_clipboard(text) {
        format!("Copied {text}. Paste it with Ctrl+V.")
    } else {
        format!("Couldn't copy. Type it instead: {text}")
    };
    let note = wide(&note);
    unsafe { SendMessageW(hwnd, TDM_SET_ELEMENT_TEXT as u32, TDE_FOOTER as usize, note.as_ptr() as isize) };
    S_FALSE // keep the dialog open
}
