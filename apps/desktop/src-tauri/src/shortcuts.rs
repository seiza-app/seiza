//! Reading Windows shortcuts (`.lnk` files), for the Start Menu's apps (apps.rs). Windows reads
//! them for us through COM. The calls are `unsafe` because the compiler can't check the promises
//! Windows asks for, so each one is written down where it's kept.

use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
    STGM_READ,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{HSTRING, Interface};

/// What a shortcut starts.
pub struct Shortcut {
    pub target: PathBuf,
    pub arguments: String,
}

/// Reads each shortcut, named after its file ("Discord" for Discord.lnk). Shortcuts that can't be
/// read, or don't start a file, are left out. Sets up COM on the calling thread and takes it down
/// again, so call it from a thread of its own.
pub fn read(paths: &[PathBuf]) -> Vec<(String, Shortcut)> {
    // SAFETY: called once on this thread, and matched by CoUninitialize below.
    if unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_err() {
        return Vec::new();
    }
    let found = read_with_com(paths);
    // SAFETY: COM was set up on this thread above, and nothing made with it outlives this call:
    // `read_with_com` drops the shortcut object before returning.
    unsafe { CoUninitialize() };
    found
}

fn read_with_com(paths: &[PathBuf]) -> Vec<(String, Shortcut)> {
    // SAFETY: COM is set up on this thread (`read`), and ShellLink is Windows' own in-process
    // shortcut object.
    let Ok(link) = (unsafe { CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER) }) else {
        return Vec::new();
    };
    let Ok(file) = link.cast::<IPersistFile>() else {
        return Vec::new();
    };
    paths
        .iter()
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.trim().to_owned();
            Some((name, read_one(&link, &file, path)?))
        })
        .collect()
}

fn read_one(link: &IShellLinkW, file: &IPersistFile, path: &Path) -> Option<Shortcut> {
    // SAFETY: `file` is `link`'s own IPersistFile, the path is a valid string for the call, and
    // loading only reads the file.
    unsafe { file.Load(&HSTRING::from(path.as_os_str()), STGM_READ) }.ok()?;
    let mut target = [0u16; 1024];
    // SAFETY: `target` is a buffer of the length the call is given (by the slice), and the
    // find-data argument may be null.
    unsafe { link.GetPath(&mut target, std::ptr::null_mut(), 0) }.ok()?;
    let mut arguments = [0u16; 2048];
    // SAFETY: as above, `arguments` is a buffer of the length the call is given.
    unsafe { link.GetArguments(&mut arguments) }.ok()?;
    let target = text(&target);
    (!target.is_empty()).then(|| Shortcut {
        target: PathBuf::from(target),
        arguments: text(&arguments),
    })
}

/// A string Windows wrote into a buffer, up to its NUL.
fn text(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&unit| unit == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}
