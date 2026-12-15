
use crate::keycodes::{Kc, Proto};

pub const V5: Proto = Proto {
    to: 0x5000, mo: 0x5100, df: 0x5200, tg: 0x5300, osl: 0x5400, tt: 0x5800,
    td: 0x5700, macro_: 0x5f12, mt: 0x6000,
    keycodes: &[
        Kc { group: "special", id: "KC_NO", label: "", tip: "", code: 0x0000, masked: false },
        Kc { group: "special", id: "KC_TRNS", label: "▽", tip: "", code: 0x0001, masked: false },
        Kc { group: "basic", id: "KC_A", label: "A", tip: "", code: 0x0004, masked: false },
        Kc { group: "basic", id: "KC_B", label: "B", tip: "", code: 0x0005, masked: false },
        Kc { group: "basic", id: "KC_C", label: "C", tip: "", code: 0x0006, masked: false },
        Kc { group: "basic", id: "KC_D", label: "D", tip: "", code: 0x0007, masked: false },
        Kc { group: "basic", id: "KC_E", label: "E", tip: "", code: 0x0008, masked: false },
        Kc { group: "basic", id: "KC_F", label: "F", tip: "", code: 0x0009, masked: false },
        Kc { group: "basic", id: "KC_G", label: "G", tip: "", code: 0x000a, masked: false },
        Kc { group: "basic", id: "KC_H", label: "H", tip: "", code: 0x000b, masked: false },
        Kc { group: "basic", id: "KC_I", label: "I", tip: "", code: 0x000c, masked: false },
        Kc { group: "basic", id: "KC_J", label: "J", tip: "", code: 0x000d, masked: false },
        Kc { group: "basic", id: "KC_K", label: "K", tip: "", code: 0x000e, masked: false },
        Kc { group: "basic", id: "KC_L", label: "L", tip: "", code: 0x000f, masked: false },
        Kc { group: "basic", id: "KC_M", label: "M", tip: "", code: 0x0010, masked: false },
        Kc { group: "basic", id: "KC_N", label: "N", tip: "", code: 0x0011, masked: false },
        Kc { group: "basic", id: "KC_O", label: "O", tip: "", code: 0x0012, masked: false },
        Kc { group: "basic", id: "KC_P", label: "P", tip: "", code: 0x0013, masked: false },
        Kc { group: "basic", id: "KC_Q", label: "Q", tip: "", code: 0x0014, masked: false },
        Kc { group: "basic", id: "KC_R", label: "R", tip: "", code: 0x0015, masked: false },
        Kc { group: "basic", id: "KC_S", label: "S", tip: "", code: 0x0016, masked: false },
        Kc { group: "basic", id: "KC_T", label: "T", tip: "", code: 0x0017, masked: false },
        Kc { group: "basic", id: "KC_U", label: "U", tip: "", code: 0x0018, masked: false },
        Kc { group: "basic", id: "KC_V", label: "V", tip: "", code: 0x0019, masked: false },
        Kc { group: "basic", id: "KC_W", label: "W", tip: "", code: 0x001a, masked: false },
        Kc { group: "basic", id: "KC_X", label: "X", tip: "", code: 0x001b, masked: false },
        Kc { group: "basic", id: "KC_Y", label: "Y", tip: "", code: 0x001c, masked: false },
        Kc { group: "basic", id: "KC_Z", label: "Z", tip: "", code: 0x001d, masked: false },
        Kc { group: "basic", id: "KC_1", label: "!
1", tip: "", code: 0x001e, masked: false },
        Kc { group: "basic", id: "KC_2", label: "@
2", tip: "", code: 0x001f, masked: false },
        Kc { group: "basic", id: "KC_3", label: "#
3", tip: "", code: 0x0020, masked: false },
        Kc { group: "basic", id: "KC_4", label: "$
4", tip: "", code: 0x0021, masked: false },
        Kc { group: "basic", id: "KC_5", label: "%
5", tip: "", code: 0x0022, masked: false },
        Kc { group: "basic", id: "KC_6", label: "^
6", tip: "", code: 0x0023, masked: false },
        Kc { group: "basic", id: "KC_7", label: "&
7", tip: "", code: 0x0024, masked: false },
        Kc { group: "basic", id: "KC_8", label: "*
8", tip: "", code: 0x0025, masked: false },
        Kc { group: "basic", id: "KC_9", label: "(
9", tip: "", code: 0x0026, masked: false },
        Kc { group: "basic", id: "KC_0", label: ")
0", tip: "", code: 0x0027, masked: false },
        Kc { group: "basic", id: "KC_ENTER", label: "Enter", tip: "", code: 0x0028, masked: false },
        Kc { group: "basic", id: "KC_ESCAPE", label: "Esc", tip: "", code: 0x0029, masked: false },
        Kc { group: "basic", id: "KC_BSPACE", label: "Bksp", tip: "", code: 0x002a, masked: false },
        Kc { group: "basic", id: "KC_TAB", label: "Tab", tip: "", code: 0x002b, masked: false },
        Kc { group: "basic", id: "KC_SPACE", label: "Space", tip: "", code: 0x002c, masked: false },
        Kc { group: "basic", id: "KC_MINUS", label: "_
-", tip: "", code: 0x002d, masked: false },
        Kc { group: "basic", id: "KC_EQUAL", label: "+
=", tip: "", code: 0x002e, masked: false },
        Kc { group: "basic", id: "KC_LBRACKET", label: "{
[", tip: "", code: 0x002f, masked: false },
        Kc { group: "basic", id: "KC_RBRACKET", label: "}
]", tip: "", code: 0x0030, masked: false },
        Kc { group: "basic", id: "KC_BSLASH", label: "|
\\", tip: "", code: 0x0031, masked: false },
        Kc { group: "basic", id: "KC_SCOLON", label: ":
;", tip: "", code: 0x0033, masked: false },
        Kc { group: "basic", id: "KC_QUOTE", label: "\"
'", tip: "", code: 0x0034, masked: false },
        Kc { group: "basic", id: "KC_GRAVE", label: "~
`", tip: "", code: 0x0035, masked: false },
        Kc { group: "basic", id: "KC_COMMA", label: "<
,", tip: "", code: 0x0036, masked: false },
        Kc { group: "basic", id: "KC_DOT", label: ">
.", tip: "", code: 0x0037, masked: false },
        Kc { group: "basic", id: "KC_SLASH", label: "?
/", tip: "", code: 0x0038, masked: false },
        Kc { group: "basic", id: "KC_CAPSLOCK", label: "Caps
Lock", tip: "", code: 0x0039, masked: false },
        Kc { group: "basic", id: "KC_F1", label: "F1", tip: "", code: 0x003a, masked: false },
        Kc { group: "basic", id: "KC_F2", label: "F2", tip: "", code: 0x003b, masked: false },
        Kc { group: "basic", id: "KC_F3", label: "F3", tip: "", code: 0x003c, masked: false },
        Kc { group: "basic", id: "KC_F4", label: "F4", tip: "", code: 0x003d, masked: false },
        Kc { group: "basic", id: "KC_F5", label: "F5", tip: "", code: 0x003e, masked: false },
        Kc { group: "basic", id: "KC_F6", label: "F6", tip: "", code: 0x003f, masked: false },
        Kc { group: "basic", id: "KC_F7", label: "F7", tip: "", code: 0x0040, masked: false },
        Kc { group: "basic", id: "KC_F8", label: "F8", tip: "", code: 0x0041, masked: false },
        Kc { group: "basic", id: "KC_F9", label: "F9", tip: "", code: 0x0042, masked: false },
        Kc { group: "basic", id: "KC_F10", label: "F10", tip: "", code: 0x0043, masked: false },
        Kc { group: "basic", id: "KC_F11", label: "F11", tip: "", code: 0x0044, masked: false },
        Kc { group: "basic", id: "KC_F12", label: "F12", tip: "", code: 0x0045, masked: false },
        Kc { group: "basic", id: "KC_APPLICATION", label: "Menu", tip: "", code: 0x0065, masked: false },
        Kc { group: "basic", id: "KC_LCTRL", label: "LCtrl", tip: "", code: 0x00e0, masked: false },
        Kc { group: "basic", id: "KC_LSHIFT", label: "LShift", tip: "", code: 0x00e1, masked: false },
        Kc { group: "basic", id: "KC_LALT", label: "LAlt", tip: "", code: 0x00e2, masked: false },
        Kc { group: "basic", id: "KC_LGUI", label: "LGui", tip: "", code: 0x00e3, masked: false },
        Kc { group: "basic", id: "KC_RCTRL", label: "RCtrl", tip: "", code: 0x00e4, masked: false },
        Kc { group: "basic", id: "KC_RSHIFT", label: "RShift", tip: "", code: 0x00e5, masked: false },
        Kc { group: "basic", id: "KC_RALT", label: "RAlt", tip: "", code: 0x00e6, masked: false },
        Kc { group: "basic", id: "KC_RGUI", label: "RGui", tip: "", code: 0x00e7, masked: false },
        Kc { group: "basic", id: "KC_NUMLOCK", label: "Num
Lock", tip: "", code: 0x0053, masked: false },
        Kc { group: "basic", id: "KC_KP_SLASH", label: "/", tip: "", code: 0x0054, masked: false },
        Kc { group: "basic", id: "KC_KP_ASTERISK", label: "*", tip: "", code: 0x0055, masked: false },
        Kc { group: "basic", id: "KC_KP_MINUS", label: "-", tip: "", code: 0x0056, masked: false },
        Kc { group: "basic", id: "KC_KP_PLUS", label: "+", tip: "", code: 0x0057, masked: false },
        Kc { group: "basic", id: "KC_KP_ENTER", label: "Num
Enter", tip: "", code: 0x0058, masked: false },
        Kc { group: "basic", id: "KC_KP_1", label: "1", tip: "", code: 0x0059, masked: false },
        Kc { group: "basic", id: "KC_KP_2", label: "2", tip: "", code: 0x005a, masked: false },
        Kc { group: "basic", id: "KC_KP_3", label: "3", tip: "", code: 0x005b, masked: false },
        Kc { group: "basic", id: "KC_KP_4", label: "4", tip: "", code: 0x005c, masked: false },
        Kc { group: "basic", id: "KC_KP_5", label: "5", tip: "", code: 0x005d, masked: false },
        Kc { group: "basic", id: "KC_KP_6", label: "6", tip: "", code: 0x005e, masked: false },
        Kc { group: "basic", id: "KC_KP_7", label: "7", tip: "", code: 0x005f, masked: false },
        Kc { group: "basic", id: "KC_KP_8", label: "8", tip: "", code: 0x0060, masked: false },
        Kc { group: "basic", id: "KC_KP_9", label: "9", tip: "", code: 0x0061, masked: false },
        Kc { group: "basic", id: "KC_KP_0", label: "0", tip: "", code: 0x0062, masked: false },
        Kc { group: "basic", id: "KC_KP_DOT", label: ".", tip: "", code: 0x0063, masked: false },
        Kc { group: "basic", id: "KC_KP_EQUAL", label: "=", tip: "", code: 0x0067, masked: false },
        Kc { group: "basic", id: "KC_KP_COMMA", label: ",", tip: "", code: 0x0085, masked: false },
        Kc { group: "basic", id: "KC_PSCREEN", label: "Print
Screen", tip: "", code: 0x0046, masked: false },
        Kc { group: "basic", id: "KC_SCROLLLOCK", label: "Scroll
Lock", tip: "", code: 0x0047, masked: false },
        Kc { group: "basic", id: "KC_PAUSE", label: "Pause", tip: "", code: 0x0048, masked: false },
        Kc { group: "basic", id: "KC_INSERT", label: "Insert", tip: "", code: 0x0049, masked: false },
        Kc { group: "basic", id: "KC_HOME", label: "Home", tip: "", code: 0x004a, masked: false },
        Kc { group: "basic", id: "KC_PGUP", label: "Page
Up", tip: "", code: 0x004b, masked: false },
        Kc { group: "basic", id: "KC_DELETE", label: "Del", tip: "", code: 0x004c, masked: false },
        Kc { group: "basic", id: "KC_END", label: "End", tip: "", code: 0x004d, masked: false },
        Kc { group: "basic", id: "KC_PGDOWN", label: "Page
Down", tip: "", code: 0x004e, masked: false },
        Kc { group: "basic", id: "KC_RIGHT", label: "Right", tip: "", code: 0x004f, masked: false },
        Kc { group: "basic", id: "KC_LEFT", label: "Left", tip: "", code: 0x0050, masked: false },
        Kc { group: "basic", id: "KC_DOWN", label: "Down", tip: "", code: 0x0051, masked: false },
        Kc { group: "basic", id: "KC_UP", label: "Up", tip: "", code: 0x0052, masked: false },
        Kc { group: "shifted", id: "KC_TILD", label: "~", tip: "", code: 0x0235, masked: false },
        Kc { group: "shifted", id: "KC_EXLM", label: "!", tip: "", code: 0x021e, masked: false },
        Kc { group: "shifted", id: "KC_AT", label: "@", tip: "", code: 0x021f, masked: false },
        Kc { group: "shifted", id: "KC_HASH", label: "#", tip: "", code: 0x0220, masked: false },
        Kc { group: "shifted", id: "KC_DLR", label: "$", tip: "", code: 0x0221, masked: false },
        Kc { group: "shifted", id: "KC_PERC", label: "%", tip: "", code: 0x0222, masked: false },
        Kc { group: "shifted", id: "KC_CIRC", label: "^", tip: "", code: 0x0223, masked: false },
        Kc { group: "shifted", id: "KC_AMPR", label: "&", tip: "", code: 0x0224, masked: false },
        Kc { group: "shifted", id: "KC_ASTR", label: "*", tip: "", code: 0x0225, masked: false },
        Kc { group: "shifted", id: "KC_LPRN", label: "(", tip: "", code: 0x0226, masked: false },
        Kc { group: "shifted", id: "KC_RPRN", label: ")", tip: "", code: 0x0227, masked: false },
        Kc { group: "shifted", id: "KC_UNDS", label: "_", tip: "", code: 0x022d, masked: false },
        Kc { group: "shifted", id: "KC_PLUS", label: "+", tip: "", code: 0x022e, masked: false },
        Kc { group: "shifted", id: "KC_LCBR", label: "{", tip: "", code: 0x022f, masked: false },
        Kc { group: "shifted", id: "KC_RCBR", label: "}", tip: "", code: 0x0230, masked: false },
        Kc { group: "shifted", id: "KC_LT", label: "<", tip: "", code: 0x0236, masked: false },
        Kc { group: "shifted", id: "KC_GT", label: ">", tip: "", code: 0x0237, masked: false },
        Kc { group: "shifted", id: "KC_COLN", label: ":", tip: "", code: 0x0233, masked: false },
        Kc { group: "shifted", id: "KC_PIPE", label: "|", tip: "", code: 0x0231, masked: false },
        Kc { group: "shifted", id: "KC_QUES", label: "?", tip: "", code: 0x0238, masked: false },
        Kc { group: "shifted", id: "KC_DQUO", label: "\"", tip: "", code: 0x0234, masked: false },
        Kc { group: "iso", id: "KC_NONUS_HASH", label: "~
#", tip: "Non-US # and ~", code: 0x0032, masked: false },
        Kc { group: "iso", id: "KC_NONUS_BSLASH", label: "|
\\", tip: "Non-US \\ and |", code: 0x0064, masked: false },
        Kc { group: "iso", id: "KC_RO", label: "_
\\", tip: "JIS \\ and _", code: 0x0087, masked: false },
        Kc { group: "iso", id: "KC_KANA", label: "カタカナ
ひらがな", tip: "JIS Katakana/Hiragana", code: 0x0088, masked: false },
        Kc { group: "iso", id: "KC_JYEN", label: "|
¥", tip: "", code: 0x0089, masked: false },
        Kc { group: "iso", id: "KC_HENK", label: "変換", tip: "JIS Henkan", code: 0x008a, masked: false },
        Kc { group: "iso", id: "KC_MHEN", label: "無変換", tip: "JIS Muhenkan", code: 0x008b, masked: false },
        Kc { group: "iso", id: "KC_LANG1", label: "한영
かな", tip: "Korean Han/Yeong / JP Mac Kana", code: 0x0090, masked: false },
        Kc { group: "iso", id: "KC_LANG2", label: "漢字
英数", tip: "Korean Hanja / JP Mac Eisu", code: 0x0091, masked: false },
        Kc { group: "boot", id: "QK_BOOT", label: "Boot-
loader", tip: "Put the keyboard into bootloader mode for flashing", code: 0x5c00, masked: false },
        Kc { group: "boot", id: "QK_REBOOT", label: "Reboot", tip: "Reboots the keyboard. Does not load the bootloader", code: 0x999d, masked: false },
        Kc { group: "boot", id: "QK_CLEAR_EEPROM", label: "Clear
EEPROM", tip: "Reinitializes the keyboard's EEPROM (persistent memory)", code: 0x5cdf, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT)", label: "OSM
LSft", tip: "Enable Left Shift for one keypress", code: 0x5502, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL)", label: "OSM
LCtl", tip: "Enable Left Control for one keypress", code: 0x5501, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LALT)", label: "OSM
LAlt", tip: "Enable Left Alt for one keypress", code: 0x5504, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LGUI)", label: "OSM
LGUI", tip: "Enable Left GUI for one keypress", code: 0x5508, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT)", label: "OSM
RSft", tip: "Enable Right Shift for one keypress", code: 0x5512, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL)", label: "OSM
RCtl", tip: "Enable Right Control for one keypress", code: 0x5511, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RALT)", label: "OSM
RAlt", tip: "Enable Right Alt for one keypress", code: 0x5514, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RGUI)", label: "OSM
RGUI", tip: "Enable Right GUI for one keypress", code: 0x5518, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LSFT)", label: "OSM
CS", tip: "Enable Left Control and Shift for one keypress", code: 0x5503, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LALT)", label: "OSM
CA", tip: "Enable Left Control and Alt for one keypress", code: 0x5505, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LGUI)", label: "OSM
CG", tip: "Enable Left Control and GUI for one keypress", code: 0x5509, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT|MOD_LALT)", label: "OSM
SA", tip: "Enable Left Shift and Alt for one keypress", code: 0x5506, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT|MOD_LGUI)", label: "OSM
SG", tip: "Enable Left Shift and GUI for one keypress", code: 0x550a, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LALT|MOD_LGUI)", label: "OSM
AG", tip: "Enable Left Alt and GUI for one keypress", code: 0x550c, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT)", label: "OSM
RCS", tip: "Enable Right Control and Shift for one keypress", code: 0x5513, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RALT)", label: "OSM
RCA", tip: "Enable Right Control and Alt for one keypress", code: 0x5515, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RGUI)", label: "OSM
RCG", tip: "Enable Right Control and GUI for one keypress", code: 0x5519, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT|MOD_RALT)", label: "OSM
RSA", tip: "Enable Right Shift and Alt for one keypress", code: 0x5516, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT|MOD_RGUI)", label: "OSM
RSG", tip: "Enable Right Shift and GUI for one keypress", code: 0x551a, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RALT|MOD_RGUI)", label: "OSM
RAG", tip: "Enable Right Alt and GUI for one keypress", code: 0x551c, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LSFT|MOD_LGUI)", label: "OSM
CSG", tip: "Enable Left Control, Shift, and GUI for one keypress", code: 0x550b, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LALT|MOD_LGUI)", label: "OSM
CAG", tip: "Enable Left Control, Alt, and GUI for one keypress", code: 0x550d, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT|MOD_LALT|MOD_LGUI)", label: "OSM
SAG", tip: "Enable Left Shift, Alt, and GUI for one keypress", code: 0x550e, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT|MOD_RGUI)", label: "OSM
RCSG", tip: "Enable Right Control, Shift, and GUI for one keypress", code: 0x551b, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RALT|MOD_RGUI)", label: "OSM
RCAG", tip: "Enable Right Control, Alt, and GUI for one keypress", code: 0x551d, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT|MOD_RALT|MOD_RGUI)", label: "OSM
RSAG", tip: "Enable Right Shift, Alt, and GUI for one keypress", code: 0x551e, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_MEH)", label: "OSM
Meh", tip: "Enable Left Control, Shift, and Alt for one keypress", code: 0x5507, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_HYPR)", label: "OSM
Hyper", tip: "Enable Left Control, Shift, Alt, and GUI for one keypress", code: 0x550f, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT|MOD_RALT)", label: "OSM
RMeh", tip: "Enable Right Control, Shift, and Alt for one keypress", code: 0x5517, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT|MOD_RALT|MOD_RGUI)", label: "OSM
RHyp", tip: "Enable Right Control, Shift, Alt, and GUI for one keypress", code: 0x551f, masked: false },
        Kc { group: "modifiers", id: "LSFT(kc)", label: "LSft
(kc)", tip: "", code: 0x0200, masked: true },
        Kc { group: "modifiers", id: "LCTL(kc)", label: "LCtl
(kc)", tip: "", code: 0x0100, masked: true },
        Kc { group: "modifiers", id: "LALT(kc)", label: "LAlt
(kc)", tip: "", code: 0x0400, masked: true },
        Kc { group: "modifiers", id: "LGUI(kc)", label: "LGui
(kc)", tip: "", code: 0x0800, masked: true },
        Kc { group: "modifiers", id: "RSFT(kc)", label: "RSft
(kc)", tip: "", code: 0x1200, masked: true },
        Kc { group: "modifiers", id: "RCTL(kc)", label: "RCtl
(kc)", tip: "", code: 0x1100, masked: true },
        Kc { group: "modifiers", id: "RALT(kc)", label: "RAlt
(kc)", tip: "", code: 0x1400, masked: true },
        Kc { group: "modifiers", id: "RGUI(kc)", label: "RGui
(kc)", tip: "", code: 0x1800, masked: true },
        Kc { group: "modifiers", id: "C_S(kc)", label: "LCS
(kc)", tip: "LCTL + LSFT", code: 0x0300, masked: true },
        Kc { group: "modifiers", id: "LCA(kc)", label: "LCA
(kc)", tip: "LCTL + LALT", code: 0x0500, masked: true },
        Kc { group: "modifiers", id: "LCG(kc)", label: "LCG
(kc)", tip: "LCTL + LGUI", code: 0x0900, masked: true },
        Kc { group: "modifiers", id: "LSA(kc)", label: "LSA
(kc)", tip: "LSFT + LALT", code: 0x0600, masked: true },
        Kc { group: "modifiers", id: "LAG(kc)", label: "LAG
(kc)", tip: "LALT + LGUI", code: 0x0c00, masked: true },
        Kc { group: "modifiers", id: "SGUI(kc)", label: "LSG
(kc)", tip: "LGUI + LSFT", code: 0x0a00, masked: true },
        Kc { group: "modifiers", id: "LCAG(kc)", label: "LCAG
(kc)", tip: "LCTL + LALT + LGUI", code: 0x0d00, masked: true },
        Kc { group: "modifiers", id: "RCG(kc)", label: "RCG
(kc)", tip: "RCTL + RGUI", code: 0x1900, masked: true },
        Kc { group: "modifiers", id: "MEH(kc)", label: "Meh
(kc)", tip: "LCTL + LSFT + LALT", code: 0x0700, masked: true },
        Kc { group: "modifiers", id: "HYPR(kc)", label: "Hyper
(kc)", tip: "LCTL + LSFT + LALT + LGUI", code: 0x0f00, masked: true },
        Kc { group: "modifiers", id: "LSFT_T(kc)", label: "LSft_T
(kc)", tip: "Left Shift when held, kc when tapped", code: 0x6200, masked: true },
        Kc { group: "modifiers", id: "LCTL_T(kc)", label: "LCtl_T
(kc)", tip: "Left Control when held, kc when tapped", code: 0x6100, masked: true },
        Kc { group: "modifiers", id: "LALT_T(kc)", label: "LAlt_T
(kc)", tip: "Left Alt when held, kc when tapped", code: 0x6400, masked: true },
        Kc { group: "modifiers", id: "LGUI_T(kc)", label: "LGui_T
(kc)", tip: "Left GUI when held, kc when tapped", code: 0x6800, masked: true },
        Kc { group: "modifiers", id: "RSFT_T(kc)", label: "RSft_T
(kc)", tip: "Right Shift when held, kc when tapped", code: 0x7200, masked: true },
        Kc { group: "modifiers", id: "RCTL_T(kc)", label: "RCtl_T
(kc)", tip: "Right Control when held, kc when tapped", code: 0x7100, masked: true },
        Kc { group: "modifiers", id: "RALT_T(kc)", label: "RAlt_T
(kc)", tip: "Right Alt when held, kc when tapped", code: 0x7400, masked: true },
        Kc { group: "modifiers", id: "RGUI_T(kc)", label: "RGui_T
(kc)", tip: "Right GUI when held, kc when tapped", code: 0x7800, masked: true },
        Kc { group: "modifiers", id: "C_S_T(kc)", label: "LCS_T
(kc)", tip: "Left Control + Left Shift when held, kc when tapped", code: 0x6300, masked: true },
        Kc { group: "modifiers", id: "LCA_T(kc)", label: "LCA_T
(kc)", tip: "LCTL + LALT when held, kc when tapped", code: 0x6500, masked: true },
        Kc { group: "modifiers", id: "LCG_T(kc)", label: "LCG_T
(kc)", tip: "LCTL + LGUI when held, kc when tapped", code: 0x6900, masked: true },
        Kc { group: "modifiers", id: "LSA_T(kc)", label: "LSA_T
(kc)", tip: "LSFT + LALT when held, kc when tapped", code: 0x6600, masked: true },
        Kc { group: "modifiers", id: "LAG_T(kc)", label: "LAG_T
(kc)", tip: "LALT + LGUI when held, kc when tapped", code: 0x6c00, masked: true },
        Kc { group: "modifiers", id: "SGUI_T(kc)", label: "LSG_T
(kc)", tip: "LGUI + LSFT when held, kc when tapped", code: 0x6a00, masked: true },
        Kc { group: "modifiers", id: "LCAG_T(kc)", label: "LCAG_T
(kc)", tip: "LCTL + LALT + LGUI when held, kc when tapped", code: 0x6d00, masked: true },
        Kc { group: "modifiers", id: "RCG_T(kc)", label: "RCG_T
(kc)", tip: "RCTL + RGUI when held, kc when tapped", code: 0x7900, masked: true },
        Kc { group: "modifiers", id: "RCAG_T(kc)", label: "RCAG_T
(kc)", tip: "RCTL + RALT + RGUI when held, kc when tapped", code: 0x7d00, masked: true },
        Kc { group: "modifiers", id: "MEH_T(kc)", label: "Meh_T
(kc)", tip: "LCTL + LSFT + LALT when held, kc when tapped", code: 0x6700, masked: true },
        Kc { group: "modifiers", id: "ALL_T(kc)", label: "ALL_T
(kc)", tip: "LCTL + LSFT + LALT + LGUI when held, kc when tapped", code: 0x6f00, masked: true },
        Kc { group: "modifiers", id: "KC_GESC", label: "~
Esc", tip: "Esc normally, but ~ when Shift or GUI is pressed", code: 0x5c16, masked: false },
        Kc { group: "modifiers", id: "KC_LSPO", label: "LS
(", tip: "Left Shift when held, ( when tapped", code: 0x5cd7, masked: false },
        Kc { group: "modifiers", id: "KC_RSPC", label: "RS
)", tip: "Right Shift when held, ) when tapped", code: 0x5cd8, masked: false },
        Kc { group: "modifiers", id: "KC_LCPO", label: "LC
(", tip: "Left Control when held, ( when tapped", code: 0x5cf3, masked: false },
        Kc { group: "modifiers", id: "KC_RCPC", label: "RC
)", tip: "Right Control when held, ) when tapped", code: 0x5cf4, masked: false },
        Kc { group: "modifiers", id: "KC_LAPO", label: "LA
(", tip: "Left Alt when held, ( when tapped", code: 0x5cf5, masked: false },
        Kc { group: "modifiers", id: "KC_RAPC", label: "RA
)", tip: "Right Alt when held, ) when tapped", code: 0x5cf6, masked: false },
        Kc { group: "modifiers", id: "KC_SFTENT", label: "RS
Enter", tip: "Right Shift when held, Enter when tapped", code: 0x5cd9, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_CONTROL_CAPSLOCK", label: "Swap
Ctrl
Caps", tip: "Swap Caps Lock and Left Control", code: 0x5c02, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_CONTROL_CAPSLOCK", label: "Unswap
Ctrl
Caps", tip: "Unswap Caps Lock and Left Control", code: 0x5c0b, masked: false },
        Kc { group: "quantum", id: "MAGIC_CAPSLOCK_TO_CONTROL", label: "Caps
to
Ctrl", tip: "Treat Caps Lock as Control", code: 0x5c03, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNCAPSLOCK_TO_CONTROL", label: "Caps
not to
Ctrl", tip: "Stop treating Caps Lock as Control", code: 0x5c0c, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_LCTL_LGUI", label: "Swap
LCtl
LGui", tip: "Swap Left Control and GUI", code: 0x5cfa, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_LCTL_LGUI", label: "Unswap
LCtl
LGui", tip: "Unswap Left Control and GUI", code: 0x5cfc, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_RCTL_RGUI", label: "Swap
RCtl
RGui", tip: "Swap Right Control and GUI", code: 0x5cfb, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_RCTL_RGUI", label: "Unswap
RCtl
RGui", tip: "Unswap Right Control and GUI", code: 0x5cfd, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_CTL_GUI", label: "Swap
Ctl
Gui", tip: "Swap Control and GUI on both sides", code: 0x5cfe, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_CTL_GUI", label: "Unswap
Ctl
Gui", tip: "Unswap Control and GUI on both sides", code: 0x5cff, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_CTL_GUI", label: "Toggle
Ctl
Gui", tip: "Toggle Control and GUI swap on both sides", code: 0x5d00, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_LALT_LGUI", label: "Swap
LAlt
LGui", tip: "Swap Left Alt and GUI", code: 0x5c04, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_LALT_LGUI", label: "Unswap
LAlt
LGui", tip: "Unswap Left Alt and GUI", code: 0x5c0d, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_RALT_RGUI", label: "Swap
RAlt
RGui", tip: "Swap Right Alt and GUI", code: 0x5c05, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_RALT_RGUI", label: "Unswap
RAlt
RGui", tip: "Unswap Right Alt and GUI", code: 0x5c0e, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_ALT_GUI", label: "Swap
Alt
Gui", tip: "Swap Alt and GUI on both sides", code: 0x5c0a, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_ALT_GUI", label: "Unswap
Alt
Gui", tip: "Unswap Alt and GUI on both sides", code: 0x5c13, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_ALT_GUI", label: "Toggle
Alt
Gui", tip: "Toggle Alt and GUI swap on both sides", code: 0x5c15, masked: false },
        Kc { group: "quantum", id: "MAGIC_NO_GUI", label: "GUI
Off", tip: "Disable the GUI keys", code: 0x5c06, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNNO_GUI", label: "GUI
On", tip: "Enable the GUI keys", code: 0x5c0f, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_GRAVE_ESC", label: "Swap
`
Esc", tip: "Swap ` and Escape", code: 0x5c07, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_GRAVE_ESC", label: "Unswap
`
Esc", tip: "Unswap ` and Escape", code: 0x5c10, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_BACKSLASH_BACKSPACE", label: "Swap
\\
BS", tip: "Swap \\ and Backspace", code: 0x5c08, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_BACKSLASH_BACKSPACE", label: "Unswap
\\
BS", tip: "Unswap \\ and Backspace", code: 0x5c11, masked: false },
        Kc { group: "quantum", id: "MAGIC_HOST_NKRO", label: "NKRO
On", tip: "Enable N-key rollover", code: 0x5c09, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNHOST_NKRO", label: "NKRO
Off", tip: "Disable N-key rollover", code: 0x5c12, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_NKRO", label: "NKRO
Toggle", tip: "Toggle N-key rollover", code: 0x5c14, masked: false },
        Kc { group: "quantum", id: "MAGIC_EE_HANDS_LEFT", label: "EEH
Left", tip: "Set the master half of a split keyboard as the left hand (for EE_HANDS)", code: 0x5d01, masked: false },
        Kc { group: "quantum", id: "MAGIC_EE_HANDS_RIGHT", label: "EEH
Right", tip: "Set the master half of a split keyboard as the right hand (for EE_HANDS)", code: 0x5d02, masked: false },
        Kc { group: "quantum", id: "AU_ON", label: "Audio
ON", tip: "Audio mode on", code: 0x5c1d, masked: false },
        Kc { group: "quantum", id: "AU_OFF", label: "Audio
OFF", tip: "Audio mode off", code: 0x5c1e, masked: false },
        Kc { group: "quantum", id: "AU_TOG", label: "Audio
Toggle", tip: "Toggles Audio mode", code: 0x5c1f, masked: false },
        Kc { group: "quantum", id: "CLICKY_TOGGLE", label: "Clicky
Toggle", tip: "Toggles Audio clicky mode", code: 0x5c20, masked: false },
        Kc { group: "quantum", id: "CLICKY_UP", label: "Clicky
Up", tip: "Increases frequency of the clicks", code: 0x5c23, masked: false },
        Kc { group: "quantum", id: "CLICKY_DOWN", label: "Clicky
Down", tip: "Decreases frequency of the clicks", code: 0x5c24, masked: false },
        Kc { group: "quantum", id: "CLICKY_RESET", label: "Clicky
Reset", tip: "Resets frequency to default", code: 0x5c25, masked: false },
        Kc { group: "quantum", id: "MU_ON", label: "Music
On", tip: "Turns on Music Mode", code: 0x5c26, masked: false },
        Kc { group: "quantum", id: "MU_OFF", label: "Music
Off", tip: "Turns off Music Mode", code: 0x5c27, masked: false },
        Kc { group: "quantum", id: "MU_TOG", label: "Music
Toggle", tip: "Toggles Music Mode", code: 0x5c28, masked: false },
        Kc { group: "quantum", id: "MU_MOD", label: "Music
Cycle", tip: "Cycles through the music modes", code: 0x5c29, masked: false },
        Kc { group: "quantum", id: "HPT_ON", label: "Haptic
On", tip: "Turn haptic feedback on", code: 0x5ce6, masked: false },
        Kc { group: "quantum", id: "HPT_OFF", label: "Haptic
Off", tip: "Turn haptic feedback off", code: 0x5ce7, masked: false },
        Kc { group: "quantum", id: "HPT_TOG", label: "Haptic
Toggle", tip: "Toggle haptic feedback on/off", code: 0x5ce8, masked: false },
        Kc { group: "quantum", id: "HPT_RST", label: "Haptic
Reset", tip: "Reset haptic feedback config to default", code: 0x5ce9, masked: false },
        Kc { group: "quantum", id: "HPT_FBK", label: "Haptic
Feed
back", tip: "Toggle feedback to occur on keypress, release or both", code: 0x5cea, masked: false },
        Kc { group: "quantum", id: "HPT_BUZ", label: "Haptic
Buzz", tip: "Toggle solenoid buzz on/off", code: 0x5ceb, masked: false },
        Kc { group: "quantum", id: "HPT_MODI", label: "Haptic
Next", tip: "Go to next DRV2605L waveform", code: 0x5cec, masked: false },
        Kc { group: "quantum", id: "HPT_MODD", label: "Haptic
Prev", tip: "Go to previous DRV2605L waveform", code: 0x5ced, masked: false },
        Kc { group: "quantum", id: "HPT_CONT", label: "Haptic
Cont.", tip: "Toggle continuous haptic mode on/off", code: 0x5cee, masked: false },
        Kc { group: "quantum", id: "HPT_CONI", label: "Haptic
+", tip: "Increase DRV2605L continous haptic strength", code: 0x5cef, masked: false },
        Kc { group: "quantum", id: "HPT_COND", label: "Haptic
-", tip: "Decrease DRV2605L continous haptic strength", code: 0x5cf0, masked: false },
        Kc { group: "quantum", id: "HPT_DWLI", label: "Haptic
Dwell+", tip: "Increase Solenoid dwell time", code: 0x5cf1, masked: false },
        Kc { group: "quantum", id: "HPT_DWLD", label: "Haptic
Dwell-", tip: "Decrease Solenoid dwell time", code: 0x5cf2, masked: false },
        Kc { group: "quantum", id: "KC_ASDN", label: "Auto-
shift
Down", tip: "Lower the Auto Shift timeout variable (down)", code: 0x5c18, masked: false },
        Kc { group: "quantum", id: "KC_ASUP", label: "Auto-
shift
Up", tip: "Raise the Auto Shift timeout variable (up)", code: 0x5c17, masked: false },
        Kc { group: "quantum", id: "KC_ASRP", label: "Auto-
shift
Report", tip: "Report your current Auto Shift timeout value", code: 0x5c19, masked: false },
        Kc { group: "quantum", id: "KC_ASON", label: "Auto-
shift
On", tip: "Turns on the Auto Shift Function", code: 0x5c1b, masked: false },
        Kc { group: "quantum", id: "KC_ASOFF", label: "Auto-
shift
Off", tip: "Turns off the Auto Shift Function", code: 0x5c1c, masked: false },
        Kc { group: "quantum", id: "KC_ASTG", label: "Auto-
shift
Toggle", tip: "Toggles the state of the Auto Shift feature", code: 0x5c1a, masked: false },
        Kc { group: "quantum", id: "CMB_ON", label: "Combo
On", tip: "Turns on Combo feature", code: 0x5cf7, masked: false },
        Kc { group: "quantum", id: "CMB_OFF", label: "Combo
Off", tip: "Turns off Combo feature", code: 0x5cf8, masked: false },
        Kc { group: "quantum", id: "CMB_TOG", label: "Combo
Toggle", tip: "Toggles Combo feature on and off", code: 0x5cf9, masked: false },
        Kc { group: "quantum", id: "QK_CAPS_WORD_TOGGLE", label: "Caps
Word", tip: "Capitalizes until end of current word", code: 0x999e, masked: false },
        Kc { group: "backlight", id: "BL_TOGG", label: "BL
Toggle", tip: "Turn the backlight on or off", code: 0x5cbf, masked: false },
        Kc { group: "backlight", id: "BL_STEP", label: "BL
Cycle", tip: "Cycle through backlight levels", code: 0x5cc0, masked: false },
        Kc { group: "backlight", id: "BL_BRTG", label: "BL
Breath", tip: "Toggle backlight breathing", code: 0x5cc1, masked: false },
        Kc { group: "backlight", id: "BL_ON", label: "BL On", tip: "Set the backlight to max brightness", code: 0x5cbb, masked: false },
        Kc { group: "backlight", id: "BL_OFF", label: "BL Off", tip: "Turn the backlight off", code: 0x5cbc, masked: false },
        Kc { group: "backlight", id: "BL_INC", label: "BL +", tip: "Increase the backlight level", code: 0x5cbe, masked: false },
        Kc { group: "backlight", id: "BL_DEC", label: "BL - ", tip: "Decrease the backlight level", code: 0x5cbd, masked: false },
        Kc { group: "backlight", id: "RGB_TOG", label: "RGB
Toggle", tip: "Toggle RGB lighting on or off", code: 0x5cc2, masked: false },
        Kc { group: "backlight", id: "RGB_MOD", label: "RGB
Mode +", tip: "Next RGB mode", code: 0x5cc3, masked: false },
        Kc { group: "backlight", id: "RGB_RMOD", label: "RGB
Mode -", tip: "Previous RGB mode", code: 0x5cc4, masked: false },
        Kc { group: "backlight", id: "RGB_HUI", label: "Hue +", tip: "Increase hue", code: 0x5cc5, masked: false },
        Kc { group: "backlight", id: "RGB_HUD", label: "Hue -", tip: "Decrease hue", code: 0x5cc6, masked: false },
        Kc { group: "backlight", id: "RGB_SAI", label: "Sat +", tip: "Increase saturation", code: 0x5cc7, masked: false },
        Kc { group: "backlight", id: "RGB_SAD", label: "Sat -", tip: "Decrease saturation", code: 0x5cc8, masked: false },
        Kc { group: "backlight", id: "RGB_VAI", label: "Bright +", tip: "Increase value", code: 0x5cc9, masked: false },
        Kc { group: "backlight", id: "RGB_VAD", label: "Bright -", tip: "Decrease value", code: 0x5cca, masked: false },
        Kc { group: "backlight", id: "RGB_SPI", label: "Effect +", tip: "Increase RGB effect speed", code: 0x5ccb, masked: false },
        Kc { group: "backlight", id: "RGB_SPD", label: "Effect -", tip: "Decrease RGB effect speed", code: 0x5ccc, masked: false },
        Kc { group: "backlight", id: "RGB_M_P", label: "RGB
Mode P", tip: "RGB Mode: Plain", code: 0x5ccd, masked: false },
        Kc { group: "backlight", id: "RGB_M_B", label: "RGB
Mode B", tip: "RGB Mode: Breathe", code: 0x5cce, masked: false },
        Kc { group: "backlight", id: "RGB_M_R", label: "RGB
Mode R", tip: "RGB Mode: Rainbow", code: 0x5ccf, masked: false },
        Kc { group: "backlight", id: "RGB_M_SW", label: "RGB
Mode SW", tip: "RGB Mode: Swirl", code: 0x5cd0, masked: false },
        Kc { group: "backlight", id: "RGB_M_SN", label: "RGB
Mode SN", tip: "RGB Mode: Snake", code: 0x5cd1, masked: false },
        Kc { group: "backlight", id: "RGB_M_K", label: "RGB
Mode K", tip: "RGB Mode: Knight Rider", code: 0x5cd2, masked: false },
        Kc { group: "backlight", id: "RGB_M_X", label: "RGB
Mode X", tip: "RGB Mode: Christmas", code: 0x5cd3, masked: false },
        Kc { group: "backlight", id: "RGB_M_G", label: "RGB
Mode G", tip: "RGB Mode: Gradient", code: 0x5cd4, masked: false },
        Kc { group: "backlight", id: "RGB_M_T", label: "RGB
Mode T", tip: "RGB Mode: Test", code: 0x5cd5, masked: false },
        Kc { group: "backlight", id: "RM_ON", label: "RGBM
On", tip: "Turn on RGB Matrix", code: 0x9990, masked: false },
        Kc { group: "backlight", id: "RM_OFF", label: "RGBM
Off", tip: "Turn off RGB Matrix", code: 0x9991, masked: false },
        Kc { group: "backlight", id: "RM_TOGG", label: "RGBM
Togg", tip: "Toggle RGB Matrix on or off", code: 0x9992, masked: false },
        Kc { group: "backlight", id: "RM_NEXT", label: "RGBM
Next", tip: "Cycle through animations", code: 0x9993, masked: false },
        Kc { group: "backlight", id: "RM_PREV", label: "RGBM
Prev", tip: "Cycle through animations in reverse", code: 0x9994, masked: false },
        Kc { group: "backlight", id: "RM_HUEU", label: "RGBM
Hue +", tip: "Cycle through hue", code: 0x9995, masked: false },
        Kc { group: "backlight", id: "RM_HUED", label: "RGBM
Hue -", tip: "Cycle through hue in reverse", code: 0x9996, masked: false },
        Kc { group: "backlight", id: "RM_SATU", label: "RGBM
Sat +", tip: "Increase the saturation", code: 0x9997, masked: false },
        Kc { group: "backlight", id: "RM_SATD", label: "RGBM
Sat -", tip: "Decrease the saturation", code: 0x9998, masked: false },
        Kc { group: "backlight", id: "RM_VALU", label: "RGBM
Bright +", tip: "Increase the brightness level", code: 0x9999, masked: false },
        Kc { group: "backlight", id: "RM_VALD", label: "RGBM
Bright -", tip: "Decrease the brightness level", code: 0x999a, masked: false },
        Kc { group: "backlight", id: "RM_SPDU", label: "RGBM
Speed +", tip: "Increase the animation speed", code: 0x999b, masked: false },
        Kc { group: "backlight", id: "RM_SPDD", label: "RGBM
Speed -", tip: "Decrease the animation speed", code: 0x999c, masked: false },
        Kc { group: "media", id: "KC_F13", label: "F13", tip: "", code: 0x0068, masked: false },
        Kc { group: "media", id: "KC_F14", label: "F14", tip: "", code: 0x0069, masked: false },
        Kc { group: "media", id: "KC_F15", label: "F15", tip: "", code: 0x006a, masked: false },
        Kc { group: "media", id: "KC_F16", label: "F16", tip: "", code: 0x006b, masked: false },
        Kc { group: "media", id: "KC_F17", label: "F17", tip: "", code: 0x006c, masked: false },
        Kc { group: "media", id: "KC_F18", label: "F18", tip: "", code: 0x006d, masked: false },
        Kc { group: "media", id: "KC_F19", label: "F19", tip: "", code: 0x006e, masked: false },
        Kc { group: "media", id: "KC_F20", label: "F20", tip: "", code: 0x006f, masked: false },
        Kc { group: "media", id: "KC_F21", label: "F21", tip: "", code: 0x0070, masked: false },
        Kc { group: "media", id: "KC_F22", label: "F22", tip: "", code: 0x0071, masked: false },
        Kc { group: "media", id: "KC_F23", label: "F23", tip: "", code: 0x0072, masked: false },
        Kc { group: "media", id: "KC_F24", label: "F24", tip: "", code: 0x0073, masked: false },
        Kc { group: "media", id: "KC_PWR", label: "Power", tip: "System Power Down", code: 0x00a5, masked: false },
        Kc { group: "media", id: "KC_SLEP", label: "Sleep", tip: "System Sleep", code: 0x00a6, masked: false },
        Kc { group: "media", id: "KC_WAKE", label: "Wake", tip: "System Wake", code: 0x00a7, masked: false },
        Kc { group: "media", id: "KC_EXEC", label: "Exec", tip: "Execute", code: 0x0074, masked: false },
        Kc { group: "media", id: "KC_HELP", label: "Help", tip: "", code: 0x0075, masked: false },
        Kc { group: "media", id: "KC_SLCT", label: "Select", tip: "", code: 0x0077, masked: false },
        Kc { group: "media", id: "KC_STOP", label: "Stop", tip: "", code: 0x0078, masked: false },
        Kc { group: "media", id: "KC_AGIN", label: "Again", tip: "", code: 0x0079, masked: false },
        Kc { group: "media", id: "KC_UNDO", label: "Undo", tip: "", code: 0x007a, masked: false },
        Kc { group: "media", id: "KC_CUT", label: "Cut", tip: "", code: 0x007b, masked: false },
        Kc { group: "media", id: "KC_COPY", label: "Copy", tip: "", code: 0x007c, masked: false },
        Kc { group: "media", id: "KC_PSTE", label: "Paste", tip: "", code: 0x007d, masked: false },
        Kc { group: "media", id: "KC_FIND", label: "Find", tip: "", code: 0x007e, masked: false },
        Kc { group: "media", id: "KC_CALC", label: "Calc", tip: "Launch Calculator (Windows)", code: 0x00b2, masked: false },
        Kc { group: "media", id: "KC_MAIL", label: "Mail", tip: "Launch Mail (Windows)", code: 0x00b1, masked: false },
        Kc { group: "media", id: "KC_MSEL", label: "Media
Player", tip: "Launch Media Player (Windows)", code: 0x00af, masked: false },
        Kc { group: "media", id: "KC_MYCM", label: "My
PC", tip: "Launch My Computer (Windows)", code: 0x00b3, masked: false },
        Kc { group: "media", id: "KC_WSCH", label: "Browser
Search", tip: "Browser Search (Windows)", code: 0x00b4, masked: false },
        Kc { group: "media", id: "KC_WHOM", label: "Browser
Home", tip: "Browser Home (Windows)", code: 0x00b5, masked: false },
        Kc { group: "media", id: "KC_WBAK", label: "Browser
Back", tip: "Browser Back (Windows)", code: 0x00b6, masked: false },
        Kc { group: "media", id: "KC_WFWD", label: "Browser
Forward", tip: "Browser Forward (Windows)", code: 0x00b7, masked: false },
        Kc { group: "media", id: "KC_WSTP", label: "Browser
Stop", tip: "Browser Stop (Windows)", code: 0x00b8, masked: false },
        Kc { group: "media", id: "KC_WREF", label: "Browser
Refresh", tip: "Browser Refresh (Windows)", code: 0x00b9, masked: false },
        Kc { group: "media", id: "KC_WFAV", label: "Browser
Fav.", tip: "Browser Favorites (Windows)", code: 0x00ba, masked: false },
        Kc { group: "media", id: "KC_BRIU", label: "Bright.
Up", tip: "Increase the brightness of screen (Laptop)", code: 0x00bd, masked: false },
        Kc { group: "media", id: "KC_BRID", label: "Bright.
Down", tip: "Decrease the brightness of screen (Laptop)", code: 0x00be, masked: false },
        Kc { group: "media", id: "KC_MPRV", label: "Media
Prev", tip: "Previous Track", code: 0x00ac, masked: false },
        Kc { group: "media", id: "KC_MNXT", label: "Media
Next", tip: "Next Track", code: 0x00ab, masked: false },
        Kc { group: "media", id: "KC_MUTE", label: "Mute", tip: "Mute Audio", code: 0x00a8, masked: false },
        Kc { group: "media", id: "KC_VOLD", label: "Vol -", tip: "Volume Down", code: 0x00aa, masked: false },
        Kc { group: "media", id: "KC_VOLU", label: "Vol +", tip: "Volume Up", code: 0x00a9, masked: false },
        Kc { group: "media", id: "KC__VOLDOWN", label: "Vol -
Alt", tip: "Volume Down Alternate", code: 0x0081, masked: false },
        Kc { group: "media", id: "KC__VOLUP", label: "Vol +
Alt", tip: "Volume Up Alternate", code: 0x0080, masked: false },
        Kc { group: "media", id: "KC_MSTP", label: "Media
Stop", tip: "", code: 0x00ad, masked: false },
        Kc { group: "media", id: "KC_MPLY", label: "Media
Play", tip: "Play/Pause", code: 0x00ae, masked: false },
        Kc { group: "media", id: "KC_MRWD", label: "Prev
Track
(macOS)", tip: "Previous Track / Rewind (macOS)", code: 0x00bc, masked: false },
        Kc { group: "media", id: "KC_MFFD", label: "Next
Track
(macOS)", tip: "Next Track / Fast Forward (macOS)", code: 0x00bb, masked: false },
        Kc { group: "media", id: "KC_EJCT", label: "Eject", tip: "Eject (macOS)", code: 0x00b0, masked: false },
        Kc { group: "media", id: "KC_MS_U", label: "Mouse
Up", tip: "Mouse Cursor Up", code: 0x00f0, masked: false },
        Kc { group: "media", id: "KC_MS_D", label: "Mouse
Down", tip: "Mouse Cursor Down", code: 0x00f1, masked: false },
        Kc { group: "media", id: "KC_MS_L", label: "Mouse
Left", tip: "Mouse Cursor Left", code: 0x00f2, masked: false },
        Kc { group: "media", id: "KC_MS_R", label: "Mouse
Right", tip: "Mouse Cursor Right", code: 0x00f3, masked: false },
        Kc { group: "media", id: "KC_BTN1", label: "Mouse
1", tip: "Mouse Button 1", code: 0x00f4, masked: false },
        Kc { group: "media", id: "KC_BTN2", label: "Mouse
2", tip: "Mouse Button 2", code: 0x00f5, masked: false },
        Kc { group: "media", id: "KC_BTN3", label: "Mouse
3", tip: "Mouse Button 3", code: 0x00f6, masked: false },
        Kc { group: "media", id: "KC_BTN4", label: "Mouse
4", tip: "Mouse Button 4", code: 0x00f7, masked: false },
        Kc { group: "media", id: "KC_BTN5", label: "Mouse
5", tip: "Mouse Button 5", code: 0x00f8, masked: false },
        Kc { group: "media", id: "KC_WH_U", label: "Mouse
Wheel
Up", tip: "", code: 0x00f9, masked: false },
        Kc { group: "media", id: "KC_WH_D", label: "Mouse
Wheel
Down", tip: "", code: 0x00fa, masked: false },
        Kc { group: "media", id: "KC_WH_L", label: "Mouse
Wheel
Left", tip: "", code: 0x00fb, masked: false },
        Kc { group: "media", id: "KC_WH_R", label: "Mouse
Wheel
Right", tip: "", code: 0x00fc, masked: false },
        Kc { group: "media", id: "KC_ACL0", label: "Mouse
Accel
0", tip: "Set mouse acceleration to 0", code: 0x00fd, masked: false },
        Kc { group: "media", id: "KC_ACL1", label: "Mouse
Accel
1", tip: "Set mouse acceleration to 1", code: 0x00fe, masked: false },
        Kc { group: "media", id: "KC_ACL2", label: "Mouse
Accel
2", tip: "Set mouse acceleration to 2", code: 0x00ff, masked: false },
        Kc { group: "media", id: "KC_LCAP", label: "Locking
Caps", tip: "Locking Caps Lock", code: 0x0082, masked: false },
        Kc { group: "media", id: "KC_LNUM", label: "Locking
Num", tip: "Locking Num Lock", code: 0x0083, masked: false },
        Kc { group: "media", id: "KC_LSCR", label: "Locking
Scroll", tip: "Locking Scroll Lock", code: 0x0084, masked: false },
        Kc { group: "midi_basic", id: "MI_C", label: "ᴹᴵᴰᴵ
C", tip: "Midi send note C", code: 0x5c2f, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs", label: "ᴹᴵᴰᴵ
C#/Dᵇ", tip: "Midi send note C#/Dᵇ", code: 0x5c30, masked: false },
        Kc { group: "midi_basic", id: "MI_D", label: "ᴹᴵᴰᴵ
D", tip: "Midi send note D", code: 0x5c31, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds", label: "ᴹᴵᴰᴵ
D#/Eᵇ", tip: "Midi send note D#/Eᵇ", code: 0x5c32, masked: false },
        Kc { group: "midi_basic", id: "MI_E", label: "ᴹᴵᴰᴵ
E", tip: "Midi send note E", code: 0x5c33, masked: false },
        Kc { group: "midi_basic", id: "MI_F", label: "ᴹᴵᴰᴵ
F", tip: "Midi send note F", code: 0x5c34, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs", label: "ᴹᴵᴰᴵ
F#/Gᵇ", tip: "Midi send note F#/Gᵇ", code: 0x5c35, masked: false },
        Kc { group: "midi_basic", id: "MI_G", label: "ᴹᴵᴰᴵ
G", tip: "Midi send note G", code: 0x5c36, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs", label: "ᴹᴵᴰᴵ
G#/Aᵇ", tip: "Midi send note G#/Aᵇ", code: 0x5c37, masked: false },
        Kc { group: "midi_basic", id: "MI_A", label: "ᴹᴵᴰᴵ
A", tip: "Midi send note A", code: 0x5c38, masked: false },
        Kc { group: "midi_basic", id: "MI_As", label: "ᴹᴵᴰᴵ
A#/Bᵇ", tip: "Midi send note A#/Bᵇ", code: 0x5c39, masked: false },
        Kc { group: "midi_basic", id: "MI_B", label: "ᴹᴵᴰᴵ
B", tip: "Midi send note B", code: 0x5c3a, masked: false },
        Kc { group: "midi_basic", id: "MI_C_1", label: "ᴹᴵᴰᴵ
C₁", tip: "Midi send note C₁", code: 0x5c3b, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_1", label: "ᴹᴵᴰᴵ
C#₁/Dᵇ₁", tip: "Midi send note C#₁/Dᵇ₁", code: 0x5c3c, masked: false },
        Kc { group: "midi_basic", id: "MI_D_1", label: "ᴹᴵᴰᴵ
D₁", tip: "Midi send note D₁", code: 0x5c3d, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_1", label: "ᴹᴵᴰᴵ
D#₁/Eᵇ₁", tip: "Midi send note D#₁/Eᵇ₁", code: 0x5c3e, masked: false },
        Kc { group: "midi_basic", id: "MI_E_1", label: "ᴹᴵᴰᴵ
E₁", tip: "Midi send note E₁", code: 0x5c3f, masked: false },
        Kc { group: "midi_basic", id: "MI_F_1", label: "ᴹᴵᴰᴵ
F₁", tip: "Midi send note F₁", code: 0x5c40, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_1", label: "ᴹᴵᴰᴵ
F#₁/Gᵇ₁", tip: "Midi send note F#₁/Gᵇ₁", code: 0x5c41, masked: false },
        Kc { group: "midi_basic", id: "MI_G_1", label: "ᴹᴵᴰᴵ
G₁", tip: "Midi send note G₁", code: 0x5c42, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_1", label: "ᴹᴵᴰᴵ
G#₁/Aᵇ₁", tip: "Midi send note G#₁/Aᵇ₁", code: 0x5c43, masked: false },
        Kc { group: "midi_basic", id: "MI_A_1", label: "ᴹᴵᴰᴵ
A₁", tip: "Midi send note A₁", code: 0x5c44, masked: false },
        Kc { group: "midi_basic", id: "MI_As_1", label: "ᴹᴵᴰᴵ
A#₁/Bᵇ₁", tip: "Midi send note A#₁/Bᵇ₁", code: 0x5c45, masked: false },
        Kc { group: "midi_basic", id: "MI_B_1", label: "ᴹᴵᴰᴵ
B₁", tip: "Midi send note B₁", code: 0x5c46, masked: false },
        Kc { group: "midi_basic", id: "MI_C_2", label: "ᴹᴵᴰᴵ
C₂", tip: "Midi send note C₂", code: 0x5c47, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_2", label: "ᴹᴵᴰᴵ
C#₂/Dᵇ₂", tip: "Midi send note C#₂/Dᵇ₂", code: 0x5c48, masked: false },
        Kc { group: "midi_basic", id: "MI_D_2", label: "ᴹᴵᴰᴵ
D₂", tip: "Midi send note D₂", code: 0x5c49, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_2", label: "ᴹᴵᴰᴵ
D#₂/Eᵇ₂", tip: "Midi send note D#₂/Eᵇ₂", code: 0x5c4a, masked: false },
        Kc { group: "midi_basic", id: "MI_E_2", label: "ᴹᴵᴰᴵ
E₂", tip: "Midi send note E₂", code: 0x5c4b, masked: false },
        Kc { group: "midi_basic", id: "MI_F_2", label: "ᴹᴵᴰᴵ
F₂", tip: "Midi send note F₂", code: 0x5c4c, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_2", label: "ᴹᴵᴰᴵ
F#₂/Gᵇ₂", tip: "Midi send note F#₂/Gᵇ₂", code: 0x5c4d, masked: false },
        Kc { group: "midi_basic", id: "MI_G_2", label: "ᴹᴵᴰᴵ
G₂", tip: "Midi send note G₂", code: 0x5c4e, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_2", label: "ᴹᴵᴰᴵ
G#₂/Aᵇ₂", tip: "Midi send note G#₂/Aᵇ₂", code: 0x5c4f, masked: false },
        Kc { group: "midi_basic", id: "MI_A_2", label: "ᴹᴵᴰᴵ
A₂", tip: "Midi send note A₂", code: 0x5c50, masked: false },
        Kc { group: "midi_basic", id: "MI_As_2", label: "ᴹᴵᴰᴵ
A#₂/Bᵇ₂", tip: "Midi send note A#₂/Bᵇ₂", code: 0x5c51, masked: false },
        Kc { group: "midi_basic", id: "MI_B_2", label: "ᴹᴵᴰᴵ
B₂", tip: "Midi send note B₂", code: 0x5c52, masked: false },
        Kc { group: "midi_basic", id: "MI_C_3", label: "ᴹᴵᴰᴵ
C₃", tip: "Midi send note C₃", code: 0x5c53, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_3", label: "ᴹᴵᴰᴵ
C#₃/Dᵇ₃", tip: "Midi send note C#₃/Dᵇ₃", code: 0x5c54, masked: false },
        Kc { group: "midi_basic", id: "MI_D_3", label: "ᴹᴵᴰᴵ
D₃", tip: "Midi send note D₃", code: 0x5c55, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_3", label: "ᴹᴵᴰᴵ
D#₃/Eᵇ₃", tip: "Midi send note D#₃/Eᵇ₃", code: 0x5c56, masked: false },
        Kc { group: "midi_basic", id: "MI_E_3", label: "ᴹᴵᴰᴵ
E₃", tip: "Midi send note E₃", code: 0x5c57, masked: false },
        Kc { group: "midi_basic", id: "MI_F_3", label: "ᴹᴵᴰᴵ
F₃", tip: "Midi send note F₃", code: 0x5c58, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_3", label: "ᴹᴵᴰᴵ
F#₃/Gᵇ₃", tip: "Midi send note F#₃/Gᵇ₃", code: 0x5c59, masked: false },
        Kc { group: "midi_basic", id: "MI_G_3", label: "ᴹᴵᴰᴵ
G₃", tip: "Midi send note G₃", code: 0x5c5a, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_3", label: "ᴹᴵᴰᴵ
G#₃/Aᵇ₃", tip: "Midi send note G#₃/Aᵇ₃", code: 0x5c5b, masked: false },
        Kc { group: "midi_basic", id: "MI_A_3", label: "ᴹᴵᴰᴵ
A₃", tip: "Midi send note A₃", code: 0x5c5c, masked: false },
        Kc { group: "midi_basic", id: "MI_As_3", label: "ᴹᴵᴰᴵ
A#₃/Bᵇ₃", tip: "Midi send note A#₃/Bᵇ₃", code: 0x5c5d, masked: false },
        Kc { group: "midi_basic", id: "MI_B_3", label: "ᴹᴵᴰᴵ
B₃", tip: "Midi send note B₃", code: 0x5c5e, masked: false },
        Kc { group: "midi_basic", id: "MI_C_4", label: "ᴹᴵᴰᴵ
C₄", tip: "Midi send note C₄", code: 0x5c5f, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_4", label: "ᴹᴵᴰᴵ
C#₄/Dᵇ₄", tip: "Midi send note C#₄/Dᵇ₄", code: 0x5c60, masked: false },
        Kc { group: "midi_basic", id: "MI_D_4", label: "ᴹᴵᴰᴵ
D₄", tip: "Midi send note D₄", code: 0x5c61, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_4", label: "ᴹᴵᴰᴵ
D#₄/Eᵇ₄", tip: "Midi send note D#₄/Eᵇ₄", code: 0x5c62, masked: false },
        Kc { group: "midi_basic", id: "MI_E_4", label: "ᴹᴵᴰᴵ
E₄", tip: "Midi send note E₄", code: 0x5c63, masked: false },
        Kc { group: "midi_basic", id: "MI_F_4", label: "ᴹᴵᴰᴵ
F₄", tip: "Midi send note F₄", code: 0x5c64, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_4", label: "ᴹᴵᴰᴵ
F#₄/Gᵇ₄", tip: "Midi send note F#₄/Gᵇ₄", code: 0x5c65, masked: false },
        Kc { group: "midi_basic", id: "MI_G_4", label: "ᴹᴵᴰᴵ
G₄", tip: "Midi send note G₄", code: 0x5c66, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_4", label: "ᴹᴵᴰᴵ
G#₄/Aᵇ₄", tip: "Midi send note G#₄/Aᵇ₄", code: 0x5c67, masked: false },
        Kc { group: "midi_basic", id: "MI_A_4", label: "ᴹᴵᴰᴵ
A₄", tip: "Midi send note A₄", code: 0x5c68, masked: false },
        Kc { group: "midi_basic", id: "MI_As_4", label: "ᴹᴵᴰᴵ
A#₄/Bᵇ₄", tip: "Midi send note A#₄/Bᵇ₄", code: 0x5c69, masked: false },
        Kc { group: "midi_basic", id: "MI_B_4", label: "ᴹᴵᴰᴵ
B₄", tip: "Midi send note B₄", code: 0x5c6a, masked: false },
        Kc { group: "midi_basic", id: "MI_C_5", label: "ᴹᴵᴰᴵ
C₅", tip: "Midi send note C₅", code: 0x5c6b, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_5", label: "ᴹᴵᴰᴵ
C#₅/Dᵇ₅", tip: "Midi send note C#₅/Dᵇ₅", code: 0x5c6c, masked: false },
        Kc { group: "midi_basic", id: "MI_D_5", label: "ᴹᴵᴰᴵ
D₅", tip: "Midi send note D₅", code: 0x5c6d, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_5", label: "ᴹᴵᴰᴵ
D#₅/Eᵇ₅", tip: "Midi send note D#₅/Eᵇ₅", code: 0x5c6e, masked: false },
        Kc { group: "midi_basic", id: "MI_E_5", label: "ᴹᴵᴰᴵ
E₅", tip: "Midi send note E₅", code: 0x5c6f, masked: false },
        Kc { group: "midi_basic", id: "MI_F_5", label: "ᴹᴵᴰᴵ
F₅", tip: "Midi send note F₅", code: 0x5c70, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_5", label: "ᴹᴵᴰᴵ
F#₅/Gᵇ₅", tip: "Midi send note F#₅/Gᵇ₅", code: 0x5c71, masked: false },
        Kc { group: "midi_basic", id: "MI_G_5", label: "ᴹᴵᴰᴵ
G₅", tip: "Midi send note G₅", code: 0x5c72, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_5", label: "ᴹᴵᴰᴵ
G#₅/Aᵇ₅", tip: "Midi send note G#₅/Aᵇ₅", code: 0x5c73, masked: false },
        Kc { group: "midi_basic", id: "MI_A_5", label: "ᴹᴵᴰᴵ
A₅", tip: "Midi send note A₅", code: 0x5c74, masked: false },
        Kc { group: "midi_basic", id: "MI_As_5", label: "ᴹᴵᴰᴵ
A#₅/Bᵇ₅", tip: "Midi send note A#₅/Bᵇ₅", code: 0x5c75, masked: false },
        Kc { group: "midi_basic", id: "MI_B_5", label: "ᴹᴵᴰᴵ
B₅", tip: "Midi send note B₅", code: 0x5c76, masked: false },
        Kc { group: "midi_basic", id: "MI_ALLOFF", label: "ᴹᴵᴰᴵ
Notesᵒᶠᶠ", tip: "Midi send all notes OFF", code: 0x5cb0, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_N2", label: "ᴹᴵᴰᴵ
Oct₋₂", tip: "Midi set octave to -2", code: 0x5c77, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_N1", label: "ᴹᴵᴰᴵ
Oct₋₁", tip: "Midi set octave to -1", code: 0x5c78, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_0", label: "ᴹᴵᴰᴵ
Oct₀", tip: "Midi set octave to 0", code: 0x5c79, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_1", label: "ᴹᴵᴰᴵ
Oct₊₁", tip: "Midi set octave to 1", code: 0x5c7a, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_2", label: "ᴹᴵᴰᴵ
Oct₊₂", tip: "Midi set octave to 2", code: 0x5c7b, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_3", label: "ᴹᴵᴰᴵ
Oct₊₃", tip: "Midi set octave to 3", code: 0x5c7c, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_4", label: "ᴹᴵᴰᴵ
Oct₊₄", tip: "Midi set octave to 4", code: 0x5c7d, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_5", label: "ᴹᴵᴰᴵ
Oct₊₅", tip: "Midi set octave to 5", code: 0x5c7e, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_6", label: "ᴹᴵᴰᴵ
Oct₊₆", tip: "Midi set octave to 6", code: 0x5c7f, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_7", label: "ᴹᴵᴰᴵ
Oct₊₇", tip: "Midi set octave to 7", code: 0x5c80, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCTD", label: "ᴹᴵᴰᴵ
Octᴰᴺ", tip: "Midi move down an octave", code: 0x5c81, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCTU", label: "ᴹᴵᴰᴵ
Octᵁᴾ", tip: "Midi move up an octave", code: 0x5c82, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N6", label: "ᴹᴵᴰᴵ
Trans₋₆", tip: "Midi set transposition to -4 semitones", code: 0x5c83, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N5", label: "ᴹᴵᴰᴵ
Trans₋₅", tip: "Midi set transposition to -5 semitones", code: 0x5c84, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N4", label: "ᴹᴵᴰᴵ
Trans₋₄", tip: "Midi set transposition to -4 semitones", code: 0x5c85, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N3", label: "ᴹᴵᴰᴵ
Trans₋₃", tip: "Midi set transposition to -3 semitones", code: 0x5c86, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N2", label: "ᴹᴵᴰᴵ
Trans₋₂", tip: "Midi set transposition to -2 semitones", code: 0x5c87, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N1", label: "ᴹᴵᴰᴵ
Trans₋₁", tip: "Midi set transposition to -1 semitones", code: 0x5c88, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_0", label: "ᴹᴵᴰᴵ
Trans₀", tip: "Midi set no transposition", code: 0x5c89, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_1", label: "ᴹᴵᴰᴵ
Trans₊₁", tip: "Midi set transposition to +1 semitones", code: 0x5c8a, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_2", label: "ᴹᴵᴰᴵ
Trans₊₂", tip: "Midi set transposition to +2 semitones", code: 0x5c8b, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_3", label: "ᴹᴵᴰᴵ
Trans₊₃", tip: "Midi set transposition to +3 semitones", code: 0x5c8c, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_4", label: "ᴹᴵᴰᴵ
Trans₊₄", tip: "Midi set transposition to +4 semitones", code: 0x5c8d, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_5", label: "ᴹᴵᴰᴵ
Trans₊₅", tip: "Midi set transposition to +5 semitones", code: 0x5c8e, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_6", label: "ᴹᴵᴰᴵ
Trans₊₆", tip: "Midi set transposition to +6 semitones", code: 0x5c8f, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNSD", label: "ᴹᴵᴰᴵ
Transᴰᴺ", tip: "Midi decrease transposition", code: 0x5c90, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNSU", label: "ᴹᴵᴰᴵ
Transᵁᴾ", tip: "Midi increase transposition", code: 0x5c91, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_1", label: "ᴹᴵᴰᴵ
Vel₁", tip: "Midi set velocity to 0", code: 0x5c92, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_2", label: "ᴹᴵᴰᴵ
Vel₂", tip: "Midi set velocity to 25", code: 0x5c93, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_3", label: "ᴹᴵᴰᴵ
Vel₃", tip: "Midi set velocity to 38", code: 0x5c94, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_4", label: "ᴹᴵᴰᴵ
Vel₄", tip: "Midi set velocity to 51", code: 0x5c95, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_5", label: "ᴹᴵᴰᴵ
Vel₅", tip: "Midi set velocity to 64", code: 0x5c96, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_6", label: "ᴹᴵᴰᴵ
Vel₆", tip: "Midi set velocity to 76", code: 0x5c97, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_7", label: "ᴹᴵᴰᴵ
Vel₇", tip: "Midi set velocity to 89", code: 0x5c98, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_8", label: "ᴹᴵᴰᴵ
Vel₈", tip: "Midi set velocity to 102", code: 0x5c99, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_9", label: "ᴹᴵᴰᴵ
Vel₉", tip: "Midi set velocity to 114", code: 0x5c9a, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_10", label: "ᴹᴵᴰᴵ
Vel₁₀", tip: "Midi set velocity to 127", code: 0x5c9b, masked: false },
        Kc { group: "midi_advanced", id: "MI_VELD", label: "ᴹᴵᴰᴵ
Velᴰᴺ", tip: "Midi decrease velocity", code: 0x5c9c, masked: false },
        Kc { group: "midi_advanced", id: "MI_VELU", label: "ᴹᴵᴰᴵ
Velᵁᴾ", tip: "Midi increase velocity", code: 0x5c9d, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH1", label: "ᴹᴵᴰᴵ
CH₁", tip: "Midi set channel to 1", code: 0x5c9e, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH2", label: "ᴹᴵᴰᴵ
CH₂", tip: "Midi set channel to 2", code: 0x5c9f, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH3", label: "ᴹᴵᴰᴵ
CH₃", tip: "Midi set channel to 3", code: 0x5ca0, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH4", label: "ᴹᴵᴰᴵ
CH₄", tip: "Midi set channel to 4", code: 0x5ca1, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH5", label: "ᴹᴵᴰᴵ
CH₅", tip: "Midi set channel to 5", code: 0x5ca2, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH6", label: "ᴹᴵᴰᴵ
CH₆", tip: "Midi set channel to 6", code: 0x5ca3, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH7", label: "ᴹᴵᴰᴵ
CH₇", tip: "Midi set channel to 7", code: 0x5ca4, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH8", label: "ᴹᴵᴰᴵ
CH₈", tip: "Midi set channel to 8", code: 0x5ca5, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH9", label: "ᴹᴵᴰᴵ
CH₉", tip: "Midi set channel to 9", code: 0x5ca6, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH10", label: "ᴹᴵᴰᴵ
CH₁₀", tip: "Midi set channel to 10", code: 0x5ca7, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH11", label: "ᴹᴵᴰᴵ
CH₁₁", tip: "Midi set channel to 11", code: 0x5ca8, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH12", label: "ᴹᴵᴰᴵ
CH₁₂", tip: "Midi set channel to 12", code: 0x5ca9, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH13", label: "ᴹᴵᴰᴵ
CH₁₃", tip: "Midi set channel to 13", code: 0x5caa, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH14", label: "ᴹᴵᴰᴵ
CH₁₄", tip: "Midi set channel to 14", code: 0x5cab, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH15", label: "ᴹᴵᴰᴵ
CH₁₅", tip: "Midi set channel to 15", code: 0x5cac, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH16", label: "ᴹᴵᴰᴵ
CH₁₆", tip: "Midi set channel to 16", code: 0x5cad, masked: false },
        Kc { group: "midi_advanced", id: "MI_CHD", label: "ᴹᴵᴰᴵ
CHᴰᴺ", tip: "Midi decrease channel", code: 0x5cae, masked: false },
        Kc { group: "midi_advanced", id: "MI_CHU", label: "ᴹᴵᴰᴵ
CHᵁᴾ", tip: "Midi increase channel", code: 0x5caf, masked: false },
        Kc { group: "midi_advanced", id: "MI_SUS", label: "ᴹᴵᴰᴵ
Sust", tip: "Midi Sustain", code: 0x5cb1, masked: false },
        Kc { group: "midi_advanced", id: "MI_PORT", label: "ᴹᴵᴰᴵ
Port", tip: "Midi Portmento", code: 0x5cb2, masked: false },
        Kc { group: "midi_advanced", id: "MI_SOST", label: "ᴹᴵᴰᴵ
Sost", tip: "Midi Sostenuto", code: 0x5cb3, masked: false },
        Kc { group: "midi_advanced", id: "MI_SOFT", label: "ᴹᴵᴰᴵ
SPedal", tip: "Midi Soft Pedal", code: 0x5cb4, masked: false },
        Kc { group: "midi_advanced", id: "MI_LEG", label: "ᴹᴵᴰᴵ
Legat", tip: "Midi Legato", code: 0x5cb5, masked: false },
        Kc { group: "midi_advanced", id: "MI_MOD", label: "ᴹᴵᴰᴵ
Modul", tip: "Midi Modulation", code: 0x5cb6, masked: false },
        Kc { group: "midi_advanced", id: "MI_MODSD", label: "ᴹᴵᴰᴵ
Modulᴰᴺ", tip: "Midi decrease modulation speed", code: 0x5cb7, masked: false },
        Kc { group: "midi_advanced", id: "MI_MODSU", label: "ᴹᴵᴰᴵ
Modulᵁᴾ", tip: "Midi increase modulation speed", code: 0x5cb8, masked: false },
        Kc { group: "midi_advanced", id: "MI_BENDD", label: "ᴹᴵᴰᴵ
Bendᴰᴺ", tip: "Midi bend pitch down", code: 0x5cb9, masked: false },
        Kc { group: "midi_advanced", id: "MI_BENDU", label: "ᴹᴵᴰᴵ
Bendᵁᴾ", tip: "Midi bend pitch up", code: 0x5cba, masked: false },
    ],
};

pub const V6: Proto = Proto {
    to: 0x5200, mo: 0x5220, df: 0x5240, tg: 0x5260, osl: 0x5280, tt: 0x52c0,
    td: 0x5700, macro_: 0x7700, mt: 0x2000,
    keycodes: &[
        Kc { group: "special", id: "KC_NO", label: "", tip: "", code: 0x0000, masked: false },
        Kc { group: "special", id: "KC_TRNS", label: "▽", tip: "", code: 0x0001, masked: false },
        Kc { group: "basic", id: "KC_A", label: "A", tip: "", code: 0x0004, masked: false },
        Kc { group: "basic", id: "KC_B", label: "B", tip: "", code: 0x0005, masked: false },
        Kc { group: "basic", id: "KC_C", label: "C", tip: "", code: 0x0006, masked: false },
        Kc { group: "basic", id: "KC_D", label: "D", tip: "", code: 0x0007, masked: false },
        Kc { group: "basic", id: "KC_E", label: "E", tip: "", code: 0x0008, masked: false },
        Kc { group: "basic", id: "KC_F", label: "F", tip: "", code: 0x0009, masked: false },
        Kc { group: "basic", id: "KC_G", label: "G", tip: "", code: 0x000a, masked: false },
        Kc { group: "basic", id: "KC_H", label: "H", tip: "", code: 0x000b, masked: false },
        Kc { group: "basic", id: "KC_I", label: "I", tip: "", code: 0x000c, masked: false },
        Kc { group: "basic", id: "KC_J", label: "J", tip: "", code: 0x000d, masked: false },
        Kc { group: "basic", id: "KC_K", label: "K", tip: "", code: 0x000e, masked: false },
        Kc { group: "basic", id: "KC_L", label: "L", tip: "", code: 0x000f, masked: false },
        Kc { group: "basic", id: "KC_M", label: "M", tip: "", code: 0x0010, masked: false },
        Kc { group: "basic", id: "KC_N", label: "N", tip: "", code: 0x0011, masked: false },
        Kc { group: "basic", id: "KC_O", label: "O", tip: "", code: 0x0012, masked: false },
        Kc { group: "basic", id: "KC_P", label: "P", tip: "", code: 0x0013, masked: false },
        Kc { group: "basic", id: "KC_Q", label: "Q", tip: "", code: 0x0014, masked: false },
        Kc { group: "basic", id: "KC_R", label: "R", tip: "", code: 0x0015, masked: false },
        Kc { group: "basic", id: "KC_S", label: "S", tip: "", code: 0x0016, masked: false },
        Kc { group: "basic", id: "KC_T", label: "T", tip: "", code: 0x0017, masked: false },
        Kc { group: "basic", id: "KC_U", label: "U", tip: "", code: 0x0018, masked: false },
        Kc { group: "basic", id: "KC_V", label: "V", tip: "", code: 0x0019, masked: false },
        Kc { group: "basic", id: "KC_W", label: "W", tip: "", code: 0x001a, masked: false },
        Kc { group: "basic", id: "KC_X", label: "X", tip: "", code: 0x001b, masked: false },
        Kc { group: "basic", id: "KC_Y", label: "Y", tip: "", code: 0x001c, masked: false },
        Kc { group: "basic", id: "KC_Z", label: "Z", tip: "", code: 0x001d, masked: false },
        Kc { group: "basic", id: "KC_1", label: "!
1", tip: "", code: 0x001e, masked: false },
        Kc { group: "basic", id: "KC_2", label: "@
2", tip: "", code: 0x001f, masked: false },
        Kc { group: "basic", id: "KC_3", label: "#
3", tip: "", code: 0x0020, masked: false },
        Kc { group: "basic", id: "KC_4", label: "$
4", tip: "", code: 0x0021, masked: false },
        Kc { group: "basic", id: "KC_5", label: "%
5", tip: "", code: 0x0022, masked: false },
        Kc { group: "basic", id: "KC_6", label: "^
6", tip: "", code: 0x0023, masked: false },
        Kc { group: "basic", id: "KC_7", label: "&
7", tip: "", code: 0x0024, masked: false },
        Kc { group: "basic", id: "KC_8", label: "*
8", tip: "", code: 0x0025, masked: false },
        Kc { group: "basic", id: "KC_9", label: "(
9", tip: "", code: 0x0026, masked: false },
        Kc { group: "basic", id: "KC_0", label: ")
0", tip: "", code: 0x0027, masked: false },
        Kc { group: "basic", id: "KC_ENTER", label: "Enter", tip: "", code: 0x0028, masked: false },
        Kc { group: "basic", id: "KC_ESCAPE", label: "Esc", tip: "", code: 0x0029, masked: false },
        Kc { group: "basic", id: "KC_BSPACE", label: "Bksp", tip: "", code: 0x002a, masked: false },
        Kc { group: "basic", id: "KC_TAB", label: "Tab", tip: "", code: 0x002b, masked: false },
        Kc { group: "basic", id: "KC_SPACE", label: "Space", tip: "", code: 0x002c, masked: false },
        Kc { group: "basic", id: "KC_MINUS", label: "_
-", tip: "", code: 0x002d, masked: false },
        Kc { group: "basic", id: "KC_EQUAL", label: "+
=", tip: "", code: 0x002e, masked: false },
        Kc { group: "basic", id: "KC_LBRACKET", label: "{
[", tip: "", code: 0x002f, masked: false },
        Kc { group: "basic", id: "KC_RBRACKET", label: "}
]", tip: "", code: 0x0030, masked: false },
        Kc { group: "basic", id: "KC_BSLASH", label: "|
\\", tip: "", code: 0x0031, masked: false },
        Kc { group: "basic", id: "KC_SCOLON", label: ":
;", tip: "", code: 0x0033, masked: false },
        Kc { group: "basic", id: "KC_QUOTE", label: "\"
'", tip: "", code: 0x0034, masked: false },
        Kc { group: "basic", id: "KC_GRAVE", label: "~
`", tip: "", code: 0x0035, masked: false },
        Kc { group: "basic", id: "KC_COMMA", label: "<
,", tip: "", code: 0x0036, masked: false },
        Kc { group: "basic", id: "KC_DOT", label: ">
.", tip: "", code: 0x0037, masked: false },
        Kc { group: "basic", id: "KC_SLASH", label: "?
/", tip: "", code: 0x0038, masked: false },
        Kc { group: "basic", id: "KC_CAPSLOCK", label: "Caps
Lock", tip: "", code: 0x0039, masked: false },
        Kc { group: "basic", id: "KC_F1", label: "F1", tip: "", code: 0x003a, masked: false },
        Kc { group: "basic", id: "KC_F2", label: "F2", tip: "", code: 0x003b, masked: false },
        Kc { group: "basic", id: "KC_F3", label: "F3", tip: "", code: 0x003c, masked: false },
        Kc { group: "basic", id: "KC_F4", label: "F4", tip: "", code: 0x003d, masked: false },
        Kc { group: "basic", id: "KC_F5", label: "F5", tip: "", code: 0x003e, masked: false },
        Kc { group: "basic", id: "KC_F6", label: "F6", tip: "", code: 0x003f, masked: false },
        Kc { group: "basic", id: "KC_F7", label: "F7", tip: "", code: 0x0040, masked: false },
        Kc { group: "basic", id: "KC_F8", label: "F8", tip: "", code: 0x0041, masked: false },
        Kc { group: "basic", id: "KC_F9", label: "F9", tip: "", code: 0x0042, masked: false },
        Kc { group: "basic", id: "KC_F10", label: "F10", tip: "", code: 0x0043, masked: false },
        Kc { group: "basic", id: "KC_F11", label: "F11", tip: "", code: 0x0044, masked: false },
        Kc { group: "basic", id: "KC_F12", label: "F12", tip: "", code: 0x0045, masked: false },
        Kc { group: "basic", id: "KC_APPLICATION", label: "Menu", tip: "", code: 0x0065, masked: false },
        Kc { group: "basic", id: "KC_LCTRL", label: "LCtrl", tip: "", code: 0x00e0, masked: false },
        Kc { group: "basic", id: "KC_LSHIFT", label: "LShift", tip: "", code: 0x00e1, masked: false },
        Kc { group: "basic", id: "KC_LALT", label: "LAlt", tip: "", code: 0x00e2, masked: false },
        Kc { group: "basic", id: "KC_LGUI", label: "LGui", tip: "", code: 0x00e3, masked: false },
        Kc { group: "basic", id: "KC_RCTRL", label: "RCtrl", tip: "", code: 0x00e4, masked: false },
        Kc { group: "basic", id: "KC_RSHIFT", label: "RShift", tip: "", code: 0x00e5, masked: false },
        Kc { group: "basic", id: "KC_RALT", label: "RAlt", tip: "", code: 0x00e6, masked: false },
        Kc { group: "basic", id: "KC_RGUI", label: "RGui", tip: "", code: 0x00e7, masked: false },
        Kc { group: "basic", id: "KC_NUMLOCK", label: "Num
Lock", tip: "", code: 0x0053, masked: false },
        Kc { group: "basic", id: "KC_KP_SLASH", label: "/", tip: "", code: 0x0054, masked: false },
        Kc { group: "basic", id: "KC_KP_ASTERISK", label: "*", tip: "", code: 0x0055, masked: false },
        Kc { group: "basic", id: "KC_KP_MINUS", label: "-", tip: "", code: 0x0056, masked: false },
        Kc { group: "basic", id: "KC_KP_PLUS", label: "+", tip: "", code: 0x0057, masked: false },
        Kc { group: "basic", id: "KC_KP_ENTER", label: "Num
Enter", tip: "", code: 0x0058, masked: false },
        Kc { group: "basic", id: "KC_KP_1", label: "1", tip: "", code: 0x0059, masked: false },
        Kc { group: "basic", id: "KC_KP_2", label: "2", tip: "", code: 0x005a, masked: false },
        Kc { group: "basic", id: "KC_KP_3", label: "3", tip: "", code: 0x005b, masked: false },
        Kc { group: "basic", id: "KC_KP_4", label: "4", tip: "", code: 0x005c, masked: false },
        Kc { group: "basic", id: "KC_KP_5", label: "5", tip: "", code: 0x005d, masked: false },
        Kc { group: "basic", id: "KC_KP_6", label: "6", tip: "", code: 0x005e, masked: false },
        Kc { group: "basic", id: "KC_KP_7", label: "7", tip: "", code: 0x005f, masked: false },
        Kc { group: "basic", id: "KC_KP_8", label: "8", tip: "", code: 0x0060, masked: false },
        Kc { group: "basic", id: "KC_KP_9", label: "9", tip: "", code: 0x0061, masked: false },
        Kc { group: "basic", id: "KC_KP_0", label: "0", tip: "", code: 0x0062, masked: false },
        Kc { group: "basic", id: "KC_KP_DOT", label: ".", tip: "", code: 0x0063, masked: false },
        Kc { group: "basic", id: "KC_KP_EQUAL", label: "=", tip: "", code: 0x0067, masked: false },
        Kc { group: "basic", id: "KC_KP_COMMA", label: ",", tip: "", code: 0x0085, masked: false },
        Kc { group: "basic", id: "KC_PSCREEN", label: "Print
Screen", tip: "", code: 0x0046, masked: false },
        Kc { group: "basic", id: "KC_SCROLLLOCK", label: "Scroll
Lock", tip: "", code: 0x0047, masked: false },
        Kc { group: "basic", id: "KC_PAUSE", label: "Pause", tip: "", code: 0x0048, masked: false },
        Kc { group: "basic", id: "KC_INSERT", label: "Insert", tip: "", code: 0x0049, masked: false },
        Kc { group: "basic", id: "KC_HOME", label: "Home", tip: "", code: 0x004a, masked: false },
        Kc { group: "basic", id: "KC_PGUP", label: "Page
Up", tip: "", code: 0x004b, masked: false },
        Kc { group: "basic", id: "KC_DELETE", label: "Del", tip: "", code: 0x004c, masked: false },
        Kc { group: "basic", id: "KC_END", label: "End", tip: "", code: 0x004d, masked: false },
        Kc { group: "basic", id: "KC_PGDOWN", label: "Page
Down", tip: "", code: 0x004e, masked: false },
        Kc { group: "basic", id: "KC_RIGHT", label: "Right", tip: "", code: 0x004f, masked: false },
        Kc { group: "basic", id: "KC_LEFT", label: "Left", tip: "", code: 0x0050, masked: false },
        Kc { group: "basic", id: "KC_DOWN", label: "Down", tip: "", code: 0x0051, masked: false },
        Kc { group: "basic", id: "KC_UP", label: "Up", tip: "", code: 0x0052, masked: false },
        Kc { group: "shifted", id: "KC_TILD", label: "~", tip: "", code: 0x0235, masked: false },
        Kc { group: "shifted", id: "KC_EXLM", label: "!", tip: "", code: 0x021e, masked: false },
        Kc { group: "shifted", id: "KC_AT", label: "@", tip: "", code: 0x021f, masked: false },
        Kc { group: "shifted", id: "KC_HASH", label: "#", tip: "", code: 0x0220, masked: false },
        Kc { group: "shifted", id: "KC_DLR", label: "$", tip: "", code: 0x0221, masked: false },
        Kc { group: "shifted", id: "KC_PERC", label: "%", tip: "", code: 0x0222, masked: false },
        Kc { group: "shifted", id: "KC_CIRC", label: "^", tip: "", code: 0x0223, masked: false },
        Kc { group: "shifted", id: "KC_AMPR", label: "&", tip: "", code: 0x0224, masked: false },
        Kc { group: "shifted", id: "KC_ASTR", label: "*", tip: "", code: 0x0225, masked: false },
        Kc { group: "shifted", id: "KC_LPRN", label: "(", tip: "", code: 0x0226, masked: false },
        Kc { group: "shifted", id: "KC_RPRN", label: ")", tip: "", code: 0x0227, masked: false },
        Kc { group: "shifted", id: "KC_UNDS", label: "_", tip: "", code: 0x022d, masked: false },
        Kc { group: "shifted", id: "KC_PLUS", label: "+", tip: "", code: 0x022e, masked: false },
        Kc { group: "shifted", id: "KC_LCBR", label: "{", tip: "", code: 0x022f, masked: false },
        Kc { group: "shifted", id: "KC_RCBR", label: "}", tip: "", code: 0x0230, masked: false },
        Kc { group: "shifted", id: "KC_LT", label: "<", tip: "", code: 0x0236, masked: false },
        Kc { group: "shifted", id: "KC_GT", label: ">", tip: "", code: 0x0237, masked: false },
        Kc { group: "shifted", id: "KC_COLN", label: ":", tip: "", code: 0x0233, masked: false },
        Kc { group: "shifted", id: "KC_PIPE", label: "|", tip: "", code: 0x0231, masked: false },
        Kc { group: "shifted", id: "KC_QUES", label: "?", tip: "", code: 0x0238, masked: false },
        Kc { group: "shifted", id: "KC_DQUO", label: "\"", tip: "", code: 0x0234, masked: false },
        Kc { group: "iso", id: "KC_NONUS_HASH", label: "~
#", tip: "Non-US # and ~", code: 0x0032, masked: false },
        Kc { group: "iso", id: "KC_NONUS_BSLASH", label: "|
\\", tip: "Non-US \\ and |", code: 0x0064, masked: false },
        Kc { group: "iso", id: "KC_RO", label: "_
\\", tip: "JIS \\ and _", code: 0x0087, masked: false },
        Kc { group: "iso", id: "KC_KANA", label: "カタカナ
ひらがな", tip: "JIS Katakana/Hiragana", code: 0x0088, masked: false },
        Kc { group: "iso", id: "KC_JYEN", label: "|
¥", tip: "", code: 0x0089, masked: false },
        Kc { group: "iso", id: "KC_HENK", label: "変換", tip: "JIS Henkan", code: 0x008a, masked: false },
        Kc { group: "iso", id: "KC_MHEN", label: "無変換", tip: "JIS Muhenkan", code: 0x008b, masked: false },
        Kc { group: "iso", id: "KC_LANG1", label: "한영
かな", tip: "Korean Han/Yeong / JP Mac Kana", code: 0x0090, masked: false },
        Kc { group: "iso", id: "KC_LANG2", label: "漢字
英数", tip: "Korean Hanja / JP Mac Eisu", code: 0x0091, masked: false },
        Kc { group: "boot", id: "QK_BOOT", label: "Boot-
loader", tip: "Put the keyboard into bootloader mode for flashing", code: 0x7c00, masked: false },
        Kc { group: "boot", id: "QK_REBOOT", label: "Reboot", tip: "Reboots the keyboard. Does not load the bootloader", code: 0x7c01, masked: false },
        Kc { group: "boot", id: "QK_CLEAR_EEPROM", label: "Clear
EEPROM", tip: "Reinitializes the keyboard's EEPROM (persistent memory)", code: 0x7c03, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT)", label: "OSM
LSft", tip: "Enable Left Shift for one keypress", code: 0x52a2, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL)", label: "OSM
LCtl", tip: "Enable Left Control for one keypress", code: 0x52a1, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LALT)", label: "OSM
LAlt", tip: "Enable Left Alt for one keypress", code: 0x52a4, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LGUI)", label: "OSM
LGUI", tip: "Enable Left GUI for one keypress", code: 0x52a8, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT)", label: "OSM
RSft", tip: "Enable Right Shift for one keypress", code: 0x52b2, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL)", label: "OSM
RCtl", tip: "Enable Right Control for one keypress", code: 0x52b1, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RALT)", label: "OSM
RAlt", tip: "Enable Right Alt for one keypress", code: 0x52b4, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RGUI)", label: "OSM
RGUI", tip: "Enable Right GUI for one keypress", code: 0x52b8, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LSFT)", label: "OSM
CS", tip: "Enable Left Control and Shift for one keypress", code: 0x52a3, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LALT)", label: "OSM
CA", tip: "Enable Left Control and Alt for one keypress", code: 0x52a5, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LGUI)", label: "OSM
CG", tip: "Enable Left Control and GUI for one keypress", code: 0x52a9, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT|MOD_LALT)", label: "OSM
SA", tip: "Enable Left Shift and Alt for one keypress", code: 0x52a6, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT|MOD_LGUI)", label: "OSM
SG", tip: "Enable Left Shift and GUI for one keypress", code: 0x52aa, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LALT|MOD_LGUI)", label: "OSM
AG", tip: "Enable Left Alt and GUI for one keypress", code: 0x52ac, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT)", label: "OSM
RCS", tip: "Enable Right Control and Shift for one keypress", code: 0x52b3, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RALT)", label: "OSM
RCA", tip: "Enable Right Control and Alt for one keypress", code: 0x52b5, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RGUI)", label: "OSM
RCG", tip: "Enable Right Control and GUI for one keypress", code: 0x52b9, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT|MOD_RALT)", label: "OSM
RSA", tip: "Enable Right Shift and Alt for one keypress", code: 0x52b6, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT|MOD_RGUI)", label: "OSM
RSG", tip: "Enable Right Shift and GUI for one keypress", code: 0x52ba, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RALT|MOD_RGUI)", label: "OSM
RAG", tip: "Enable Right Alt and GUI for one keypress", code: 0x52bc, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LSFT|MOD_LGUI)", label: "OSM
CSG", tip: "Enable Left Control, Shift, and GUI for one keypress", code: 0x52ab, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LCTL|MOD_LALT|MOD_LGUI)", label: "OSM
CAG", tip: "Enable Left Control, Alt, and GUI for one keypress", code: 0x52ad, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_LSFT|MOD_LALT|MOD_LGUI)", label: "OSM
SAG", tip: "Enable Left Shift, Alt, and GUI for one keypress", code: 0x52ae, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT|MOD_RGUI)", label: "OSM
RCSG", tip: "Enable Right Control, Shift, and GUI for one keypress", code: 0x52bb, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RALT|MOD_RGUI)", label: "OSM
RCAG", tip: "Enable Right Control, Alt, and GUI for one keypress", code: 0x52bd, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RSFT|MOD_RALT|MOD_RGUI)", label: "OSM
RSAG", tip: "Enable Right Shift, Alt, and GUI for one keypress", code: 0x52be, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_MEH)", label: "OSM
Meh", tip: "Enable Left Control, Shift, and Alt for one keypress", code: 0x52a7, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_HYPR)", label: "OSM
Hyper", tip: "Enable Left Control, Shift, Alt, and GUI for one keypress", code: 0x52af, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT|MOD_RALT)", label: "OSM
RMeh", tip: "Enable Right Control, Shift, and Alt for one keypress", code: 0x52b7, masked: false },
        Kc { group: "modifiers", id: "OSM(MOD_RCTL|MOD_RSFT|MOD_RALT|MOD_RGUI)", label: "OSM
RHyp", tip: "Enable Right Control, Shift, Alt, and GUI for one keypress", code: 0x52bf, masked: false },
        Kc { group: "modifiers", id: "LSFT(kc)", label: "LSft
(kc)", tip: "", code: 0x0200, masked: true },
        Kc { group: "modifiers", id: "LCTL(kc)", label: "LCtl
(kc)", tip: "", code: 0x0100, masked: true },
        Kc { group: "modifiers", id: "LALT(kc)", label: "LAlt
(kc)", tip: "", code: 0x0400, masked: true },
        Kc { group: "modifiers", id: "LGUI(kc)", label: "LGui
(kc)", tip: "", code: 0x0800, masked: true },
        Kc { group: "modifiers", id: "RSFT(kc)", label: "RSft
(kc)", tip: "", code: 0x1200, masked: true },
        Kc { group: "modifiers", id: "RCTL(kc)", label: "RCtl
(kc)", tip: "", code: 0x1100, masked: true },
        Kc { group: "modifiers", id: "RALT(kc)", label: "RAlt
(kc)", tip: "", code: 0x1400, masked: true },
        Kc { group: "modifiers", id: "RGUI(kc)", label: "RGui
(kc)", tip: "", code: 0x1800, masked: true },
        Kc { group: "modifiers", id: "C_S(kc)", label: "LCS
(kc)", tip: "LCTL + LSFT", code: 0x0300, masked: true },
        Kc { group: "modifiers", id: "LCA(kc)", label: "LCA
(kc)", tip: "LCTL + LALT", code: 0x0500, masked: true },
        Kc { group: "modifiers", id: "LCG(kc)", label: "LCG
(kc)", tip: "LCTL + LGUI", code: 0x0900, masked: true },
        Kc { group: "modifiers", id: "LSA(kc)", label: "LSA
(kc)", tip: "LSFT + LALT", code: 0x0600, masked: true },
        Kc { group: "modifiers", id: "LAG(kc)", label: "LAG
(kc)", tip: "LALT + LGUI", code: 0x0c00, masked: true },
        Kc { group: "modifiers", id: "SGUI(kc)", label: "LSG
(kc)", tip: "LGUI + LSFT", code: 0x0a00, masked: true },
        Kc { group: "modifiers", id: "LCAG(kc)", label: "LCAG
(kc)", tip: "LCTL + LALT + LGUI", code: 0x0d00, masked: true },
        Kc { group: "modifiers", id: "RCG(kc)", label: "RCG
(kc)", tip: "RCTL + RGUI", code: 0x1900, masked: true },
        Kc { group: "modifiers", id: "MEH(kc)", label: "Meh
(kc)", tip: "LCTL + LSFT + LALT", code: 0x0700, masked: true },
        Kc { group: "modifiers", id: "HYPR(kc)", label: "Hyper
(kc)", tip: "LCTL + LSFT + LALT + LGUI", code: 0x0f00, masked: true },
        Kc { group: "modifiers", id: "LSFT_T(kc)", label: "LSft_T
(kc)", tip: "Left Shift when held, kc when tapped", code: 0x2200, masked: true },
        Kc { group: "modifiers", id: "LCTL_T(kc)", label: "LCtl_T
(kc)", tip: "Left Control when held, kc when tapped", code: 0x2100, masked: true },
        Kc { group: "modifiers", id: "LALT_T(kc)", label: "LAlt_T
(kc)", tip: "Left Alt when held, kc when tapped", code: 0x2400, masked: true },
        Kc { group: "modifiers", id: "LGUI_T(kc)", label: "LGui_T
(kc)", tip: "Left GUI when held, kc when tapped", code: 0x2800, masked: true },
        Kc { group: "modifiers", id: "RSFT_T(kc)", label: "RSft_T
(kc)", tip: "Right Shift when held, kc when tapped", code: 0x3200, masked: true },
        Kc { group: "modifiers", id: "RCTL_T(kc)", label: "RCtl_T
(kc)", tip: "Right Control when held, kc when tapped", code: 0x3100, masked: true },
        Kc { group: "modifiers", id: "RALT_T(kc)", label: "RAlt_T
(kc)", tip: "Right Alt when held, kc when tapped", code: 0x3400, masked: true },
        Kc { group: "modifiers", id: "RGUI_T(kc)", label: "RGui_T
(kc)", tip: "Right GUI when held, kc when tapped", code: 0x3800, masked: true },
        Kc { group: "modifiers", id: "C_S_T(kc)", label: "LCS_T
(kc)", tip: "Left Control + Left Shift when held, kc when tapped", code: 0x2300, masked: true },
        Kc { group: "modifiers", id: "LCA_T(kc)", label: "LCA_T
(kc)", tip: "LCTL + LALT when held, kc when tapped", code: 0x2500, masked: true },
        Kc { group: "modifiers", id: "LCG_T(kc)", label: "LCG_T
(kc)", tip: "LCTL + LGUI when held, kc when tapped", code: 0x2900, masked: true },
        Kc { group: "modifiers", id: "LSA_T(kc)", label: "LSA_T
(kc)", tip: "LSFT + LALT when held, kc when tapped", code: 0x2600, masked: true },
        Kc { group: "modifiers", id: "LAG_T(kc)", label: "LAG_T
(kc)", tip: "LALT + LGUI when held, kc when tapped", code: 0x2c00, masked: true },
        Kc { group: "modifiers", id: "SGUI_T(kc)", label: "LSG_T
(kc)", tip: "LGUI + LSFT when held, kc when tapped", code: 0x2a00, masked: true },
        Kc { group: "modifiers", id: "LCAG_T(kc)", label: "LCAG_T
(kc)", tip: "LCTL + LALT + LGUI when held, kc when tapped", code: 0x2d00, masked: true },
        Kc { group: "modifiers", id: "RCG_T(kc)", label: "RCG_T
(kc)", tip: "RCTL + RGUI when held, kc when tapped", code: 0x3900, masked: true },
        Kc { group: "modifiers", id: "RCAG_T(kc)", label: "RCAG_T
(kc)", tip: "RCTL + RALT + RGUI when held, kc when tapped", code: 0x3d00, masked: true },
        Kc { group: "modifiers", id: "MEH_T(kc)", label: "Meh_T
(kc)", tip: "LCTL + LSFT + LALT when held, kc when tapped", code: 0x2700, masked: true },
        Kc { group: "modifiers", id: "ALL_T(kc)", label: "ALL_T
(kc)", tip: "LCTL + LSFT + LALT + LGUI when held, kc when tapped", code: 0x2f00, masked: true },
        Kc { group: "modifiers", id: "KC_GESC", label: "~
Esc", tip: "Esc normally, but ~ when Shift or GUI is pressed", code: 0x7c16, masked: false },
        Kc { group: "modifiers", id: "KC_LSPO", label: "LS
(", tip: "Left Shift when held, ( when tapped", code: 0x7c1a, masked: false },
        Kc { group: "modifiers", id: "KC_RSPC", label: "RS
)", tip: "Right Shift when held, ) when tapped", code: 0x7c1b, masked: false },
        Kc { group: "modifiers", id: "KC_LCPO", label: "LC
(", tip: "Left Control when held, ( when tapped", code: 0x7c18, masked: false },
        Kc { group: "modifiers", id: "KC_RCPC", label: "RC
)", tip: "Right Control when held, ) when tapped", code: 0x7c19, masked: false },
        Kc { group: "modifiers", id: "KC_LAPO", label: "LA
(", tip: "Left Alt when held, ( when tapped", code: 0x7c1c, masked: false },
        Kc { group: "modifiers", id: "KC_RAPC", label: "RA
)", tip: "Right Alt when held, ) when tapped", code: 0x7c1d, masked: false },
        Kc { group: "modifiers", id: "KC_SFTENT", label: "RS
Enter", tip: "Right Shift when held, Enter when tapped", code: 0x7c1e, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_CONTROL_CAPSLOCK", label: "Swap
Ctrl
Caps", tip: "Swap Caps Lock and Left Control", code: 0x7000, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_CONTROL_CAPSLOCK", label: "Unswap
Ctrl
Caps", tip: "Unswap Caps Lock and Left Control", code: 0x7001, masked: false },
        Kc { group: "quantum", id: "MAGIC_CAPSLOCK_TO_CONTROL", label: "Caps
to
Ctrl", tip: "Treat Caps Lock as Control", code: 0x7004, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNCAPSLOCK_TO_CONTROL", label: "Caps
not to
Ctrl", tip: "Stop treating Caps Lock as Control", code: 0x7003, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_LCTL_LGUI", label: "Swap
LCtl
LGui", tip: "Swap Left Control and GUI", code: 0x7017, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_LCTL_LGUI", label: "Unswap
LCtl
LGui", tip: "Unswap Left Control and GUI", code: 0x7018, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_RCTL_RGUI", label: "Swap
RCtl
RGui", tip: "Swap Right Control and GUI", code: 0x7019, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_RCTL_RGUI", label: "Unswap
RCtl
RGui", tip: "Unswap Right Control and GUI", code: 0x701a, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_CTL_GUI", label: "Swap
Ctl
Gui", tip: "Swap Control and GUI on both sides", code: 0x701b, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_CTL_GUI", label: "Unswap
Ctl
Gui", tip: "Unswap Control and GUI on both sides", code: 0x701c, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_CTL_GUI", label: "Toggle
Ctl
Gui", tip: "Toggle Control and GUI swap on both sides", code: 0x701d, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_LALT_LGUI", label: "Swap
LAlt
LGui", tip: "Swap Left Alt and GUI", code: 0x7005, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_LALT_LGUI", label: "Unswap
LAlt
LGui", tip: "Unswap Left Alt and GUI", code: 0x7006, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_RALT_RGUI", label: "Swap
RAlt
RGui", tip: "Swap Right Alt and GUI", code: 0x7007, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_RALT_RGUI", label: "Unswap
RAlt
RGui", tip: "Unswap Right Alt and GUI", code: 0x7008, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_ALT_GUI", label: "Swap
Alt
Gui", tip: "Swap Alt and GUI on both sides", code: 0x7014, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_ALT_GUI", label: "Unswap
Alt
Gui", tip: "Unswap Alt and GUI on both sides", code: 0x7015, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_ALT_GUI", label: "Toggle
Alt
Gui", tip: "Toggle Alt and GUI swap on both sides", code: 0x7016, masked: false },
        Kc { group: "quantum", id: "MAGIC_NO_GUI", label: "GUI
Off", tip: "Disable the GUI keys", code: 0x700a, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNNO_GUI", label: "GUI
On", tip: "Enable the GUI keys", code: 0x7009, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_GUI", label: "GUI
Toggle", tip: "Toggle the GUI keys on and off", code: 0x700b, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_GRAVE_ESC", label: "Swap
`
Esc", tip: "Swap ` and Escape", code: 0x700c, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_GRAVE_ESC", label: "Unswap
`
Esc", tip: "Unswap ` and Escape", code: 0x700d, masked: false },
        Kc { group: "quantum", id: "MAGIC_SWAP_BACKSLASH_BACKSPACE", label: "Swap
\\
BS", tip: "Swap \\ and Backspace", code: 0x700e, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNSWAP_BACKSLASH_BACKSPACE", label: "Unswap
\\
BS", tip: "Unswap \\ and Backspace", code: 0x700f, masked: false },
        Kc { group: "quantum", id: "MAGIC_HOST_NKRO", label: "NKRO
On", tip: "Enable N-key rollover", code: 0x7011, masked: false },
        Kc { group: "quantum", id: "MAGIC_UNHOST_NKRO", label: "NKRO
Off", tip: "Disable N-key rollover", code: 0x7012, masked: false },
        Kc { group: "quantum", id: "MAGIC_TOGGLE_NKRO", label: "NKRO
Toggle", tip: "Toggle N-key rollover", code: 0x7013, masked: false },
        Kc { group: "quantum", id: "MAGIC_EE_HANDS_LEFT", label: "EEH
Left", tip: "Set the master half of a split keyboard as the left hand (for EE_HANDS)", code: 0x701e, masked: false },
        Kc { group: "quantum", id: "MAGIC_EE_HANDS_RIGHT", label: "EEH
Right", tip: "Set the master half of a split keyboard as the right hand (for EE_HANDS)", code: 0x701f, masked: false },
        Kc { group: "quantum", id: "AU_ON", label: "Audio
ON", tip: "Audio mode on", code: 0x7480, masked: false },
        Kc { group: "quantum", id: "AU_OFF", label: "Audio
OFF", tip: "Audio mode off", code: 0x7481, masked: false },
        Kc { group: "quantum", id: "AU_TOG", label: "Audio
Toggle", tip: "Toggles Audio mode", code: 0x7482, masked: false },
        Kc { group: "quantum", id: "CLICKY_TOGGLE", label: "Clicky
Toggle", tip: "Toggles Audio clicky mode", code: 0x748a, masked: false },
        Kc { group: "quantum", id: "CLICKY_UP", label: "Clicky
Up", tip: "Increases frequency of the clicks", code: 0x748d, masked: false },
        Kc { group: "quantum", id: "CLICKY_DOWN", label: "Clicky
Down", tip: "Decreases frequency of the clicks", code: 0x748e, masked: false },
        Kc { group: "quantum", id: "CLICKY_RESET", label: "Clicky
Reset", tip: "Resets frequency to default", code: 0x748f, masked: false },
        Kc { group: "quantum", id: "MU_ON", label: "Music
On", tip: "Turns on Music Mode", code: 0x7490, masked: false },
        Kc { group: "quantum", id: "MU_OFF", label: "Music
Off", tip: "Turns off Music Mode", code: 0x7491, masked: false },
        Kc { group: "quantum", id: "MU_TOG", label: "Music
Toggle", tip: "Toggles Music Mode", code: 0x7492, masked: false },
        Kc { group: "quantum", id: "MU_MOD", label: "Music
Cycle", tip: "Cycles through the music modes", code: 0x7493, masked: false },
        Kc { group: "quantum", id: "HPT_ON", label: "Haptic
On", tip: "Turn haptic feedback on", code: 0x7c40, masked: false },
        Kc { group: "quantum", id: "HPT_OFF", label: "Haptic
Off", tip: "Turn haptic feedback off", code: 0x7c41, masked: false },
        Kc { group: "quantum", id: "HPT_TOG", label: "Haptic
Toggle", tip: "Toggle haptic feedback on/off", code: 0x7c42, masked: false },
        Kc { group: "quantum", id: "HPT_RST", label: "Haptic
Reset", tip: "Reset haptic feedback config to default", code: 0x7c43, masked: false },
        Kc { group: "quantum", id: "HPT_FBK", label: "Haptic
Feed
back", tip: "Toggle feedback to occur on keypress, release or both", code: 0x7c44, masked: false },
        Kc { group: "quantum", id: "HPT_BUZ", label: "Haptic
Buzz", tip: "Toggle solenoid buzz on/off", code: 0x7c45, masked: false },
        Kc { group: "quantum", id: "HPT_MODI", label: "Haptic
Next", tip: "Go to next DRV2605L waveform", code: 0x7c46, masked: false },
        Kc { group: "quantum", id: "HPT_MODD", label: "Haptic
Prev", tip: "Go to previous DRV2605L waveform", code: 0x7c47, masked: false },
        Kc { group: "quantum", id: "HPT_CONT", label: "Haptic
Cont.", tip: "Toggle continuous haptic mode on/off", code: 0x7c48, masked: false },
        Kc { group: "quantum", id: "HPT_CONI", label: "Haptic
+", tip: "Increase DRV2605L continous haptic strength", code: 0x7c49, masked: false },
        Kc { group: "quantum", id: "HPT_COND", label: "Haptic
-", tip: "Decrease DRV2605L continous haptic strength", code: 0x7c4a, masked: false },
        Kc { group: "quantum", id: "HPT_DWLI", label: "Haptic
Dwell+", tip: "Increase Solenoid dwell time", code: 0x7c4b, masked: false },
        Kc { group: "quantum", id: "HPT_DWLD", label: "Haptic
Dwell-", tip: "Decrease Solenoid dwell time", code: 0x7c4c, masked: false },
        Kc { group: "quantum", id: "KC_ASDN", label: "Auto-
shift
Down", tip: "Lower the Auto Shift timeout variable (down)", code: 0x7c10, masked: false },
        Kc { group: "quantum", id: "KC_ASUP", label: "Auto-
shift
Up", tip: "Raise the Auto Shift timeout variable (up)", code: 0x7c11, masked: false },
        Kc { group: "quantum", id: "KC_ASRP", label: "Auto-
shift
Report", tip: "Report your current Auto Shift timeout value", code: 0x7c12, masked: false },
        Kc { group: "quantum", id: "KC_ASON", label: "Auto-
shift
On", tip: "Turns on the Auto Shift Function", code: 0x7c13, masked: false },
        Kc { group: "quantum", id: "KC_ASOFF", label: "Auto-
shift
Off", tip: "Turns off the Auto Shift Function", code: 0x7c14, masked: false },
        Kc { group: "quantum", id: "KC_ASTG", label: "Auto-
shift
Toggle", tip: "Toggles the state of the Auto Shift feature", code: 0x7c15, masked: false },
        Kc { group: "quantum", id: "CMB_ON", label: "Combo
On", tip: "Turns on Combo feature", code: 0x7c50, masked: false },
        Kc { group: "quantum", id: "CMB_OFF", label: "Combo
Off", tip: "Turns off Combo feature", code: 0x7c51, masked: false },
        Kc { group: "quantum", id: "CMB_TOG", label: "Combo
Toggle", tip: "Toggles Combo feature on and off", code: 0x7c52, masked: false },
        Kc { group: "quantum", id: "QK_CAPS_WORD_TOGGLE", label: "Caps
Word", tip: "Capitalizes until end of current word", code: 0x7c73, masked: false },
        Kc { group: "quantum", id: "QK_REPEAT_KEY", label: "Repeat", tip: "Repeats the last pressed key", code: 0x7c79, masked: false },
        Kc { group: "quantum", id: "QK_ALT_REPEAT_KEY", label: "Alt
Repeat", tip: "Alt repeats the last pressed key", code: 0x7c7a, masked: false },
        Kc { group: "backlight", id: "BL_TOGG", label: "BL
Toggle", tip: "Turn the backlight on or off", code: 0x7802, masked: false },
        Kc { group: "backlight", id: "BL_STEP", label: "BL
Cycle", tip: "Cycle through backlight levels", code: 0x7805, masked: false },
        Kc { group: "backlight", id: "BL_BRTG", label: "BL
Breath", tip: "Toggle backlight breathing", code: 0x7806, masked: false },
        Kc { group: "backlight", id: "BL_ON", label: "BL On", tip: "Set the backlight to max brightness", code: 0x7800, masked: false },
        Kc { group: "backlight", id: "BL_OFF", label: "BL Off", tip: "Turn the backlight off", code: 0x7801, masked: false },
        Kc { group: "backlight", id: "BL_INC", label: "BL +", tip: "Increase the backlight level", code: 0x7804, masked: false },
        Kc { group: "backlight", id: "BL_DEC", label: "BL - ", tip: "Decrease the backlight level", code: 0x7803, masked: false },
        Kc { group: "backlight", id: "RGB_TOG", label: "RGB
Toggle", tip: "Toggle RGB lighting on or off", code: 0x7820, masked: false },
        Kc { group: "backlight", id: "RGB_MOD", label: "RGB
Mode +", tip: "Next RGB mode", code: 0x7821, masked: false },
        Kc { group: "backlight", id: "RGB_RMOD", label: "RGB
Mode -", tip: "Previous RGB mode", code: 0x7822, masked: false },
        Kc { group: "backlight", id: "RGB_HUI", label: "Hue +", tip: "Increase hue", code: 0x7823, masked: false },
        Kc { group: "backlight", id: "RGB_HUD", label: "Hue -", tip: "Decrease hue", code: 0x7824, masked: false },
        Kc { group: "backlight", id: "RGB_SAI", label: "Sat +", tip: "Increase saturation", code: 0x7825, masked: false },
        Kc { group: "backlight", id: "RGB_SAD", label: "Sat -", tip: "Decrease saturation", code: 0x7826, masked: false },
        Kc { group: "backlight", id: "RGB_VAI", label: "Bright +", tip: "Increase value", code: 0x7827, masked: false },
        Kc { group: "backlight", id: "RGB_VAD", label: "Bright -", tip: "Decrease value", code: 0x7828, masked: false },
        Kc { group: "backlight", id: "RGB_SPI", label: "Effect +", tip: "Increase RGB effect speed", code: 0x7829, masked: false },
        Kc { group: "backlight", id: "RGB_SPD", label: "Effect -", tip: "Decrease RGB effect speed", code: 0x782a, masked: false },
        Kc { group: "backlight", id: "RGB_M_P", label: "RGB
Mode P", tip: "RGB Mode: Plain", code: 0x782b, masked: false },
        Kc { group: "backlight", id: "RGB_M_B", label: "RGB
Mode B", tip: "RGB Mode: Breathe", code: 0x782c, masked: false },
        Kc { group: "backlight", id: "RGB_M_R", label: "RGB
Mode R", tip: "RGB Mode: Rainbow", code: 0x782d, masked: false },
        Kc { group: "backlight", id: "RGB_M_SW", label: "RGB
Mode SW", tip: "RGB Mode: Swirl", code: 0x782e, masked: false },
        Kc { group: "backlight", id: "RGB_M_SN", label: "RGB
Mode SN", tip: "RGB Mode: Snake", code: 0x782f, masked: false },
        Kc { group: "backlight", id: "RGB_M_K", label: "RGB
Mode K", tip: "RGB Mode: Knight Rider", code: 0x7830, masked: false },
        Kc { group: "backlight", id: "RGB_M_X", label: "RGB
Mode X", tip: "RGB Mode: Christmas", code: 0x7831, masked: false },
        Kc { group: "backlight", id: "RGB_M_G", label: "RGB
Mode G", tip: "RGB Mode: Gradient", code: 0x7832, masked: false },
        Kc { group: "backlight", id: "RGB_M_T", label: "RGB
Mode T", tip: "RGB Mode: Test", code: 0x7833, masked: false },
        Kc { group: "backlight", id: "RM_ON", label: "RGBM
On", tip: "Turn on RGB Matrix", code: 0x7840, masked: false },
        Kc { group: "backlight", id: "RM_OFF", label: "RGBM
Off", tip: "Turn off RGB Matrix", code: 0x7841, masked: false },
        Kc { group: "backlight", id: "RM_TOGG", label: "RGBM
Togg", tip: "Toggle RGB Matrix on or off", code: 0x7842, masked: false },
        Kc { group: "backlight", id: "RM_NEXT", label: "RGBM
Next", tip: "Cycle through animations", code: 0x7843, masked: false },
        Kc { group: "backlight", id: "RM_PREV", label: "RGBM
Prev", tip: "Cycle through animations in reverse", code: 0x7844, masked: false },
        Kc { group: "backlight", id: "RM_HUEU", label: "RGBM
Hue +", tip: "Cycle through hue", code: 0x7845, masked: false },
        Kc { group: "backlight", id: "RM_HUED", label: "RGBM
Hue -", tip: "Cycle through hue in reverse", code: 0x7846, masked: false },
        Kc { group: "backlight", id: "RM_SATU", label: "RGBM
Sat +", tip: "Increase the saturation", code: 0x7847, masked: false },
        Kc { group: "backlight", id: "RM_SATD", label: "RGBM
Sat -", tip: "Decrease the saturation", code: 0x7848, masked: false },
        Kc { group: "backlight", id: "RM_VALU", label: "RGBM
Bright +", tip: "Increase the brightness level", code: 0x7849, masked: false },
        Kc { group: "backlight", id: "RM_VALD", label: "RGBM
Bright -", tip: "Decrease the brightness level", code: 0x784a, masked: false },
        Kc { group: "backlight", id: "RM_SPDU", label: "RGBM
Speed +", tip: "Increase the animation speed", code: 0x784b, masked: false },
        Kc { group: "backlight", id: "RM_SPDD", label: "RGBM
Speed -", tip: "Decrease the animation speed", code: 0x784c, masked: false },
        Kc { group: "media", id: "KC_F13", label: "F13", tip: "", code: 0x0068, masked: false },
        Kc { group: "media", id: "KC_F14", label: "F14", tip: "", code: 0x0069, masked: false },
        Kc { group: "media", id: "KC_F15", label: "F15", tip: "", code: 0x006a, masked: false },
        Kc { group: "media", id: "KC_F16", label: "F16", tip: "", code: 0x006b, masked: false },
        Kc { group: "media", id: "KC_F17", label: "F17", tip: "", code: 0x006c, masked: false },
        Kc { group: "media", id: "KC_F18", label: "F18", tip: "", code: 0x006d, masked: false },
        Kc { group: "media", id: "KC_F19", label: "F19", tip: "", code: 0x006e, masked: false },
        Kc { group: "media", id: "KC_F20", label: "F20", tip: "", code: 0x006f, masked: false },
        Kc { group: "media", id: "KC_F21", label: "F21", tip: "", code: 0x0070, masked: false },
        Kc { group: "media", id: "KC_F22", label: "F22", tip: "", code: 0x0071, masked: false },
        Kc { group: "media", id: "KC_F23", label: "F23", tip: "", code: 0x0072, masked: false },
        Kc { group: "media", id: "KC_F24", label: "F24", tip: "", code: 0x0073, masked: false },
        Kc { group: "media", id: "KC_PWR", label: "Power", tip: "System Power Down", code: 0x00a5, masked: false },
        Kc { group: "media", id: "KC_SLEP", label: "Sleep", tip: "System Sleep", code: 0x00a6, masked: false },
        Kc { group: "media", id: "KC_WAKE", label: "Wake", tip: "System Wake", code: 0x00a7, masked: false },
        Kc { group: "media", id: "KC_EXEC", label: "Exec", tip: "Execute", code: 0x0074, masked: false },
        Kc { group: "media", id: "KC_HELP", label: "Help", tip: "", code: 0x0075, masked: false },
        Kc { group: "media", id: "KC_SLCT", label: "Select", tip: "", code: 0x0077, masked: false },
        Kc { group: "media", id: "KC_STOP", label: "Stop", tip: "", code: 0x0078, masked: false },
        Kc { group: "media", id: "KC_AGIN", label: "Again", tip: "", code: 0x0079, masked: false },
        Kc { group: "media", id: "KC_UNDO", label: "Undo", tip: "", code: 0x007a, masked: false },
        Kc { group: "media", id: "KC_CUT", label: "Cut", tip: "", code: 0x007b, masked: false },
        Kc { group: "media", id: "KC_COPY", label: "Copy", tip: "", code: 0x007c, masked: false },
        Kc { group: "media", id: "KC_PSTE", label: "Paste", tip: "", code: 0x007d, masked: false },
        Kc { group: "media", id: "KC_FIND", label: "Find", tip: "", code: 0x007e, masked: false },
        Kc { group: "media", id: "KC_CALC", label: "Calc", tip: "Launch Calculator (Windows)", code: 0x00b2, masked: false },
        Kc { group: "media", id: "KC_MAIL", label: "Mail", tip: "Launch Mail (Windows)", code: 0x00b1, masked: false },
        Kc { group: "media", id: "KC_MSEL", label: "Media
Player", tip: "Launch Media Player (Windows)", code: 0x00af, masked: false },
        Kc { group: "media", id: "KC_MYCM", label: "My
PC", tip: "Launch My Computer (Windows)", code: 0x00b3, masked: false },
        Kc { group: "media", id: "KC_WSCH", label: "Browser
Search", tip: "Browser Search (Windows)", code: 0x00b4, masked: false },
        Kc { group: "media", id: "KC_WHOM", label: "Browser
Home", tip: "Browser Home (Windows)", code: 0x00b5, masked: false },
        Kc { group: "media", id: "KC_WBAK", label: "Browser
Back", tip: "Browser Back (Windows)", code: 0x00b6, masked: false },
        Kc { group: "media", id: "KC_WFWD", label: "Browser
Forward", tip: "Browser Forward (Windows)", code: 0x00b7, masked: false },
        Kc { group: "media", id: "KC_WSTP", label: "Browser
Stop", tip: "Browser Stop (Windows)", code: 0x00b8, masked: false },
        Kc { group: "media", id: "KC_WREF", label: "Browser
Refresh", tip: "Browser Refresh (Windows)", code: 0x00b9, masked: false },
        Kc { group: "media", id: "KC_WFAV", label: "Browser
Fav.", tip: "Browser Favorites (Windows)", code: 0x00ba, masked: false },
        Kc { group: "media", id: "KC_BRIU", label: "Bright.
Up", tip: "Increase the brightness of screen (Laptop)", code: 0x00bd, masked: false },
        Kc { group: "media", id: "KC_BRID", label: "Bright.
Down", tip: "Decrease the brightness of screen (Laptop)", code: 0x00be, masked: false },
        Kc { group: "media", id: "KC_MPRV", label: "Media
Prev", tip: "Previous Track", code: 0x00ac, masked: false },
        Kc { group: "media", id: "KC_MNXT", label: "Media
Next", tip: "Next Track", code: 0x00ab, masked: false },
        Kc { group: "media", id: "KC_MUTE", label: "Mute", tip: "Mute Audio", code: 0x00a8, masked: false },
        Kc { group: "media", id: "KC_VOLD", label: "Vol -", tip: "Volume Down", code: 0x00aa, masked: false },
        Kc { group: "media", id: "KC_VOLU", label: "Vol +", tip: "Volume Up", code: 0x00a9, masked: false },
        Kc { group: "media", id: "KC__VOLDOWN", label: "Vol -
Alt", tip: "Volume Down Alternate", code: 0x0081, masked: false },
        Kc { group: "media", id: "KC__VOLUP", label: "Vol +
Alt", tip: "Volume Up Alternate", code: 0x0080, masked: false },
        Kc { group: "media", id: "KC_MSTP", label: "Media
Stop", tip: "", code: 0x00ad, masked: false },
        Kc { group: "media", id: "KC_MPLY", label: "Media
Play", tip: "Play/Pause", code: 0x00ae, masked: false },
        Kc { group: "media", id: "KC_MRWD", label: "Prev
Track
(macOS)", tip: "Previous Track / Rewind (macOS)", code: 0x00bc, masked: false },
        Kc { group: "media", id: "KC_MFFD", label: "Next
Track
(macOS)", tip: "Next Track / Fast Forward (macOS)", code: 0x00bb, masked: false },
        Kc { group: "media", id: "KC_EJCT", label: "Eject", tip: "Eject (macOS)", code: 0x00b0, masked: false },
        Kc { group: "media", id: "KC_MS_U", label: "Mouse
Up", tip: "Mouse Cursor Up", code: 0x00cd, masked: false },
        Kc { group: "media", id: "KC_MS_D", label: "Mouse
Down", tip: "Mouse Cursor Down", code: 0x00ce, masked: false },
        Kc { group: "media", id: "KC_MS_L", label: "Mouse
Left", tip: "Mouse Cursor Left", code: 0x00cf, masked: false },
        Kc { group: "media", id: "KC_MS_R", label: "Mouse
Right", tip: "Mouse Cursor Right", code: 0x00d0, masked: false },
        Kc { group: "media", id: "KC_BTN1", label: "Mouse
1", tip: "Mouse Button 1", code: 0x00d1, masked: false },
        Kc { group: "media", id: "KC_BTN2", label: "Mouse
2", tip: "Mouse Button 2", code: 0x00d2, masked: false },
        Kc { group: "media", id: "KC_BTN3", label: "Mouse
3", tip: "Mouse Button 3", code: 0x00d3, masked: false },
        Kc { group: "media", id: "KC_BTN4", label: "Mouse
4", tip: "Mouse Button 4", code: 0x00d4, masked: false },
        Kc { group: "media", id: "KC_BTN5", label: "Mouse
5", tip: "Mouse Button 5", code: 0x00d5, masked: false },
        Kc { group: "media", id: "KC_WH_U", label: "Mouse
Wheel
Up", tip: "", code: 0x00d9, masked: false },
        Kc { group: "media", id: "KC_WH_D", label: "Mouse
Wheel
Down", tip: "", code: 0x00da, masked: false },
        Kc { group: "media", id: "KC_WH_L", label: "Mouse
Wheel
Left", tip: "", code: 0x00db, masked: false },
        Kc { group: "media", id: "KC_WH_R", label: "Mouse
Wheel
Right", tip: "", code: 0x00dc, masked: false },
        Kc { group: "media", id: "KC_ACL0", label: "Mouse
Accel
0", tip: "Set mouse acceleration to 0", code: 0x00dd, masked: false },
        Kc { group: "media", id: "KC_ACL1", label: "Mouse
Accel
1", tip: "Set mouse acceleration to 1", code: 0x00de, masked: false },
        Kc { group: "media", id: "KC_ACL2", label: "Mouse
Accel
2", tip: "Set mouse acceleration to 2", code: 0x00df, masked: false },
        Kc { group: "media", id: "KC_LCAP", label: "Locking
Caps", tip: "Locking Caps Lock", code: 0x0082, masked: false },
        Kc { group: "media", id: "KC_LNUM", label: "Locking
Num", tip: "Locking Num Lock", code: 0x0083, masked: false },
        Kc { group: "media", id: "KC_LSCR", label: "Locking
Scroll", tip: "Locking Scroll Lock", code: 0x0084, masked: false },
        Kc { group: "midi_basic", id: "MI_C", label: "ᴹᴵᴰᴵ
C", tip: "Midi send note C", code: 0x7103, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs", label: "ᴹᴵᴰᴵ
C#/Dᵇ", tip: "Midi send note C#/Dᵇ", code: 0x7104, masked: false },
        Kc { group: "midi_basic", id: "MI_D", label: "ᴹᴵᴰᴵ
D", tip: "Midi send note D", code: 0x7105, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds", label: "ᴹᴵᴰᴵ
D#/Eᵇ", tip: "Midi send note D#/Eᵇ", code: 0x7106, masked: false },
        Kc { group: "midi_basic", id: "MI_E", label: "ᴹᴵᴰᴵ
E", tip: "Midi send note E", code: 0x7107, masked: false },
        Kc { group: "midi_basic", id: "MI_F", label: "ᴹᴵᴰᴵ
F", tip: "Midi send note F", code: 0x7108, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs", label: "ᴹᴵᴰᴵ
F#/Gᵇ", tip: "Midi send note F#/Gᵇ", code: 0x7109, masked: false },
        Kc { group: "midi_basic", id: "MI_G", label: "ᴹᴵᴰᴵ
G", tip: "Midi send note G", code: 0x710a, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs", label: "ᴹᴵᴰᴵ
G#/Aᵇ", tip: "Midi send note G#/Aᵇ", code: 0x710b, masked: false },
        Kc { group: "midi_basic", id: "MI_A", label: "ᴹᴵᴰᴵ
A", tip: "Midi send note A", code: 0x710c, masked: false },
        Kc { group: "midi_basic", id: "MI_As", label: "ᴹᴵᴰᴵ
A#/Bᵇ", tip: "Midi send note A#/Bᵇ", code: 0x710d, masked: false },
        Kc { group: "midi_basic", id: "MI_B", label: "ᴹᴵᴰᴵ
B", tip: "Midi send note B", code: 0x710e, masked: false },
        Kc { group: "midi_basic", id: "MI_C_1", label: "ᴹᴵᴰᴵ
C₁", tip: "Midi send note C₁", code: 0x710f, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_1", label: "ᴹᴵᴰᴵ
C#₁/Dᵇ₁", tip: "Midi send note C#₁/Dᵇ₁", code: 0x7110, masked: false },
        Kc { group: "midi_basic", id: "MI_D_1", label: "ᴹᴵᴰᴵ
D₁", tip: "Midi send note D₁", code: 0x7111, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_1", label: "ᴹᴵᴰᴵ
D#₁/Eᵇ₁", tip: "Midi send note D#₁/Eᵇ₁", code: 0x7112, masked: false },
        Kc { group: "midi_basic", id: "MI_E_1", label: "ᴹᴵᴰᴵ
E₁", tip: "Midi send note E₁", code: 0x7113, masked: false },
        Kc { group: "midi_basic", id: "MI_F_1", label: "ᴹᴵᴰᴵ
F₁", tip: "Midi send note F₁", code: 0x7114, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_1", label: "ᴹᴵᴰᴵ
F#₁/Gᵇ₁", tip: "Midi send note F#₁/Gᵇ₁", code: 0x7115, masked: false },
        Kc { group: "midi_basic", id: "MI_G_1", label: "ᴹᴵᴰᴵ
G₁", tip: "Midi send note G₁", code: 0x7116, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_1", label: "ᴹᴵᴰᴵ
G#₁/Aᵇ₁", tip: "Midi send note G#₁/Aᵇ₁", code: 0x7117, masked: false },
        Kc { group: "midi_basic", id: "MI_A_1", label: "ᴹᴵᴰᴵ
A₁", tip: "Midi send note A₁", code: 0x7118, masked: false },
        Kc { group: "midi_basic", id: "MI_As_1", label: "ᴹᴵᴰᴵ
A#₁/Bᵇ₁", tip: "Midi send note A#₁/Bᵇ₁", code: 0x7119, masked: false },
        Kc { group: "midi_basic", id: "MI_B_1", label: "ᴹᴵᴰᴵ
B₁", tip: "Midi send note B₁", code: 0x711a, masked: false },
        Kc { group: "midi_basic", id: "MI_C_2", label: "ᴹᴵᴰᴵ
C₂", tip: "Midi send note C₂", code: 0x711b, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_2", label: "ᴹᴵᴰᴵ
C#₂/Dᵇ₂", tip: "Midi send note C#₂/Dᵇ₂", code: 0x711c, masked: false },
        Kc { group: "midi_basic", id: "MI_D_2", label: "ᴹᴵᴰᴵ
D₂", tip: "Midi send note D₂", code: 0x711d, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_2", label: "ᴹᴵᴰᴵ
D#₂/Eᵇ₂", tip: "Midi send note D#₂/Eᵇ₂", code: 0x711e, masked: false },
        Kc { group: "midi_basic", id: "MI_E_2", label: "ᴹᴵᴰᴵ
E₂", tip: "Midi send note E₂", code: 0x711f, masked: false },
        Kc { group: "midi_basic", id: "MI_F_2", label: "ᴹᴵᴰᴵ
F₂", tip: "Midi send note F₂", code: 0x7120, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_2", label: "ᴹᴵᴰᴵ
F#₂/Gᵇ₂", tip: "Midi send note F#₂/Gᵇ₂", code: 0x7121, masked: false },
        Kc { group: "midi_basic", id: "MI_G_2", label: "ᴹᴵᴰᴵ
G₂", tip: "Midi send note G₂", code: 0x7122, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_2", label: "ᴹᴵᴰᴵ
G#₂/Aᵇ₂", tip: "Midi send note G#₂/Aᵇ₂", code: 0x7123, masked: false },
        Kc { group: "midi_basic", id: "MI_A_2", label: "ᴹᴵᴰᴵ
A₂", tip: "Midi send note A₂", code: 0x7124, masked: false },
        Kc { group: "midi_basic", id: "MI_As_2", label: "ᴹᴵᴰᴵ
A#₂/Bᵇ₂", tip: "Midi send note A#₂/Bᵇ₂", code: 0x7125, masked: false },
        Kc { group: "midi_basic", id: "MI_B_2", label: "ᴹᴵᴰᴵ
B₂", tip: "Midi send note B₂", code: 0x7126, masked: false },
        Kc { group: "midi_basic", id: "MI_C_3", label: "ᴹᴵᴰᴵ
C₃", tip: "Midi send note C₃", code: 0x7127, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_3", label: "ᴹᴵᴰᴵ
C#₃/Dᵇ₃", tip: "Midi send note C#₃/Dᵇ₃", code: 0x7128, masked: false },
        Kc { group: "midi_basic", id: "MI_D_3", label: "ᴹᴵᴰᴵ
D₃", tip: "Midi send note D₃", code: 0x7129, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_3", label: "ᴹᴵᴰᴵ
D#₃/Eᵇ₃", tip: "Midi send note D#₃/Eᵇ₃", code: 0x712a, masked: false },
        Kc { group: "midi_basic", id: "MI_E_3", label: "ᴹᴵᴰᴵ
E₃", tip: "Midi send note E₃", code: 0x712b, masked: false },
        Kc { group: "midi_basic", id: "MI_F_3", label: "ᴹᴵᴰᴵ
F₃", tip: "Midi send note F₃", code: 0x712c, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_3", label: "ᴹᴵᴰᴵ
F#₃/Gᵇ₃", tip: "Midi send note F#₃/Gᵇ₃", code: 0x712d, masked: false },
        Kc { group: "midi_basic", id: "MI_G_3", label: "ᴹᴵᴰᴵ
G₃", tip: "Midi send note G₃", code: 0x712e, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_3", label: "ᴹᴵᴰᴵ
G#₃/Aᵇ₃", tip: "Midi send note G#₃/Aᵇ₃", code: 0x712f, masked: false },
        Kc { group: "midi_basic", id: "MI_A_3", label: "ᴹᴵᴰᴵ
A₃", tip: "Midi send note A₃", code: 0x7130, masked: false },
        Kc { group: "midi_basic", id: "MI_As_3", label: "ᴹᴵᴰᴵ
A#₃/Bᵇ₃", tip: "Midi send note A#₃/Bᵇ₃", code: 0x7131, masked: false },
        Kc { group: "midi_basic", id: "MI_B_3", label: "ᴹᴵᴰᴵ
B₃", tip: "Midi send note B₃", code: 0x7132, masked: false },
        Kc { group: "midi_basic", id: "MI_C_4", label: "ᴹᴵᴰᴵ
C₄", tip: "Midi send note C₄", code: 0x7133, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_4", label: "ᴹᴵᴰᴵ
C#₄/Dᵇ₄", tip: "Midi send note C#₄/Dᵇ₄", code: 0x7134, masked: false },
        Kc { group: "midi_basic", id: "MI_D_4", label: "ᴹᴵᴰᴵ
D₄", tip: "Midi send note D₄", code: 0x7135, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_4", label: "ᴹᴵᴰᴵ
D#₄/Eᵇ₄", tip: "Midi send note D#₄/Eᵇ₄", code: 0x7136, masked: false },
        Kc { group: "midi_basic", id: "MI_E_4", label: "ᴹᴵᴰᴵ
E₄", tip: "Midi send note E₄", code: 0x7137, masked: false },
        Kc { group: "midi_basic", id: "MI_F_4", label: "ᴹᴵᴰᴵ
F₄", tip: "Midi send note F₄", code: 0x7138, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_4", label: "ᴹᴵᴰᴵ
F#₄/Gᵇ₄", tip: "Midi send note F#₄/Gᵇ₄", code: 0x7139, masked: false },
        Kc { group: "midi_basic", id: "MI_G_4", label: "ᴹᴵᴰᴵ
G₄", tip: "Midi send note G₄", code: 0x713a, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_4", label: "ᴹᴵᴰᴵ
G#₄/Aᵇ₄", tip: "Midi send note G#₄/Aᵇ₄", code: 0x713b, masked: false },
        Kc { group: "midi_basic", id: "MI_A_4", label: "ᴹᴵᴰᴵ
A₄", tip: "Midi send note A₄", code: 0x713c, masked: false },
        Kc { group: "midi_basic", id: "MI_As_4", label: "ᴹᴵᴰᴵ
A#₄/Bᵇ₄", tip: "Midi send note A#₄/Bᵇ₄", code: 0x713d, masked: false },
        Kc { group: "midi_basic", id: "MI_B_4", label: "ᴹᴵᴰᴵ
B₄", tip: "Midi send note B₄", code: 0x713e, masked: false },
        Kc { group: "midi_basic", id: "MI_C_5", label: "ᴹᴵᴰᴵ
C₅", tip: "Midi send note C₅", code: 0x713f, masked: false },
        Kc { group: "midi_basic", id: "MI_Cs_5", label: "ᴹᴵᴰᴵ
C#₅/Dᵇ₅", tip: "Midi send note C#₅/Dᵇ₅", code: 0x7140, masked: false },
        Kc { group: "midi_basic", id: "MI_D_5", label: "ᴹᴵᴰᴵ
D₅", tip: "Midi send note D₅", code: 0x7141, masked: false },
        Kc { group: "midi_basic", id: "MI_Ds_5", label: "ᴹᴵᴰᴵ
D#₅/Eᵇ₅", tip: "Midi send note D#₅/Eᵇ₅", code: 0x7142, masked: false },
        Kc { group: "midi_basic", id: "MI_E_5", label: "ᴹᴵᴰᴵ
E₅", tip: "Midi send note E₅", code: 0x7143, masked: false },
        Kc { group: "midi_basic", id: "MI_F_5", label: "ᴹᴵᴰᴵ
F₅", tip: "Midi send note F₅", code: 0x7144, masked: false },
        Kc { group: "midi_basic", id: "MI_Fs_5", label: "ᴹᴵᴰᴵ
F#₅/Gᵇ₅", tip: "Midi send note F#₅/Gᵇ₅", code: 0x7145, masked: false },
        Kc { group: "midi_basic", id: "MI_G_5", label: "ᴹᴵᴰᴵ
G₅", tip: "Midi send note G₅", code: 0x7146, masked: false },
        Kc { group: "midi_basic", id: "MI_Gs_5", label: "ᴹᴵᴰᴵ
G#₅/Aᵇ₅", tip: "Midi send note G#₅/Aᵇ₅", code: 0x7147, masked: false },
        Kc { group: "midi_basic", id: "MI_A_5", label: "ᴹᴵᴰᴵ
A₅", tip: "Midi send note A₅", code: 0x7148, masked: false },
        Kc { group: "midi_basic", id: "MI_As_5", label: "ᴹᴵᴰᴵ
A#₅/Bᵇ₅", tip: "Midi send note A#₅/Bᵇ₅", code: 0x7149, masked: false },
        Kc { group: "midi_basic", id: "MI_B_5", label: "ᴹᴵᴰᴵ
B₅", tip: "Midi send note B₅", code: 0x714a, masked: false },
        Kc { group: "midi_basic", id: "MI_ALLOFF", label: "ᴹᴵᴰᴵ
Notesᵒᶠᶠ", tip: "Midi send all notes OFF", code: 0x7185, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_N2", label: "ᴹᴵᴰᴵ
Oct₋₂", tip: "Midi set octave to -2", code: 0x714b, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_N1", label: "ᴹᴵᴰᴵ
Oct₋₁", tip: "Midi set octave to -1", code: 0x714c, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_0", label: "ᴹᴵᴰᴵ
Oct₀", tip: "Midi set octave to 0", code: 0x714d, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_1", label: "ᴹᴵᴰᴵ
Oct₊₁", tip: "Midi set octave to 1", code: 0x714e, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_2", label: "ᴹᴵᴰᴵ
Oct₊₂", tip: "Midi set octave to 2", code: 0x714f, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_3", label: "ᴹᴵᴰᴵ
Oct₊₃", tip: "Midi set octave to 3", code: 0x7150, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_4", label: "ᴹᴵᴰᴵ
Oct₊₄", tip: "Midi set octave to 4", code: 0x7151, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_5", label: "ᴹᴵᴰᴵ
Oct₊₅", tip: "Midi set octave to 5", code: 0x7152, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_6", label: "ᴹᴵᴰᴵ
Oct₊₆", tip: "Midi set octave to 6", code: 0x7153, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCT_7", label: "ᴹᴵᴰᴵ
Oct₊₇", tip: "Midi set octave to 7", code: 0x7154, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCTD", label: "ᴹᴵᴰᴵ
Octᴰᴺ", tip: "Midi move down an octave", code: 0x7155, masked: false },
        Kc { group: "midi_advanced", id: "MI_OCTU", label: "ᴹᴵᴰᴵ
Octᵁᴾ", tip: "Midi move up an octave", code: 0x7156, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N6", label: "ᴹᴵᴰᴵ
Trans₋₆", tip: "Midi set transposition to -4 semitones", code: 0x7157, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N5", label: "ᴹᴵᴰᴵ
Trans₋₅", tip: "Midi set transposition to -5 semitones", code: 0x7158, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N4", label: "ᴹᴵᴰᴵ
Trans₋₄", tip: "Midi set transposition to -4 semitones", code: 0x7159, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N3", label: "ᴹᴵᴰᴵ
Trans₋₃", tip: "Midi set transposition to -3 semitones", code: 0x715a, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N2", label: "ᴹᴵᴰᴵ
Trans₋₂", tip: "Midi set transposition to -2 semitones", code: 0x715b, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_N1", label: "ᴹᴵᴰᴵ
Trans₋₁", tip: "Midi set transposition to -1 semitones", code: 0x715c, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_0", label: "ᴹᴵᴰᴵ
Trans₀", tip: "Midi set no transposition", code: 0x715d, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_1", label: "ᴹᴵᴰᴵ
Trans₊₁", tip: "Midi set transposition to +1 semitones", code: 0x715e, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_2", label: "ᴹᴵᴰᴵ
Trans₊₂", tip: "Midi set transposition to +2 semitones", code: 0x715f, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_3", label: "ᴹᴵᴰᴵ
Trans₊₃", tip: "Midi set transposition to +3 semitones", code: 0x7160, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_4", label: "ᴹᴵᴰᴵ
Trans₊₄", tip: "Midi set transposition to +4 semitones", code: 0x7161, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_5", label: "ᴹᴵᴰᴵ
Trans₊₅", tip: "Midi set transposition to +5 semitones", code: 0x7162, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNS_6", label: "ᴹᴵᴰᴵ
Trans₊₆", tip: "Midi set transposition to +6 semitones", code: 0x7163, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNSD", label: "ᴹᴵᴰᴵ
Transᴰᴺ", tip: "Midi decrease transposition", code: 0x7164, masked: false },
        Kc { group: "midi_advanced", id: "MI_TRNSU", label: "ᴹᴵᴰᴵ
Transᵁᴾ", tip: "Midi increase transposition", code: 0x7165, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_1", label: "ᴹᴵᴰᴵ
Vel₁", tip: "Midi set velocity to 0", code: 0x7167, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_2", label: "ᴹᴵᴰᴵ
Vel₂", tip: "Midi set velocity to 25", code: 0x7168, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_3", label: "ᴹᴵᴰᴵ
Vel₃", tip: "Midi set velocity to 38", code: 0x7169, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_4", label: "ᴹᴵᴰᴵ
Vel₄", tip: "Midi set velocity to 51", code: 0x716a, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_5", label: "ᴹᴵᴰᴵ
Vel₅", tip: "Midi set velocity to 64", code: 0x716b, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_6", label: "ᴹᴵᴰᴵ
Vel₆", tip: "Midi set velocity to 76", code: 0x716c, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_7", label: "ᴹᴵᴰᴵ
Vel₇", tip: "Midi set velocity to 89", code: 0x716d, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_8", label: "ᴹᴵᴰᴵ
Vel₈", tip: "Midi set velocity to 102", code: 0x716e, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_9", label: "ᴹᴵᴰᴵ
Vel₉", tip: "Midi set velocity to 114", code: 0x716f, masked: false },
        Kc { group: "midi_advanced", id: "MI_VEL_10", label: "ᴹᴵᴰᴵ
Vel₁₀", tip: "Midi set velocity to 127", code: 0x7170, masked: false },
        Kc { group: "midi_advanced", id: "MI_VELD", label: "ᴹᴵᴰᴵ
Velᴰᴺ", tip: "Midi decrease velocity", code: 0x7171, masked: false },
        Kc { group: "midi_advanced", id: "MI_VELU", label: "ᴹᴵᴰᴵ
Velᵁᴾ", tip: "Midi increase velocity", code: 0x7172, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH1", label: "ᴹᴵᴰᴵ
CH₁", tip: "Midi set channel to 1", code: 0x7173, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH2", label: "ᴹᴵᴰᴵ
CH₂", tip: "Midi set channel to 2", code: 0x7174, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH3", label: "ᴹᴵᴰᴵ
CH₃", tip: "Midi set channel to 3", code: 0x7175, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH4", label: "ᴹᴵᴰᴵ
CH₄", tip: "Midi set channel to 4", code: 0x7176, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH5", label: "ᴹᴵᴰᴵ
CH₅", tip: "Midi set channel to 5", code: 0x7177, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH6", label: "ᴹᴵᴰᴵ
CH₆", tip: "Midi set channel to 6", code: 0x7178, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH7", label: "ᴹᴵᴰᴵ
CH₇", tip: "Midi set channel to 7", code: 0x7179, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH8", label: "ᴹᴵᴰᴵ
CH₈", tip: "Midi set channel to 8", code: 0x717a, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH9", label: "ᴹᴵᴰᴵ
CH₉", tip: "Midi set channel to 9", code: 0x717b, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH10", label: "ᴹᴵᴰᴵ
CH₁₀", tip: "Midi set channel to 10", code: 0x717c, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH11", label: "ᴹᴵᴰᴵ
CH₁₁", tip: "Midi set channel to 11", code: 0x717d, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH12", label: "ᴹᴵᴰᴵ
CH₁₂", tip: "Midi set channel to 12", code: 0x717e, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH13", label: "ᴹᴵᴰᴵ
CH₁₃", tip: "Midi set channel to 13", code: 0x717f, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH14", label: "ᴹᴵᴰᴵ
CH₁₄", tip: "Midi set channel to 14", code: 0x7180, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH15", label: "ᴹᴵᴰᴵ
CH₁₅", tip: "Midi set channel to 15", code: 0x7181, masked: false },
        Kc { group: "midi_advanced", id: "MI_CH16", label: "ᴹᴵᴰᴵ
CH₁₆", tip: "Midi set channel to 16", code: 0x7182, masked: false },
        Kc { group: "midi_advanced", id: "MI_CHD", label: "ᴹᴵᴰᴵ
CHᴰᴺ", tip: "Midi decrease channel", code: 0x7183, masked: false },
        Kc { group: "midi_advanced", id: "MI_CHU", label: "ᴹᴵᴰᴵ
CHᵁᴾ", tip: "Midi increase channel", code: 0x7184, masked: false },
        Kc { group: "midi_advanced", id: "MI_SUS", label: "ᴹᴵᴰᴵ
Sust", tip: "Midi Sustain", code: 0x7186, masked: false },
        Kc { group: "midi_advanced", id: "MI_PORT", label: "ᴹᴵᴰᴵ
Port", tip: "Midi Portmento", code: 0x7187, masked: false },
        Kc { group: "midi_advanced", id: "MI_SOST", label: "ᴹᴵᴰᴵ
Sost", tip: "Midi Sostenuto", code: 0x7188, masked: false },
        Kc { group: "midi_advanced", id: "MI_SOFT", label: "ᴹᴵᴰᴵ
SPedal", tip: "Midi Soft Pedal", code: 0x7189, masked: false },
        Kc { group: "midi_advanced", id: "MI_LEG", label: "ᴹᴵᴰᴵ
Legat", tip: "Midi Legato", code: 0x718a, masked: false },
        Kc { group: "midi_advanced", id: "MI_MOD", label: "ᴹᴵᴰᴵ
Modul", tip: "Midi Modulation", code: 0x718b, masked: false },
        Kc { group: "midi_advanced", id: "MI_MODSD", label: "ᴹᴵᴰᴵ
Modulᴰᴺ", tip: "Midi decrease modulation speed", code: 0x718c, masked: false },
        Kc { group: "midi_advanced", id: "MI_MODSU", label: "ᴹᴵᴰᴵ
Modulᵁᴾ", tip: "Midi increase modulation speed", code: 0x718d, masked: false },
        Kc { group: "midi_advanced", id: "MI_BENDD", label: "ᴹᴵᴰᴵ
Bendᴰᴺ", tip: "Midi bend pitch down", code: 0x718e, masked: false },
        Kc { group: "midi_advanced", id: "MI_BENDU", label: "ᴹᴵᴰᴵ
Bendᵁᴾ", tip: "Midi bend pitch up", code: 0x718f, masked: false },
    ],
};
