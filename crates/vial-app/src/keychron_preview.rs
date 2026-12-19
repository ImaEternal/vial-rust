use super::*;
use vial_core::keychron::{Dks, HeCapabilities, HeKey, HeProfile, KeychronInfo, KeychronRgb, MatrixLighting, SnapPair, Socd};

#[::core::prelude::v1::test]
#[ignore = "interactive UI preview"]
fn preview_keychron_controls() {
    UI_PREVIEW.store(true, std::sync::atomic::Ordering::Relaxed);
    gpui_kit::application().run(|cx: &mut App| {
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1320.0), px(860.0)), cx))),
            titlebar: Some(TitlebarOptions { title: Some("Keychron preview".into()), ..Default::default() }),
            ..Default::default()
        };
        cx.open_window(opts, |window, cx| {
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
                s.theme = Theme { dark: true };
                s.page = match std::env::var("VIAL_PREVIEW_PAGE").as_deref() { Ok("lighting") => Page::Lighting, _ => Page::Settings };
                s.devices = vec![DeviceInfo { path: std::ffi::CString::new("preview").unwrap(), vendor_id: 0x3434, product_id: 0,
                    title: "Keychron Very Long Keyboard Name With Multiple Layout And Firmware Details".into(), is_vial: false, xap: false }];
                s
            });
            let focus = app.read(cx).focus.clone();
            window.focus(&focus, cx);
            app
        }).unwrap();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs(40)).await;
            cx.update(|cx| cx.quit());
        }).detach();
    });
    UI_PREVIEW.store(false, std::sync::atomic::Ordering::Relaxed);
}
