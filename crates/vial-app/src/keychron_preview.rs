use super::*;
use vial_core::keychron::{Dks, HeCapabilities, HeKey, HeProfile, KeychronInfo, KeychronRgb, MatrixLighting, SnapPair, Socd};

#[::core::prelude::v1::test]
#[ignore = "interactive UI preview"]
fn preview_keychron_controls() {
    UI_PREVIEW.store(true, std::sync::atomic::Ordering::Relaxed);
    gpui_kit::application().run(|cx: &mut App| {
        let width = std::env::var("VIAL_PREVIEW_WIDTH").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1320.0);
        let height = std::env::var("VIAL_PREVIEW_HEIGHT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(860.0);
        let preview_glass = windows_compat::glass_supported() && std::env::var_os("VIAL_PREVIEW_GLASS").is_some();
        let opts = WindowOptions {
            window_background: if preview_glass { WindowBackgroundAppearance::Transparent } else { WindowBackgroundAppearance::Opaque },
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(width), px(height)), cx))),
            titlebar: Some(TitlebarOptions { title: Some("Keychron preview".into()), ..Default::default() }),
            ..Default::default()
        };
        let win = cx.open_window(opts, |window, cx| {
            let app = cx.new(|cx| {
                let mut s = VialApp::new(window_id(window), cx);
                let mut kb = Keyboard::demo();
                let keys = kb.rows * kb.cols;
                let global = HeKey { mode: 1, actuation: 15, press: 2, release: 2, ..Default::default() };
                kb.ex.keychron = Some(KeychronInfo {
                    protocol_version: 2, command_set: 2, firmware_version: "Simulated keyboard".into(),
                    report_rate: Some(3), report_rates: 0x7F, nkro: Some(true), nkro_writable: true,
                    debounce: Some((1, 5)), sleep: Some((60, 300)), he_profile: Some(0), he_profiles: 3,
                    he_caps: Some(HeCapabilities { profile_size: (4 * (keys + 1) + 4 * 19 + 4 * 3 + 32) as u16, dks_slots: 4, socd_slots: 4 }),
                    he_data: Some(HeProfile { name: "Daily".into(), global, keys: vec![HeKey::default(); keys],
                        dks: vec![Dks::default(); 4], socd: vec![Socd::default(); 4] }),
                    controller_mode: Some(2), controller_curve: Some([[0, 0], [10, 31], [30, 95], [40, 127]]),
                    rgb: Some(KeychronRgb { colors: vec![[0, 255, 180]; keys], leds: (0..keys).map(|n| Some(n as u8)).collect(), ..Default::default() }),
                    snap_click: vec![SnapPair::default(); 2],
                    ..Default::default()
                });
                kb.ex.via_rgb_matrix = Some(MatrixLighting { effects: vec![(0, "Off".into()), (1, "Solid".into()), (23, "Per Key RGB".into())], brightness: 180, effect: 23, speed: 128, color: [0, 255] });
                s.use_keyboard(kb);
                s.auto_connect = false;
                s.tutorial = None;
                s.theme = Theme { dark: std::env::var_os("VIAL_PREVIEW_LIGHT").is_none() };
                s.settings.visual_key_picker = std::env::var_os("VIAL_PREVIEW_ALPHABETICAL").is_none();
                s.page = match std::env::var("VIAL_PREVIEW_PAGE").as_deref() {
                    Ok("lighting") => Page::Lighting, Ok("keymap") => Page::Keymap, Ok("prefs") => Page::Prefs,
                    Ok("macros") => Page::Macros, Ok("tapdance") => Page::TapDance, Ok("combos") => Page::Combos,
                    Ok("overrides") => Page::Overrides, Ok("repeat") => Page::AltRepeat, Ok("tester") => Page::Tester,
                    Ok("toolbox") => Page::Toolbox, _ => Page::Settings,
                };
                s.set_page(s.page, cx);
                if let Ok(tab) = std::env::var("VIAL_PREVIEW_QMK") {
                    s.page = Page::Settings;
                    s.tab = tab.parse().unwrap_or(3);
                }
                if std::env::var_os("VIAL_PREVIEW_RECOVERY").is_some() {
                    let info = DeviceInfo { path: std::ffi::CString::new("preview").unwrap(), vendor_id: 1, product_id: 2,
                        title: "Older VIA keyboard".into(), is_vial: false, xap: false };
                    let mut recovery = crate::via::Recovery::new(info, vec![]);
                    let mut cells = Vec::new();
                    for (row, keys) in crate::picker_layout::ROWS.iter().enumerate() {
                        for (col, key) in keys.iter().enumerate() { cells.push(vial_core::recovery::Cell { row: row as u8, col: col as u8, code: key.0 }); }
                    }
                    recovery.positions = cells.iter().map(|c| (c.col as f32, c.row as f32, 1.0)).collect();
                    recovery.cells = cells;
                    recovery.message = "Recovered assigned keys from layer 0. Choose a layout, select a key and adjust its position. Disabled keys and custom controls may need an original definition.".into();
                    s.recovery = Some(recovery);
                    s.recovery_template(true);
                    if std::env::var("VIAL_PREVIEW_RECOVERY").as_deref() == Ok("search") {
                        let info = s.recovery.take().unwrap().info;
                        s.recovery = Some(crate::via::Recovery::new(info, vec![]));
                    }
                }
                if let Ok(step) = std::env::var("VIAL_PREVIEW_TUTORIAL") {
                    s.start_tutorial(cx);
                    s.tutorial_go(step.parse().unwrap_or(0), cx);
                }
                s.devices = vec![DeviceInfo { path: std::ffi::CString::new("preview").unwrap(), vendor_id: 0x3434, product_id: 0,
                    title: "Keychron Very Long Keyboard Name With Multiple Layout And Firmware Details".into(), is_vial: false, xap: false }];
                s
            });
            let focus = app.read(cx).focus.clone();
            window.focus(&focus, cx);
            app
        }).unwrap();
        cx.spawn(async move |cx| {
            if preview_glass {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                win.update(cx, |s, _, _| {
                    glass::attach(s.hwnd, s.theme.dark);
                    glass::shown(s.hwnd);
                }).ok();
                for _ in 0..20 {
                    cx.background_executor().timer(Duration::from_millis(500)).await;
                    win.update(cx, |s, _, cx| {
                        eprintln!("Glass state: {:?}", glass::state(s.hwnd));
                        cx.notify();
                    }).ok();
                }
            }
            cx.background_executor().timer(Duration::from_secs(40)).await;
            cx.update(|cx| cx.quit());
        }).detach();
    });
    UI_PREVIEW.store(false, std::sync::atomic::Ordering::Relaxed);
}
