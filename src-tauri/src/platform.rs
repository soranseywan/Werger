use arboard::Clipboard;
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub struct CursorPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone)]
pub struct CapturedSelection {
    pub selected_text: String,
    pub original_clipboard: Option<String>,
    pub foreground_hwnd: isize,
    pub cursor: Option<CursorPoint>,
}

/// Captures active foreground window, cursor position, and currently selected text
/// by safely saving the clipboard, sending Ctrl+C, waiting for clipboard sequence bump,
/// and restoring the original clipboard if requested.
pub fn capture_selection(preserve_clipboard: bool) -> CapturedSelection {
    let foreground_hwnd = get_foreground_window();
    let cursor = get_cursor_pos();

    let mut clipboard = Clipboard::new().ok();
    let original_clipboard = clipboard.as_mut().and_then(|cb| cb.get_text().ok());

    #[cfg(windows)]
    let selected_text = capture_selection_windows(&mut clipboard, original_clipboard.as_deref(), preserve_clipboard);

    #[cfg(not(windows))]
    let selected_text = {
        let _ = preserve_clipboard;
        // Fallback on non-Windows dev environments: use current clipboard text only if explicitly needed.
        String::new()
    };

    CapturedSelection {
        selected_text,
        original_clipboard,
        foreground_hwnd,
        cursor,
    }
}

/// Writes `text` to the system clipboard.
pub fn set_clipboard_text(text: &str) -> Result<(), String> {
    let mut cb = Clipboard::new().map_err(|e| format!("Clipboard error: {e}"))?;
    cb.set_text(text.to_string())
        .map_err(|e| format!("Failed to write clipboard: {e}"))
}

/// Restores focus to the previous window and pastes `text` over the current selection.
/// Restores the user's previous clipboard after a short delay if `preserve_clipboard` is true.
pub fn paste_replacement(
    hwnd: isize,
    text: &str,
    original_clipboard: Option<String>,
    preserve_clipboard: bool,
) -> Result<(), String> {
    set_clipboard_text(text)?;

    #[cfg(windows)]
    {
        std::thread::sleep(Duration::from_millis(55));
        restore_foreground_window(hwnd);
        std::thread::sleep(Duration::from_millis(65));
        send_ctrl_key_windows(windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_V);

        if preserve_clipboard {
            if let Some(prev) = original_clipboard {
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(280));
                    let _ = set_clipboard_text(&prev);
                });
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = (hwnd, original_clipboard, preserve_clipboard);
    }

    Ok(())
}

#[cfg(windows)]
fn capture_selection_windows(
    clipboard: &mut Option<Clipboard>,
    original_clipboard: Option<&str>,
    preserve_clipboard: bool,
) -> String {
    use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_C;

    let seq_before = unsafe { GetClipboardSequenceNumber() };

    // Release modifier keys that might still be held from the global hotkey (e.g. Alt+Shift+Q)
    release_modifiers_windows();
    std::thread::sleep(Duration::from_millis(35));

    send_ctrl_key_windows(VK_C);

    // Poll clipboard sequence number in tight 15ms intervals (max ~210ms)
    let mut changed = false;
    for _ in 0..14 {
        std::thread::sleep(Duration::from_millis(15));
        let seq_now = unsafe { GetClipboardSequenceNumber() };
        if seq_now != seq_before {
            changed = true;
            break;
        }
    }

    let captured = if changed {
        clipboard
            .as_mut()
            .and_then(|cb| cb.get_text().ok())
            .unwrap_or_default()
    } else {
        String::new()
    };

    if preserve_clipboard && changed {
        if let Some(prev) = original_clipboard {
            if let Some(cb) = clipboard.as_mut() {
                let _ = cb.set_text(prev.to_string());
            }
        }
    }

    captured.trim().to_string()
}

#[cfg(windows)]
fn get_foreground_window() -> isize {
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize }
}

#[cfg(not(windows))]
fn get_foreground_window() -> isize {
    0
}

#[cfg(windows)]
fn restore_foreground_window(hwnd: isize) {
    if hwnd != 0 {
        unsafe {
            let ptr = hwnd as windows_sys::Win32::Foundation::HWND;
            windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(ptr);
        }
    }
}

#[cfg(windows)]
fn get_cursor_pos() -> Option<CursorPoint> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut pt = POINT { x: 0, y: 0 };
    let ok = unsafe { GetCursorPos(&mut pt) };
    if ok != 0 {
        Some(CursorPoint { x: pt.x, y: pt.y })
    } else {
        None
    }
}

#[cfg(not(windows))]
fn get_cursor_pos() -> Option<CursorPoint> {
    None
}

#[cfg(windows)]
fn key_input(vk: u16, key_up: bool) -> windows_sys::Win32::UI::Input::KeyboardAndMouse::INPUT {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    };

    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

#[cfg(windows)]
fn release_modifiers_windows() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };

    let inputs = [
        key_input(VK_MENU, true),
        key_input(VK_SHIFT, true),
        key_input(VK_CONTROL, true),
        key_input(VK_LWIN, true),
        key_input(VK_RWIN, true),
    ];
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

#[cfg(windows)]
fn send_ctrl_key_windows(vk: u16) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, VK_CONTROL};

    let inputs = [
        key_input(VK_CONTROL, false),
        key_input(vk, false),
        key_input(vk, true),
        key_input(VK_CONTROL, true),
    ];
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

/// Registers or removes Werger in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
#[cfg(windows)]
pub fn set_launch_at_startup(enabled: bool) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey: Vec<u16> = OsStr::new(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let value_name: Vec<u16> = OsStr::new("Werger")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut hkey: HKEY = std::ptr::null_mut();
    let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) };
    if status != ERROR_SUCCESS {
        return Err(format!("امکان دسترسی به رجیستری ویندوز نیست (code {status})"));
    }

    let result = if enabled {
        let exe = std::env::current_exe().map_err(|e| format!("Failed to locate exe: {e}"))?;
        let quoted = format!("\"{}\" --background", exe.display());
        let data: Vec<u16> = OsStr::new(&quoted)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let bytes = (data.len() * std::mem::size_of::<u16>()) as u32;
        let rc = unsafe {
            RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                bytes,
            )
        };
        if rc == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("خطا در ثبت اجرای خودکار (code {rc})"))
        }
    } else {
        let rc = unsafe { RegDeleteValueW(hkey, value_name.as_ptr()) };
        // ERROR_FILE_NOT_FOUND (2) is fine when already disabled.
        if rc == ERROR_SUCCESS || rc == 2 {
            Ok(())
        } else {
            Err(format!("خطا در غیرفعال کردن اجرای خودکار (code {rc})"))
        }
    };

    unsafe { RegCloseKey(hkey) };
    result
}

#[cfg(not(windows))]
pub fn set_launch_at_startup(_enabled: bool) -> Result<(), String> {
    Ok(())
}

/// Checks whether the `Werger` entry exists under `HKCU\...\Run`.
#[cfg(windows)]
pub fn is_launch_at_startup_enabled() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
    };

    let subkey: Vec<u16> = OsStr::new(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let value_name: Vec<u16> = OsStr::new("Werger")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut hkey: HKEY = std::ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) } != ERROR_SUCCESS {
        return false;
    }

    let mut size: u32 = 0;
    let exists = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        )
    } == ERROR_SUCCESS;

    unsafe { RegCloseKey(hkey) };
    exists
}

#[cfg(not(windows))]
pub fn is_launch_at_startup_enabled() -> bool {
    false
}
