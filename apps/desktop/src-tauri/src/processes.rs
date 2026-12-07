//! Finding, closing and hiding other programs, by the file they were started from. Seiza
//! only looks for browsers that have linked to it and the apps in a session's app rules, and
//! only closes or hides them during a session.

use std::path::{Path, PathBuf};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// A running program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    pub pid: u32,
    /// The executable it was started from.
    pub path: PathBuf,
    /// What people call it, e.g. "Google Chrome".
    pub name: String,
}

/// What's needed of each process: only the file it was started from (and its parent, which
/// always comes along). Reading less keeps each check quick.
fn refresh_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet)
}

/// The process with this id, if it's still running.
pub fn find(pid: u32) -> Option<Running> {
    let pid = Pid::from_u32(pid);
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, refresh_kind());
    let path = known_path(system.process(pid)?.exe()?);
    Some(Running {
        pid: pid.as_u32(),
        name: display_name(&path),
        path,
    })
}

/// The running programs started from any of these files. A browser runs as many processes,
/// so only the main one counts: the one whose parent isn't the same program.
pub fn running(paths: &[PathBuf]) -> Vec<Running> {
    let Ok(mut system) = System::new() else {
        return Vec::new();
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh_kind());
    let exe = |pid: Pid| system.process(pid).and_then(|p| p.exe()).map(known_path);
    system
        .processes()
        .iter()
        .filter_map(|(&pid, process)| {
            let path = known_path(process.exe()?);
            let wanted = paths.iter().any(|wanted| same_path(wanted, &path));
            let main = !process
                .parent()
                .and_then(exe)
                .is_some_and(|parent| same_path(&parent, &path));
            (wanted && main).then(|| Running {
                pid: pid.as_u32(),
                name: display_name(&path),
                path,
            })
        })
        .collect()
}

/// Whether two paths name the same program. Windows ignores case in paths, and a running
/// program's path keeps the case it was started with (`C:\WINDOWS\system32\…`), which can differ
/// from the file's own, as an app rule has it.
pub fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
    } else {
        a == b
    }
}

/// The path a program is known by: the file it runs from, except for apps that update
/// themselves with Squirrel on Windows (Discord, Slack and others). Those run from a folder
/// named for their version (`Discord\app-1.0.9175\Discord.exe`) that's replaced with every
/// update, so they're known by the launcher of the same name beside it (`Discord\Discord.exe`),
/// next to the updater.
pub fn known_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    if let (Some(version_dir), Some(file)) = (path.parent(), path.file_name()) {
        let versioned = version_dir
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("app-"));
        if let Some(root) = version_dir.parent().filter(|_| versioned)
            && root.join("Update.exe").is_file()
        {
            return root.join(file);
        }
    }
    path.to_path_buf()
}

/// A path as text, without the `\\?\` Windows puts in front of the paths it resolves, which the
/// paths of running programs don't have.
#[cfg(windows)]
pub fn without_verbatim_prefix(path: &Path) -> String {
    let text = path.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => rest.to_owned(),
        _ => text.into_owned(),
    }
}

/// The program that started this one, past any command prompts it was started through. Only
/// Windows needs this: elsewhere a program's parent is what started it.
#[cfg(windows)]
pub fn launcher(pid: u32) -> Option<u32> {
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let mut child = system.process(Pid::from_u32(pid))?;
    // A prompt that starts a prompt is as far as browsers go; a few more is plenty.
    for _ in 0..4 {
        let parent = system.process(child.parent()?)?;
        // Windows reuses the id of a program that's ended, so a "parent" that started after
        // its child is some other program that got the id.
        if parent.start_time() > child.start_time() {
            return None;
        }
        if !parent.name().eq_ignore_ascii_case("cmd.exe") {
            return Some(parent.pid().as_u32());
        }
        child = parent;
    }
    None
}

