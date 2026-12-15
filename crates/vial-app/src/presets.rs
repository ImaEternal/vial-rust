
use vial_core::{Key, Snapshot, keycodes::Proto};

pub struct Preset {
    pub name: &'static str,
    pub about: &'static str,

    pub map: &'static [(&'static str, &'static str)],

    pub rest_transparent: bool,

    pub upper_only: bool,
}

pub const ALL: &[Preset] = &[
    Preset { name: "Arrow keys on H J K L", about: "Vim-style cursor movement while this layer is held.", map: &[("KC_H", "KC_LEFT"), ("KC_J", "KC_DOWN"), ("KC_K", "KC_UP"), ("KC_L", "KC_RGHT")], rest_transparent: true, upper_only: true },
    Preset {
        name: "Number pad on the right hand",
        about: "U I O, J K L and M , . become 7 8 9, 4 5 6 and 1 2 3.",
        map: &[("KC_U", "KC_7"), ("KC_I", "KC_8"), ("KC_O", "KC_9"), ("KC_J", "KC_4"), ("KC_K", "KC_5"), ("KC_L", "KC_6"), ("KC_M", "KC_1"), ("KC_COMM", "KC_2"), ("KC_DOT", "KC_3"), ("KC_N", "KC_0")],
        rest_transparent: true,
        upper_only: true,
    },
    Preset {
        name: "Media keys on the F row",
        about: "F1 to F8 control volume, playback and brightness.",
        map: &[("KC_F1", "KC_MUTE"), ("KC_F2", "KC_VOLD"), ("KC_F3", "KC_VOLU"), ("KC_F4", "KC_MPRV"), ("KC_F5", "KC_MPLY"), ("KC_F6", "KC_MNXT"), ("KC_F7", "KC_BRID"), ("KC_F8", "KC_BRIU")],
        rest_transparent: true,
        upper_only: true,
    },
    Preset { name: "Gaming: turn off the Windows keys", about: "Stops the Start menu from popping up mid-game.", map: &[("KC_LGUI", "KC_NO"), ("KC_RGUI", "KC_NO")], rest_transparent: false, upper_only: false },
    Preset { name: "Caps Lock becomes Ctrl", about: "A comfortable Ctrl on the home row.", map: &[("KC_CAPS", "KC_LCTL")], rest_transparent: false, upper_only: false },
    Preset { name: "Caps Lock becomes Escape", about: "Escape under your finger, handy in editors.", map: &[("KC_CAPS", "KC_ESC")], rest_transparent: false, upper_only: false },
];

pub fn changes(p: &Preset, proto: &Proto, keys: &[Key], snap: &Snapshot, layer: usize) -> Vec<(usize, u16)> {
    let rules: Vec<(u16, u16)> = p.map.iter().filter_map(|(from, to)| Some((proto.parse(from)?, proto.parse(to)?))).collect();
    let trns = proto.parse("KC_TRNS").unwrap_or(1);
    keys.iter()
        .enumerate()
        .filter_map(|(i, k)| {
            let base = snap.keycode(0, k);
            match rules.iter().find(|(from, _)| *from == base) {
                Some((_, to)) => Some((i, *to)),
                None if p.rest_transparent => Some((i, trns)),
                None => None,
            }
        })
        .filter(|(i, code)| snap.keycode(layer, &keys[*i]) != *code)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vial_core::Keyboard;

    #[test]
    fn vim_layer_maps_hjkl_and_clears_the_rest() {
        let kb = Keyboard::demo();
        let proto = vial_core::keycodes::proto(kb.vial_protocol);
        let c = changes(&ALL[0], proto, &kb.keys, &kb.snap, 2);
        let h = kb.keys.iter().position(|k| kb.snap.keycode(0, k) == proto.parse("KC_H").unwrap()).unwrap();
        assert!(c.contains(&(h, proto.parse("KC_LEFT").unwrap())));

        let c1 = changes(&ALL[0], proto, &kb.keys, &kb.snap, 1);
        assert!(c1.iter().any(|(_, code)| *code == proto.parse("KC_TRNS").unwrap()) && !c1.contains(&(h, proto.parse("KC_LEFT").unwrap())));
    }

    #[test]
    fn single_swaps_touch_only_that_key() {
        let kb = Keyboard::demo();
        let proto = vial_core::keycodes::proto(kb.vial_protocol);
        let c = changes(&ALL[4], proto, &kb.keys, &kb.snap, 0);
        assert_eq!(c.len(), 1);
    }
}
