use tauri::{Manager, PhysicalPosition, PhysicalSize, Size, WebviewUrl};

const DROP_SIZE: (u32, u32) = (1360, 1120);
const DEBUG_SIZE: (u32, u32) = (680, DROP_SIZE.1);
const GAP: i32 = 16;

pub fn maybe_open_debug_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    if !debug_enabled() {
        return Ok(());
    }
    if app.get_webview_window("debug").is_some() {
        return Ok(());
    }

    let window = tauri::WebviewWindowBuilder::new(
        app,
        "debug",
        WebviewUrl::App("index.html?mode=debug".into()),
    )
    .title("TexturePortal Debug")
    .inner_size(f64::from(DEBUG_SIZE.0), f64::from(DEBUG_SIZE.1))
    .resizable(true)
    .build()?;

    position_windows(app, Some(&window))?;
    Ok(())
}

pub fn position_windows(
    app: &tauri::AppHandle,
    debug: Option<&tauri::WebviewWindow>,
) -> tauri::Result<()> {
    let Some(main) = app.get_webview_window("main") else {
        return Ok(());
    };

    if let Some(monitor) = main.current_monitor()? {
        let work = monitor.work_area();
        let total_width = if debug.is_some() {
            DROP_SIZE.0 as i32 + GAP + DEBUG_SIZE.0 as i32
        } else {
            DROP_SIZE.0 as i32
        };
        let total_height = DROP_SIZE.1.max(DEBUG_SIZE.1) as i32;
        let start_x = work.position.x + (work.size.width as i32 - total_width).max(0) / 2;
        let start_y = work.position.y + (work.size.height as i32 - total_height).max(0) / 2;

        let _ = main.set_size(Size::Physical(PhysicalSize::new(DROP_SIZE.0, DROP_SIZE.1)));
        let _ = main.set_position(PhysicalPosition::new(start_x, start_y));

        if let Some(debug) = debug {
            let debug_x = start_x + DROP_SIZE.0 as i32 + GAP;
            let _ = debug.set_position(PhysicalPosition::new(debug_x, start_y));
        }
    }
    if !hidden_mode_enabled() {
        let _ = main.show();
    }

    Ok(())
}

pub fn position_main_window(app: &tauri::AppHandle) -> tauri::Result<()> {
    position_windows(app, None)
}

fn hidden_mode_enabled() -> bool {
    match std::env::var("TEXTUREPORTAL_HIDDEN") {
        Ok(value) => !(value.is_empty() || value == "0" || value.eq_ignore_ascii_case("false")),
        Err(_) => false,
    }
}

fn debug_enabled() -> bool {
    match std::env::var("TEXTUREPORTAL_DEBUG_WINDOW") {
        Ok(value) => !(value == "0" || value.eq_ignore_ascii_case("false")),
        Err(_) => cfg!(debug_assertions),
    }
}
