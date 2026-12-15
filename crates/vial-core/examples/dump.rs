
use vial_core::{Target, keycodes};

fn main() {
    let api = hidapi::HidApi::new().unwrap();
    let Some(info) = vial_core::enumerate(&api).into_iter().find(|d| d.is_vial) else {
        println!("no Vial keyboard found");
        return;
    };
    println!("found: {} ({:04x}:{:04x})", info.title, info.vendor_id, info.product_id);
    let t = std::time::Instant::now();
    match vial_core::open(&api, &info) {
        Ok(kb) => {
            println!("loaded in {:?}: name={:?} via={} vial={} id={:016x}", t.elapsed(), kb.name, kb.via_protocol, kb.vial_protocol, kb.keyboard_id);
            println!("matrix {}x{}, layers {}, keys {}, encoders {}, layout options {:?} = {}", kb.rows, kb.cols, kb.layers, kb.keys.len(), kb.encoder_count, kb.layout_labels.iter().map(|l| l.name()).collect::<Vec<_>>(), kb.snap.layout_options);
            let e = &kb.ex;
            println!("tap dance {} combos {} overrides {} alt-repeat {} macros {} ({} bytes) settings {} lighting rgblight={} backlight={} vialrgb={} unlocked={}", e.tap_dance.len(), e.combos.len(), e.overrides.len(), e.alt_repeat.len(), e.macros.len(), e.macro_memory, e.settings.len(), e.lighting.rgblight, e.lighting.backlight, e.lighting.vialrgb, e.unlocked);
            for k in kb.keys.iter().take(14) {
                if let Target::Matrix(r, c) = k.target {
                    println!("  ({r},{c}) layer0 = {}", keycodes::proto(kb.vial_protocol).label(kb.keycode(0, k)));
                }
            }
        }
        Err(e) => println!("load failed: {e}"),
    }
}