/// Asks a program to quit, so it can save its work (and a browser its tabs) first. On macOS
/// that's the same as choosing Quit from its menu. On Windows, Linux, and for macOS programs
/// that aren't apps, it's what the system does at shutdown. Returns whether it was asked.
pub fn quit(pid: u32) -> bool {
    #[cfg(target_os = "macos")]
    if let Some(asked) = with_app(pid, |app| app.terminate()) {
        return asked;
    }
    #[cfg(windows)]
    return win::close(pid);
    #[cfg(not(windows))]
    {
        let pid = Pid::from_u32(pid);
        let Ok(mut system) = System::new() else {
            return false;
        };
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, refresh_kind());
        system
            .process(pid)
            .and_then(|process| process.kill_with(sysinfo::Signal::Term))
            .unwrap_or(false)
    }
}

/// Hides an app's windows, as if you'd pressed ⌘H in it, or on Windows minimizes them. Returns
/// whether they're hidden or were asked to hide. Linux has no way to do this for any app.
pub fn hide(pid: u32) -> bool {
    #[cfg(target_os = "macos")]
    return with_app(pid, |app| app.isHidden() || app.hide()).unwrap_or(false);
    #[cfg(windows)]
    return win::minimize(pid);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = pid;
        false
    }
}

/// The app in front, unless it's Seiza itself. Linux doesn't say which app that is, but there
/// the window manager hands focus back by itself.
pub fn frontmost_other_app() -> Option<u32> {
    #[cfg(target_os = "macos")]
    {
        let front = objc2_app_kit::NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let pid = u32::try_from(front.processIdentifier()).ok()?;
        (pid != std::process::id()).then_some(pid)
    }
    #[cfg(windows)]
    return win::frontmost().filter(|&pid| pid != std::process::id());
    #[cfg(not(any(target_os = "macos", windows)))]
    None
}

/// Brings an app to the front. Returns whether it was asked to.
pub fn activate(pid: u32) -> bool {
    #[cfg(target_os = "macos")]
    return with_app(pid, |app| {
        app.activateWithOptions(objc2_app_kit::NSApplicationActivationOptions::empty())
    })
    .unwrap_or(false);
    #[cfg(windows)]
    return win::activate(pid);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = pid;
        false
    }
}

/// Runs `f` with the app that has this process id, or returns None if it isn't an app.
#[cfg(target_os = "macos")]
fn with_app<T>(pid: u32, f: impl FnOnce(&objc2_app_kit::NSRunningApplication) -> T) -> Option<T> {
    let pid = i32::try_from(pid).ok()?;
    objc2_app_kit::NSRunningApplication::runningApplicationWithProcessIdentifier(pid).map(|app| f(&app))
}

