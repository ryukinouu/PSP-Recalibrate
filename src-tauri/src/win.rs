//! The few Windows calls the app makes itself: what kind of drive a letter is, a volume's name,
//! the time, showing something in File Explorer, and the colours of the window's frame. unix.rs
//! has the same for Linux and macOS.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, SYSTEMTIME};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR};
use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeInformationW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn text(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

/// Drive kinds, as `GetDriveTypeW` names them.
pub const DRIVE_NO_ROOT_DIR: u32 = 1;
pub const DRIVE_REMOTE: u32 = 4;
pub const DRIVE_CDROM: u32 = 5;

/// What kind of drive `root` (such as `D:\`) is.
pub fn drive_type(root: &Path) -> u32 {
    // SAFETY: the path is a zero-terminated string that lives through the call.
    unsafe { GetDriveTypeW(wide(root).as_ptr()) }
}

/// A volume's name. `root` is the volume's root.
pub fn volume_label(root: &Path) -> Option<String> {
    let mut label = [0u16; 262];
    // SAFETY: the buffer is as long as stated; the pointers left null are optional outputs.
    let ok = unsafe {
        GetVolumeInformationW(wide(root).as_ptr(), label.as_mut_ptr(), label.len() as u32, null_mut(), null_mut(), null_mut(), null_mut(), 0)
    };
    (ok != 0).then(|| text(&label))
}

/// The time here: year, month, day, hour, minute, second.
pub fn local_time() -> (u16, u16, u16, u16, u16, u16) {
    // SAFETY: SYSTEMTIME is plain data, for which all zeroes is a valid value; the call fills it.
    let mut t: SYSTEMTIME = unsafe { std::mem::zeroed() };
    // SAFETY: `t` is a SYSTEMTIME that lives through the call.
    unsafe { GetLocalTime(&mut t) };
    (t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

/// What the file manager is called, as the window names it.
pub const FILE_MANAGER: &str = "File Explorer";

/// Shows something in File Explorer: a folder opened, a file selected in its folder.
pub fn reveal(path: &Path) -> Result<(), String> {
    let mut explorer = std::process::Command::new("explorer.exe");
    if path.is_dir() {
        explorer.arg(path);
    } else {
        explorer.arg("/select,").arg(path);
    }
    explorer.spawn().map(|_| ()).map_err(|e| format!("File Explorer could not be opened: {e}"))
}

/// Lets a file be written or deleted that is marked as not to be changed: takes off its
/// read-only mark.
pub fn unprotect(path: &Path) -> std::io::Result<()> {
    let mut permissions = std::fs::metadata(path)?.permissions();
    if permissions.readonly() {
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        std::fs::set_permissions(path, permissions)?;
    }
    Ok(())
}

/// Nothing to do before WebView2 starts (see unix.rs for Linux).
pub fn prepare_web_view() {}

/// `0xRRGGBB` as the `0x00BBGGRR` Windows wants.
fn colorref(rgb: u32) -> u32 {
    ((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}

/// Colours a window's title bar, its title text and its border (each `0xRRGGBB`). Windows 11
/// does this; older versions refuse the call and keep their own colours.
pub fn tint_frame(hwnd: isize, caption: u32, text: u32, border: u32) {
    for (attribute, rgb) in [(DWMWA_CAPTION_COLOR, caption), (DWMWA_TEXT_COLOR, text), (DWMWA_BORDER_COLOR, border)] {
        let value = colorref(rgb);
        // SAFETY: the attribute is a COLORREF, read from `value` (4 bytes) during the call. A
        // window that is gone, or a Windows that does not know the attribute, is an error code,
        // which is ignored.
        unsafe {
            DwmSetWindowAttribute(hwnd as HWND, attribute as u32, (&raw const value).cast(), 4);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn colours_become_colorrefs() {
        assert_eq!(super::colorref(0x07080c), 0x000c0807);
        assert_eq!(super::colorref(0xff0000), 0x000000ff);
    }

    #[test]
    fn the_system_drive_is_a_drive_with_a_name() {
        let root = std::path::Path::new("C:\\");
        assert!(super::volume_label(root).is_some());
        assert_ne!(super::drive_type(root), super::DRIVE_NO_ROOT_DIR);
    }
}
