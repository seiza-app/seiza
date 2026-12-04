use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuEvent, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Wry};

use crate::engine::Snapshot;
use crate::satellites::SatelliteState;

const TRAY_ID: &str = "main";
const START_PREFIX: &str = "start:";

/// Adds the menu-bar icon. Its menu is rebuilt whenever the session or profiles change.
pub fn create(app: &AppHandle, snapshot: &Snapshot) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon()?)
        // On macOS a template icon is drawn in the menu bar's own colors, light or dark.
        .icon_as_template(true)
        .tooltip("Seiza")
        .menu(&menu(app, snapshot)?)
        .on_menu_event(on_menu_event)
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle, snapshot: &Snapshot) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu(app, snapshot)?))?;
        // The taskbar may have switched between light and dark since.
        #[cfg(windows)]
        if taskbar_is_light() != LIGHT_TASKBAR.load(std::sync::atomic::Ordering::Relaxed) {
            tray.set_icon(Some(icon()?))?;
        }
    }
    Ok(())
}

/// The icon, black on clear. macOS draws it in the menu bar's colors itself (a template icon).
/// Windows doesn't, so there it's drawn white on a dark taskbar and black on a light one.
fn icon() -> tauri::Result<Image<'static>> {
    let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    #[cfg(windows)]
    {
        let light = taskbar_is_light();
        LIGHT_TASKBAR.store(light, std::sync::atomic::Ordering::Relaxed);
        if !light {
            return Ok(in_white(&icon));
        }
    }
    Ok(icon)
}

/// Whether the icon was last drawn for a light taskbar.
#[cfg(windows)]
static LIGHT_TASKBAR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether Windows' taskbar is light. It's dark unless Personalization's mode for Windows is
/// set to light.
#[cfg(windows)]
fn taskbar_is_light() -> bool {
    windows_registry::CURRENT_USER
        .open("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .and_then(|key| key.get_u32("SystemUsesLightTheme"))
        .is_ok_and(|light| light != 0)
}

/// The icon in white, keeping its shape (each pixel's transparency).
#[cfg(any(windows, test))]
fn in_white(icon: &Image<'_>) -> Image<'static> {
    let mut rgba = icon.rgba().to_vec();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel[..3].fill(255);
    }
    Image::new_owned(rgba, icon.width(), icon.height())
}

fn menu(app: &AppHandle, snapshot: &Snapshot) -> tauri::Result<Menu<Wry>> {
    let mut builder = MenuBuilder::new(app);
    // Satellites that came back wait quietly here and in the window. Nothing pops up when a
    // session ends, so it never pulls you out of the flow.
    let back = snapshot
        .satellites
        .iter()
        .filter(|s| s.state == SatelliteState::Back)
        .count();
    if back > 0 && snapshot.session.is_none() {
        let label = match back {
            1 => "1 satellite came back…".to_string(),
            n => format!("{n} satellites came back…"),
        };
        builder = builder.text("back", label).separator();
    }
    builder = match &snapshot.session {
        Some(session) => builder
            .item(&disabled(app, &format!("In a session · {}", session.profile_name))?)
            .text("end", "End session"),
        None => {
            builder = builder.item(&disabled(app, "Start a session")?);
            for profile in &snapshot.profiles {
                builder = builder.text(format!("{START_PREFIX}{}", profile.id), &profile.name);
            }
            builder
        }
    };
    // The hotkey is only shown here; it works from anywhere (capture.rs). Both read the same text.
    let mut launch = MenuItemBuilder::with_id("satellite", "Launch a satellite…");
    if !snapshot.settings.satellite_hotkey.is_empty() {
        launch = launch.accelerator(&snapshot.settings.satellite_hotkey);
    }
    let launch = launch.build(app)?;
    builder
        .separator()
        .item(&launch)
        .text("open", "Open Seiza…")
        // Quitting ends a running session, so it says so.
        .text(
            "quit",
            if snapshot.session.is_some() {
                "End session and quit"
            } else {
                "Quit Seiza"
            },
        )
        .build()
}

fn disabled(app: &AppHandle, text: &str) -> tauri::Result<tauri::menu::MenuItem<Wry>> {
    tauri::menu::MenuItem::new(app, text, false, None::<&str>)
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    let result = match id {
        "end" => {
            // Its own statement, so the engine is unlocked again before ending the session.
            let early = crate::engine(app).session().and_then(|s| s.lock(crate::now_ms()));
            match early {
                // Ending early may need a pause, typing or a pass, which happen in the window.
                Some(_) => crate::open_window(app),
                None => crate::end_session(app, crate::session::EndReason::Stopped),
            }
        }
        "open" | "back" => crate::open_window(app),
        "satellite" => crate::capture::open(app),
        "quit" => {
            crate::quit(app);
            Ok(())
        }
        _ => match id.strip_prefix(START_PREFIX) {
            Some(profile_id) => crate::start_session(app, profile_id, None),
            None => Ok(()),
        },
    };
    if let Err(error) = result {
        eprintln!("Seiza: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitens_the_icon_keeping_its_shape() {
        let icon = Image::from_bytes(include_bytes!("../icons/tray.png")).unwrap();
        let white = in_white(&icon);
        assert_eq!((white.width(), white.height()), (icon.width(), icon.height()));
        let pixels = |image: &Image<'_>| image.rgba().as_chunks::<4>().0.to_vec();
        for (before, after) in pixels(&icon).iter().zip(pixels(&white)) {
            assert_eq!(after, [255, 255, 255, before[3]]);
        }
        // The icon isn't empty: something in it is drawn.
        assert!(pixels(&icon).iter().any(|pixel| pixel[3] > 0));
    }
}