/// "Google Chrome" for /Applications/Google Chrome.app/Contents/MacOS/Google Chrome, and
/// "Firefox" for /usr/lib/firefox/firefox. On Windows, the name the executable gives itself
/// ("Google Chrome" for chrome.exe), if it gives one.
fn display_name(path: &Path) -> String {
    #[cfg(windows)]
    if let Some(name) = win::description(path) {
        return name;
    }
    let app = path
        .ancestors()
        .filter_map(|dir| dir.file_name()?.to_str()?.strip_suffix(".app"))
        .next();
    let name = app.or_else(|| path.file_stem()?.to_str()).unwrap_or("A browser");
    let mut chars = name.chars();
    chars
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// Other programs' windows and executables, through the Windows API. The calls are `unsafe`
/// because the compiler can't check the promises Windows asks for, so each one is written down
/// where it's kept.
#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowThreadProcessId,
        IsIconic, IsWindowVisible, PostMessageW, SW_MINIMIZE, SW_RESTORE, SetForegroundWindow, ShowWindowAsync,
        WM_CLOSE, WS_EX_TOOLWINDOW,
    };
    use windows_sys::core::BOOL;

    /// Asks the program to quit the way Windows does at shutdown, through the Restart Manager
    /// (the same way installers close running programs). Clicking an app's × often only sends it
    /// to the notification area (Discord, Slack, Steam), but this quits it, letting it save
    /// first and say no if it must. If that can't be set up, each of its windows is asked to
    /// close instead. Returns whether it was asked.
    pub fn close(pid: u32) -> bool {
        if restart_manager::shut_down(pid) {
            return true;
        }
        close_windows(pid)
    }

    /// Asks each of the program's windows to close, as clicking its × does. Returns whether it
    /// had any to ask.
    fn close_windows(pid: u32) -> bool {
        let mut asked = false;
        for window in windows_of(pid) {
            // SAFETY: posting only queues the message for the window's own thread; a window
            // that's closed meanwhile just fails.
            asked |= unsafe { PostMessageW(window, WM_CLOSE, 0, 0) } != 0;
        }
        asked
    }

    /// Closing a program through the Restart Manager.
    mod restart_manager {
        use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
        use windows_sys::Win32::System::RestartManager::{
            CCH_RM_SESSION_KEY, RM_UNIQUE_PROCESS, RmEndSession, RmRegisterResources, RmShutdown, RmStartSession,
        };
        use windows_sys::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

        const OK: u32 = 0;

        /// Starts shutting the program down. Returns whether it could be: the program was found
        /// and handed to the Restart Manager. Shutting down takes as long as the program does to
        /// save and quit, so that part runs on a thread of its own, and isn't waited for.
        pub fn shut_down(pid: u32) -> bool {
            // The program is named by its id and when it started, so a program that ends
            // meanwhile and has its id reused isn't the one closed.
            let Some(started) = start_time(pid) else {
                return false;
            };
            let program = RM_UNIQUE_PROCESS {
                dwProcessId: pid,
                ProcessStartTime: started,
            };
            let mut session = 0u32;
            let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
            // SAFETY: `session` and `key` are valid to write into, and `key` has the room the
            // call asks for.
            if unsafe { RmStartSession(&mut session, 0, key.as_mut_ptr()) } != OK {
                return false;
            }
            // SAFETY: one program is passed and it lives through the call; no files or
            // services are.
            let registered =
                unsafe { RmRegisterResources(session, 0, std::ptr::null(), 1, &program, 0, std::ptr::null()) };
            if registered != OK {
                // SAFETY: the session was started above, and is ended once.
                unsafe { RmEndSession(session) };
                return false;
            }
            std::thread::spawn(move || {
                // SAFETY: the session was started above and is only used on this thread from
                // here on. No flags: programs are asked, never forced, and there's no progress
                // to report.
                unsafe {
                    RmShutdown(session, 0, None);
                    RmEndSession(session);
                }
            });
            true
        }

        fn start_time(pid: u32) -> Option<FILETIME> {
            // SAFETY: asks only for the little information this needs, about a program of
            // this user's; a program that's gone gives null.
            let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
            if process.is_null() {
                return None;
            }
            let empty = FILETIME {
                dwLowDateTime: 0,
                dwHighDateTime: 0,
            };
            let (mut created, mut exited, mut kernel, mut user) = (empty, empty, empty, empty);
            // SAFETY: the handle was opened above, and each FILETIME is valid to write into.
            let read = unsafe { GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) };
            // SAFETY: the handle was opened above, and is closed once.
            unsafe { CloseHandle(process) };
            (read != 0).then_some(created)
        }
    }

    /// Minimizes the program's windows. Returns whether it has any.
    pub fn minimize(pid: u32) -> bool {
        let windows = windows_of(pid);
        for &window in &windows {
            // SAFETY: both only take the window, and a window that's gone just fails. The
            // asynchronous call doesn't wait for the program, so one that hangs can't hang Seiza.
            unsafe {
                if IsIconic(window) == 0 {
                    ShowWindowAsync(window, SW_MINIMIZE);
                }
            }
        }
        !windows.is_empty()
    }

    /// The program whose window is in front.
    pub fn frontmost() -> Option<u32> {
        // SAFETY: takes nothing; gives null when no window is in front.
        let window = unsafe { GetForegroundWindow() };
        if window.is_null() { None } else { owner(window) }
    }

    /// Brings the program's frontmost window to the front, restoring it if it's minimized.
    /// Windows only lets the program in front do this, which Seiza is when it hands focus back.
    pub fn activate(pid: u32) -> bool {
        // Front to back, so the first is the one it was last using.
        let Some(&window) = windows_of(pid).first() else {
            return false;
        };
        // SAFETY: each only takes the window, and a window that's gone just fails.
        unsafe {
            if IsIconic(window) != 0 {
                ShowWindowAsync(window, SW_RESTORE);
            }
            SetForegroundWindow(window) != 0
        }
    }

    #[cfg(test)]
    pub fn is_minimized(window: HWND) -> bool {
        // SAFETY: only reads the window's state.
        unsafe { IsIconic(window) != 0 }
    }

    /// The program's own windows, front to back: the visible top-level ones, leaving out tool
    /// windows (floating palettes and the like) and windows that belong to another window.
    pub(super) fn windows_of(pid: u32) -> Vec<HWND> {
        struct Search {
            pid: u32,
            found: Vec<HWND>,
        }
        unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
            // SAFETY: `search` is the pointer to the Search given to EnumWindows below, which
            // lives until EnumWindows returns, and nothing else uses it meanwhile.
            let search = unsafe { &mut *(search as *mut Search) };
            if owner(window) == Some(search.pid) && is_main_window(window) {
                search.found.push(window);
            }
            1 // Keep going.
        }
        let mut search = Search { pid, found: Vec::new() };
        // SAFETY: `visit` is called only until EnumWindows returns, and only uses the Search,
        // as above.
        unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
        search.found
    }

    /// The program a window belongs to.
    fn owner(window: HWND) -> Option<u32> {
        let mut pid = 0;
        // SAFETY: `pid` is a valid u32 for the call to write into; a window that's gone gives 0.
        let thread = unsafe { GetWindowThreadProcessId(window, &mut pid) };
        (thread != 0).then_some(pid)
    }

    fn is_main_window(window: HWND) -> bool {
        // SAFETY: each only reads the window's state; a window that's gone reads as hidden.
        unsafe {
            IsWindowVisible(window) != 0
                && GetWindow(window, GW_OWNER).is_null()
                && (GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) == 0
        }
    }

    /// The name an executable gives itself (its FileDescription), like "Google Chrome" for
    /// chrome.exe.
    pub fn description(path: &Path) -> Option<String> {
        let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: `path` ends in a NUL, and the second argument may be null.
        let size = unsafe { GetFileVersionInfoSizeW(path.as_ptr(), std::ptr::null_mut()) };
        if size == 0 {
            return None;
        }
        let mut info = vec![0u8; size as usize];
        // SAFETY: `info` has the `size` bytes the call is told it has.
        if unsafe { GetFileVersionInfoW(path.as_ptr(), 0, size, info.as_mut_ptr().cast()) } == 0 {
            return None;
        }
        // The languages its text comes in, as pairs of a language and a code page. The first
        // is its own; US English in Unicode is the usual fallback.
        let mut languages = Vec::new();
        if let Some(pairs) = query(&info, "\\VarFileInfo\\Translation") {
            for &[a, b, c, d] in pairs.as_chunks::<4>().0 {
                let language = u16::from_le_bytes([a, b]);
                let code_page = u16::from_le_bytes([c, d]);
                languages.push(format!("{language:04x}{code_page:04x}"));
            }
        }
        languages.push("040904b0".into());
        languages.iter().find_map(|language| {
            let text = query(&info, &format!("\\StringFileInfo\\{language}\\FileDescription"))?;
            let text: Vec<u16> = text
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&unit| u16::from_le_bytes(unit))
                .take_while(|&unit| unit != 0)
                .collect();
            let name = String::from_utf16(&text).ok()?.trim().to_string();
            (!name.is_empty()).then_some(name)
        })
    }

    /// A value from a version-info block, as the bytes of `info` it's in. A string's length
    /// comes in UTF-16 units and anything else's in bytes, so this takes the larger, and the
    /// caller stops at the string's NUL.
    fn query<'a>(info: &'a [u8], name: &str) -> Option<&'a [u8]> {
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let mut value: *mut c_void = std::ptr::null_mut();
        let mut length = 0u32;
        // SAFETY: `info` is a block GetFileVersionInfoW filled in, `name` ends in a NUL, and
        // `value` and `length` are valid for the call to write into.
        let found = unsafe { VerQueryValueW(info.as_ptr().cast(), name.as_ptr(), &mut value, &mut length) };
        if found == 0 || value.is_null() {
            return None;
        }
        // The value points inside `info`; anything else is taken as not found.
        let start = (value as usize).checked_sub(info.as_ptr() as usize)?;
        let end = start.checked_add(length as usize * 2)?.min(info.len());
        info.get(start..end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_programs_as_people_know_them() {
        let name = |path: &str| display_name(Path::new(path));
        assert_eq!(
            name("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
            "Google Chrome"
        );
        assert_eq!(name("/Applications/Firefox.app/Contents/MacOS/firefox"), "Firefox");
        assert_eq!(name("/usr/lib/firefox/firefox"), "Firefox");
        assert_eq!(name("/opt/brave.com/brave/brave"), "Brave");
    }

    #[cfg(unix)]
    #[test]
    fn finds_and_quits_a_program() {
        let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        // For a moment after spawning, the child is still a copy of this test program, not yet
        // `sleep`. Wait until it is, or its path would be this program's.
        let path = (0..100)
            .find_map(|_| {
                let path = find(child.id())?.path;
                if path.file_name()? == "sleep" {
                    return Some(path);
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
                None
            })
            .expect("sleep is running");
        assert!(running(std::slice::from_ref(&path)).iter().any(|p| p.pid == child.id()));

        assert!(quit(child.id()));
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(child.wait().unwrap().signal(), Some(15));
    }

    /// Opens Calculator in the background, then hides and quits it the way app rules do. It
    /// touches a real app, so it only runs when asked: `cargo test -- --ignored`.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore]
    fn hides_and_quits_a_real_app() {
        let path = PathBuf::from("/System/Applications/Calculator.app/Contents/MacOS/Calculator");
        let opened = std::process::Command::new("open")
            .args(["-g", "-a", "Calculator"])
            .status();
        assert!(opened.unwrap().success());
        let calculator = (0..50)
            .find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                running(std::slice::from_ref(&path)).pop()
            })
            .expect("Calculator opened");

        // An app that's still launching can't be hidden yet; the session's next check would try again.
        let hidden = (0..50).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            hide(calculator.pid)
        });
        assert!(hidden, "Calculator wasn't hidden");
        assert!(quit(calculator.pid));
        let gone = (0..50).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            find(calculator.pid).is_none()
        });
        assert!(gone, "Calculator didn't quit");
    }

    /// An app that updates itself with Squirrel is known by the launcher beside its version
    /// folders, so a rule for it still matches after an update.
    #[cfg(windows)]
    #[test]
    fn knows_self_updating_apps_by_a_path_that_lasts() {
        let root = std::env::temp_dir().join(format!("seiza-squirrel-{}", uuid::Uuid::new_v4()));
        let versioned = root.join("app-1.0.9175").join("Discord.exe");
        std::fs::create_dir_all(versioned.parent().unwrap()).unwrap();
        // No updater beside it yet: just a folder that happens to be named app-something.
        assert_eq!(known_path(&versioned), versioned);
        std::fs::write(root.join("Update.exe"), b"").unwrap();
        assert_eq!(known_path(&versioned), root.join("Discord.exe"));
        // Anything else is known by its own path.
        let chrome = Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe");
        assert_eq!(known_path(chrome), chrome);
        std::fs::remove_dir_all(root).unwrap();

        assert_eq!(
            without_verbatim_prefix(Path::new(r"\\?\C:\Program Files\Steam\steam.exe")),
            r"C:\Program Files\Steam\steam.exe"
        );
        assert_eq!(
            without_verbatim_prefix(Path::new(r"\\?\UNC\server\share\app.exe")),
            r"\\?\UNC\server\share\app.exe"
        );
    }

    /// Starts `ping` through a command prompt, the way Chrome starts the bridge, and finds this
    /// test behind it.
    #[cfg(windows)]
    #[test]
    fn finds_the_program_behind_a_command_prompt() {
        let mut prompt = std::process::Command::new("cmd.exe")
            .args(["/d", "/c", "ping", "-n", "10", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let ping = (0..200)
            .find_map(|_| {
                let mut system = System::new().unwrap();
                system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
                let found = system
                    .processes()
                    .values()
                    .find(|p| {
                        p.parent() == Some(Pid::from_u32(prompt.id())) && p.name().eq_ignore_ascii_case("ping.exe")
                    })
                    .map(|p| p.pid().as_u32());
                if found.is_none() {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                found
            })
            .expect("ping is running");

        assert_eq!(launcher(ping), Some(std::process::id()));
        // Not through a prompt: the parent itself.
        assert_eq!(launcher(prompt.id()), Some(std::process::id()));

        let mut system = System::new().unwrap();
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[Pid::from_u32(ping)]), true, refresh_kind());
        if let Some(process) = system.process(Pid::from_u32(ping)) {
            process.kill();
        }
        let _ = prompt.kill();
        let _ = prompt.wait();
    }

    /// Opens a window from PowerShell, then minimizes, brings back and closes it the way app
    /// rules and the satellite box do. It opens a real window, so it only runs when asked:
    /// `cargo test -- --ignored`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn minimizes_and_closes_a_real_window() {
        let form = "Add-Type -AssemblyName System.Windows.Forms; \
                    $form = New-Object System.Windows.Forms.Form; $form.Text = 'Seiza test'; \
                    [void]$form.ShowDialog()";
        // With no console, so shutting it down can't reach the test runner's console.
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut shell = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", form])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .unwrap();
        let pid = shell.id();
        let opened = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            !win::windows_of(pid).is_empty()
        });
        assert!(opened, "the window didn't open");
        // Its own name, "Windows PowerShell" with the version after it on some systems.
        let name = find(pid).expect("PowerShell is running").name;
        assert!(name.starts_with("Windows PowerShell"), "named {name}");

        assert!(hide(pid));
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(win::windows_of(pid).iter().all(|&w| win::is_minimized(w)));
        // Seiza isn't in front while the test runs, so Windows may refuse to bring it forward;
        // either way it's no longer minimized.
        activate(pid);
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(win::windows_of(pid).iter().all(|&w| !win::is_minimized(w)));

        assert!(quit(pid));
        let gone = (0..50).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            shell.try_wait().unwrap().is_some()
        });
        assert!(gone, "PowerShell didn't close");
    }

    #[test]
    fn compares_paths_as_the_system_does() {
        let on_disk = Path::new(r"C:\Windows\System32\mstsc.exe");
        let started = Path::new(r"C:\WINDOWS\system32\mstsc.exe");
        assert!(same_path(on_disk, on_disk));
        assert_eq!(same_path(on_disk, started), cfg!(windows));
        assert!(!same_path(on_disk, Path::new(r"C:\Windows\System32\notepad.exe")));
    }

    #[test]
    fn finds_this_process() {
        let me = find(std::process::id()).expect("this test is running");
        assert_eq!(me.path, std::env::current_exe().unwrap());
        // A test runs as one process, so it's its own main process.
        let found = running(std::slice::from_ref(&me.path));
        assert!(found.iter().any(|p| p.pid == me.pid));
    }
}
