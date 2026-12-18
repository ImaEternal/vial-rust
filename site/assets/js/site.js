(function () {
  "use strict";
  var $ = function (s, r) { return (r || document).querySelector(s); };
  var $$ = function (s, r) { return Array.prototype.slice.call((r || document).querySelectorAll(s)); };
  var reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  var REPO = "ImaEternal/vial-rust";
  var ICON = function (n, c) { return '<svg class="ico ' + (c || "") + '" aria-hidden="true"><use href="#i-' + n + '"/></svg>'; };
  var wait = function (ms) { return new Promise(function (r) { setTimeout(r, ms); }); };
  var clamp = function (v, a, b) { return Math.max(a, Math.min(b, v)); };

  function el(tag, cls, html) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (html != null) e.innerHTML = html;
    return e;
  }

  function onVisible(node, fn, once) {
    if (!("IntersectionObserver" in window)) { fn(true); return; }
    new IntersectionObserver(function (es, ob) {
      es.forEach(function (e) {
        fn(e.isIntersecting);
        if (once && e.isIntersecting) ob.disconnect();
      });
    }, { threshold: 0.25 }).observe(node);
  }

  var ROWS = [
    [["Esc"], ["! 1"], ["@ 2"], ["# 3"], ["$ 4"], ["% 5"], ["^ 6"], ["& 7"], ["* 8"], ["( 9"], [") 0"], ["_ -"], ["+ ="], ["Bksp", 2], [null, 0.5], ["Vol +"], ["Vol -"]],
    [["Tab", 1.5], ["Q"], ["W"], ["E"], ["R"], ["T"], ["Y"], ["U"], ["I"], ["O"], ["P"], ["{ ["], ["} ]"], ["| \\", 1.5]],
    [["Caps Lock", 1.75], ["A"], ["S"], ["D"], ["F"], ["G"], ["H"], ["J"], ["K"], ["L"], [": ;"], ["\" '"], ["Enter", 2.25]],
    [["LShift", 2.25], ["Z"], ["X"], ["C"], ["V"], ["B"], ["N"], ["M"], ["< ,"], ["> ."], ["? /"], ["RShift", 2.75]],
    [["LCtrl", 1.25], ["LGui", 1.25], ["LAlt", 1.25], ["Space", 6.25], ["RAlt"], ["MO(1)"], ["RCtrl"], ["Left"], ["Down"], ["Right"]]
  ];
  var UNITS = 17.5;
  var FLAT = [];
  ROWS.forEach(function (r, ri) { r.forEach(function (k) { if (k[0] !== null) FLAT.push({ label: k[0], w: k[1] || 1, row: ri }); }); });
  var BASE = FLAT.map(function (k) { return k.label; });
  var IDX = {};
  BASE.forEach(function (l, i) { if (!(l in IDX)) IDX[l] = i; });
  var CHAR = {};
  BASE.forEach(function (l, i) { if (l.length === 3 && l[1] === " ") { CHAR[l[0]] = i; CHAR[l[2]] = i; } else if (l.length === 1) CHAR[l] = i; });
  var TR = "▽";

  function layerMap(pairs) {
    var out = BASE.map(function () { return TR; });
    Object.keys(pairs).forEach(function (k) { if (k in IDX) out[IDX[k]] = pairs[k]; });
    return out;
  }

  function freshLayers() {
    var l1 = { "Esc": "`", "! 1": "F1", "@ 2": "F2", "# 3": "F3", "$ 4": "F4", "% 5": "F5", "^ 6": "F6", "& 7": "F7", "* 8": "F8", "( 9": "F9", ") 0": "F10", "_ -": "F11", "+ =": "F12", "Bksp": "Del", "H": "Left", "J": "Down", "K": "Up", "L": "Right", "MO(1)": "MO(1)", "Vol +": "Bri +", "Vol -": "Bri -" };
    var l2 = { "Q": "RGB", "W": "Hue +", "E": "Hue -", "R": "Sat +", "T": "Sat -", "Y": "Val +", "U": "Val -", "I": "Mode +", "O": "Mode -", "MO(1)": "MO(1)" };
    var l3 = { "Q": "M0", "W": "M1", "E": "M2", "R": "M3", "T": "TD(0)", "Y": "TD(1)", "! 1": "Mode", "@ 2": "Dbg", "# 3": "Light", "$ 4": "Boot", "MO(1)": "MO(1)" };
    return [BASE.slice(), layerMap(l1), layerMap(l2), layerMap(l3)];
  }

  function buildKeys(host, opts) {
    opts = opts || {};
    var inner = el("div", "kb-in");
    var keys = [];
    var i = 0;
    ROWS.forEach(function (r) {
      var row = el("div", "kr");
      r.forEach(function (k) {
        var k_ = el("div", "k");
        k_.style.setProperty("--w", k[1] || 1);
        if (k[0] === null) { k_.classList.add("gap", "xtra"); row.appendChild(k_); return; }
        if (k[0] === "Vol +" || k[0] === "Vol -" || k[0] === "RCtrl") k_.classList.add("xtra");
        var face = el("i");
        k_.appendChild(face);
        if (opts.click) k_.classList.add("click");
        k_.dataset.i = i;
        keys.push({ node: k_, face: face });
        row.appendChild(k_);
        i++;
      });
      inner.appendChild(row);
    });
    inner.style.setProperty("--n", UNITS);
    var wrap = el("div", "kb");
    wrap.appendChild(inner);
    var scroller = el("div", "kbs");
    scroller.appendChild(wrap);
    host.appendChild(scroller);
    return keys;
  }

  function paint(keys, labels) {
    keys.forEach(function (k, i) {
      var t = labels[i];
      if (k.face.textContent !== t) k.face.textContent = t;
      k.node.classList.toggle("tr", t === TR);
      var n = t.length;
      k.node.classList.toggle("small", n > 4 && n <= 6);
      k.node.classList.toggle("tiny", n > 6);
    });
  }

  function code(label) {
    var n = 0;
    for (var i = 0; i < label.length; i++) n = (n * 31 + label.charCodeAt(i)) & 0xffff;
    return ("0000" + n.toString(16).toUpperCase()).slice(-4);
  }

  var PAGES = [["keymap", "Keymap", "keyboard"], ["macros", "Macros", "play"], ["tap", "Tap Dance", "swap"], ["combos", "Combos", "copy"], ["overrides", "Key Overrides", "refresh"], ["altrep", "Alt Repeat", "left"], ["settings", "QMK Settings", "gear"], ["lighting", "Lighting", "sun"], ["tester", "Tester", "pulse"], ["toolbox", "QMK Toolbox", "save"], ["prefs", "Preferences", "gear"]];

  function frame(host, page, notice, opts) {
    opts = opts || {};
    if (opts.side === undefined) opts.side = host.id === "hero-app";
    host.innerHTML = "";
    var win = el("div", "win");
    win.appendChild(el("div", "tb", ICON("logo", "fill logo") + "<b>Vial</b><em>Demo 65%</em><span class=\"grow\"></span><span class=\"chip match\">" + ICON("sun") + "Match system</span><span class=\"wc\">" + ICON("minus") + "</span><span class=\"wc\">" + ICON("x") + "</span>"));
    var body = el("div", "body" + (opts.side === false ? " solo" : ""));
    if (opts.side !== false) {
      var side = el("aside", "side");
      var h = "<h6>Keyboard</h6><span class=\"item dev on\">" + ICON("keyboard") + "Demo keyboard</span><h6>Configure</h6>";
      PAGES.forEach(function (p) { h += "<span class=\"item" + (p[0] === page ? " on" : "") + "\">" + ICON(p[2]) + p[1] + "</span>"; });
      h += "<h6>Files and security</h6><span class=\"item dev\">" + ICON("save") + "Save layout</span><span class=\"item dev\">" + ICON("lock") + "Unlocked · lock now</span>";
      side.innerHTML = h;
      body.appendChild(side);
    }
    var main = el("div", "main");
    main.appendChild(el("div", "notice", ICON(opts.icon || "info") + "<span>" + notice + "</span>"));
    body.appendChild(main);
    win.appendChild(body);
    host.appendChild(win);
    return main;
  }

  function theme() {
    var root = document.documentElement;
    $("#theme").addEventListener("click", function () {
      var t = root.dataset.theme === "dark" ? "light" : "dark";
      root.dataset.theme = t;
      try { localStorage.setItem("theme", t); } catch (e) {}
    });
  }

  function nav() {
    var links = $("#links"), btn = $("#menu");
    btn.addEventListener("click", function () {
      var open = links.classList.toggle("open");
      btn.setAttribute("aria-expanded", open);
    });
    $$("a", links).forEach(function (a) { a.addEventListener("click", function () { links.classList.remove("open"); btn.setAttribute("aria-expanded", "false"); }); });
    var map = {};
    $$("a", links).forEach(function (a) { map[a.getAttribute("href").slice(1)] = a; });
    if ("IntersectionObserver" in window) {
      var ob = new IntersectionObserver(function (es) {
        es.forEach(function (e) {
          if (e.isIntersecting && map[e.target.id]) {
            $$("a", links).forEach(function (a) { a.classList.remove("on"); });
            map[e.target.id].classList.add("on");
          }
        });
      }, { rootMargin: "-45% 0px -50% 0px" });
      Object.keys(map).forEach(function (id) { var s = document.getElementById(id); if (s) ob.observe(s); });
      var top = $("#top");
      new IntersectionObserver(function (es) { if (es[0].isIntersecting) $$("a", links).forEach(function (a) { a.classList.remove("on"); }); }, { threshold: 0.4 }).observe(top);
    }
    if ("IntersectionObserver" in window) {
      var rv = new IntersectionObserver(function (es) {
        es.forEach(function (e) { if (e.isIntersecting) { e.target.classList.add("in"); rv.unobserve(e.target); } });
      }, { threshold: 0.12 });
      $$(".rv").forEach(function (n) { rv.observe(n); });
    } else {
      $$(".rv").forEach(function (n) { n.classList.add("in"); });
    }
  }

  function release() {
    var ua = navigator.userAgent, win = /Windows/i.test(ua), mac = /Mac/i.test(ua) && !/iPhone|iPad/i.test(ua), lin = /Linux/i.test(ua) && !/Android/i.test(ua);
    var dl = $("[data-dl-label]"), meta = $("[data-dl-meta]");
    var base = "https://github.com/" + REPO + "/releases/latest/download/";
    if (win || mac || lin) {
      var file = win ? "Vial-Installer.exe" : mac ? "Vial-macOS.dmg" : "vial-linux-x86_64.tar.gz";
      $$("[data-dl]").forEach(function (a) { a.href = base + file; });
      if (dl) dl.textContent = win ? "Download for Windows" : mac ? "Download for macOS" : "Download for Linux";
      var card = $('[data-os="' + (win ? "windows" : mac ? "macos" : "linux") + '"]');
      if (card) card.classList.add("rec");
    }
    fetch("https://api.github.com/repos/" + REPO + "/releases/latest", { headers: { Accept: "application/vnd.github+json" } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (j) {
        if (!j || !j.tag_name) return;
        if (meta) meta.textContent = j.tag_name + " · " + (win ? "Windows 10/11" : mac ? "macOS 11+" : lin ? "Linux x86-64" : "Windows, macOS and Linux");
        var v = $("#verline");
        if (v) v.innerHTML = "Latest release: <b>" + j.tag_name + "</b>. All releases are on <a href=\"https://github.com/" + REPO + "/releases\" rel=\"noopener\" style=\"text-decoration:underline\">GitHub</a>. After that, Vial updates itself.";
      })
      .catch(function () {});
  }

  var PICK = {
    basic: "A B C D E F G H I J K L M N O P Q R S T U V W X Y Z Enter Esc Bksp Tab Space".split(" "),
    shifted: ["! 1", "@ 2", "# 3", "$ 4", "% 5", "^ 6", "& 7", "* 8", "( 9", ") 0", "_ -", "+ =", "{ [", "} ]", "| \\", ": ;", "\" '", "< ,", "> .", "? /"],
    iso: ["# ~", "| \\", "Int 1", "Int 2", "Int 3", "Int 4", "Int 5"],
    layers: ["MO(0)", "MO(1)", "MO(2)", "MO(3)", "TO(0)", "TO(1)", "TO(2)", "TO(3)", "TG(1)", "TG(2)", "TG(3)", "DF(0)", "OSL(1)", "TT(1)"],
    mods: ["LCtrl", "LShift", "LAlt", "LGui", "RCtrl", "RShift", "RAlt", "RGui"],
    media: ["Mute", "Vol +", "Vol -", "Play", "Next", "Prev", "Stop", "Eject", "Bri +", "Bri -"],
    quantum: ["Reset", "Debug", "Clear EEPROM", "Swap Alt", "Swap Ctl", "NKRO", "Grave Esc", "Leader"],
    lighting: ["RGB Tog", "RGB Mod", "RGB Rmod", "Hue +", "Hue -", "Sat +", "Sat -", "Val +", "Val -", "Speed +", "Speed -"],
    boot: ["Reset", "DFU", "Eeprom", "Reboot"],
    special: ["No", "Trans", "Menu", "Pause", "PrtSc", "ScrLk", "Ins", "Home", "End", "PgUp", "PgDn"],
    midi: ["Oct +", "Oct -", "Note C", "Note D", "Note E", "Note F"],
    macros: ["M0", "M1", "M2", "M3", "M4", "M5", "M6", "M7"],
    td: ["TD(0)", "TD(1)", "TD(2)", "TD(3)"],
    custom: ["Mode", "Dbg", "Light", "Boot", "Flash", "Sleep"]
  };
  var GROUPS = [["basic", "Basic"], ["shifted", "Shifted"], ["iso", "ISO/JIS"], ["layers", "Layers"], ["mods", "Modifiers"], ["media", "Media"], ["quantum", "Quantum"], ["lighting", "Lighting"], ["boot", "Boot"], ["special", "Special"], ["midi", "MIDI"], ["macros", "Macros"], ["td", "Tap Dance"], ["custom", "Custom"], ["any", "Any"], ["uc", "Use cases"]];
  var COMBINE = ["Ctrl", "Shift", "Alt", "Win", "Right side", "Held together", "Hold for modifier (Mod-Tap)", "Hold for layer (Layer-Tap)"];

  var USE_CASES = [
    ["Arrow keys on H J K L", "Vim-style cursor movement while this layer is held.", { H: "Left", J: "Down", K: "Up", L: "Right" }],
    ["Number pad on the right hand", "U I O, J K L and M , . become 7 8 9, 4 5 6 and 1 2 3.", { U: "7", I: "8", O: "9", J: "4", K: "5", L: "6", M: "1", "< ,": "2", "> .": "3" }],
    ["Media keys on the F row", "F1 to F8 control volume, playback and brightness.", { "! 1": "Mute", "@ 2": "Vol -", "# 3": "Vol +", "$ 4": "Prev", "% 5": "Play", "^ 6": "Next", "& 7": "Bri -", "* 8": "Bri +" }],
    ["Gaming: turn off the Windows keys", "The Windows key sends nothing on this layer.", { LGui: "No" }],
    ["Caps Lock becomes Ctrl", "Handy for Emacs and shortcut fans.", { "Caps Lock": "LCtrl" }],
    ["Caps Lock becomes Escape", "Escape on the home row, for Vim.", { "Caps Lock": "Esc" }]
  ];

  function chipBtn(parent, html, on, fn, cls) {
    var c = el("button", "chip" + (cls ? " " + cls : "") + (on ? " on" : ""), html);
    c.type = "button";
    c.addEventListener("click", function () { fn(c); });
    parent.appendChild(c);
    return c;
  }

  function keymapDemo(host, opts) {
    opts = opts || {};
    var layers = freshLayers();
    var saved = layers.map(function (l) { return l.slice(); });
    var st = { layer: 0, sel: null, group: "basic", armed: 0, mods: {}, any: "" };
    var main = frame(host, "keymap", "Showing the demo keyboard. Plug in a Vial keyboard to edit a real one. Click any key to try it.", opts.frame);
    var bar = el("div", "bar");
    var layerChips = el("div", "chips");
    var tools = el("div", "chips");
    bar.appendChild(layerChips);
    bar.appendChild(el("span", "gap"));
    bar.appendChild(tools);
    var hint = el("div", "hint", "Arrow keys move between keys. Esc to go back.");
    var board = el("div");
    var keys = buildKeys(board, { click: true });
    var sends = el("div", "sends");
    var panel = el("div", "panel");
    main.appendChild(bar);
    main.appendChild(hint);
    main.appendChild(board);
    main.appendChild(sends);
    main.appendChild(panel);

    for (var i = 0; i < 4; i++) {
      (function (n) { chipBtn(layerChips, "Layer " + n, false, function () { st.layer = n; draw(true); }); })(i);
    }
    var clip = null;
    function tool(icon, text, fn) {
      var b = el("button", "chip", ICON(icon) + "<span>" + text + "</span>");
      b.type = "button";
      b.setAttribute("aria-label", text);
      b.addEventListener("click", function () { fn(b); });
      tools.appendChild(b);
    }
    tool("copy", "Copy layer", function () { clip = layers[st.layer].slice(); sends.textContent = "Layer " + st.layer + " copied."; });
    tool("paste", "Paste layer", function () { if (clip) { layers[st.layer] = clip.slice(); draw(true); } });
    tool("refresh", "Reset layer", function (b) {
      var span = b.querySelector("span");
      if (!st.armed) {
        st.armed = 1;
        span.textContent = "Sure? Click again";
        b.classList.add("on");
        setTimeout(function () { st.armed = 0; span.textContent = "Reset layer"; b.classList.remove("on"); }, 3500);
        return;
      }
      st.armed = 0;
      span.textContent = "Reset layer";
      b.classList.remove("on");
      layers[st.layer] = saved[st.layer].slice();
      draw(true);
    });

    board.addEventListener("click", function (e) {
      var k = e.target.closest(".k");
      if (!k || k.classList.contains("gap")) return;
      st.sel = +k.dataset.i;
      draw(false);
    });

    function setKey(i, label) {
      layers[st.layer][i] = label;
      var k = keys[i].node;
      k.classList.remove("swap");
      void k.offsetWidth;
      k.classList.add("swap");
    }

    function withMods(name) {
      var m = Object.keys(st.mods).filter(function (x) { return st.mods[x]; });
      return m.length ? m.join("+") + "+" + name : name;
    }

    function parse(t) {
      t = t.trim();
      if (!t) return null;
      var m = /^(?:KC_)?([A-Z0-9]+)$/i.exec(t);
      if (m) return CHAR[m[1].toUpperCase()] != null ? BASE[CHAR[m[1].toUpperCase()]] : m[1].toUpperCase();
      if (/^0x[0-9a-f]{1,4}$/i.test(t)) return "0x" + t.slice(2).toUpperCase();
      if (/^[A-Z_]+\(.*\)$/i.test(t)) return t.replace(/KC_/gi, "").replace(/\s+/g, "");
      return null;
    }

    function panelHtml() {
      panel.innerHTML = "";
      panel.appendChild(el("h5", "", ICON("keyboard") + "Choose a key"));
      var g = el("div", "chips");
      GROUPS.forEach(function (x) { chipBtn(g, x[1], st.group === x[0], function () { st.group = x[0]; panelHtml(); }); });
      panel.appendChild(g);
      var comb = el("div", "chips combine");
      comb.appendChild(el("span", "hint", "Combine with"));
      COMBINE.forEach(function (n, i) {
        chipBtn(comb, n, !!st.mods[n], function (b) { if (i < 4) { st.mods[n] = !st.mods[n]; b.classList.toggle("on", !!st.mods[n]); } }, "sm");
      });
      panel.appendChild(comb);
      if (st.group === "uc") {
        var uc = el("div", "uc");
        USE_CASES.forEach(function (u) {
          var b = el("button", "", "<b>" + u[0] + "</b><span>" + u[1] + " Applies to the layer selected above.</span>");
          b.type = "button";
          b.addEventListener("click", function () {
            Object.keys(u[2]).forEach(function (key) { if (key in IDX) setKey(IDX[key], u[2][key]); });
            draw(false);
            sends.innerHTML = "Applied <b>" + u[0] + "</b> to Layer " + st.layer + ".";
          });
          uc.appendChild(b);
        });
        panel.appendChild(uc);
        return;
      }
      if (st.group === "any") {
        panel.appendChild(el("div", "hint", "Type any QMK keycode, for example KC_A, LT(1, KC_SPC), LSFT(KC_1), MT(MOD_LCTL, KC_ESC), TD(2) or 0x5C00."));
        var row = el("div", "row");
        var inp = el("input", "field");
        inp.type = "text";
        inp.value = st.any;
        inp.placeholder = "KC_A";
        inp.setAttribute("aria-label", "Any QMK keycode");
        var res = el("span", "hint");
        var go = chipBtn(row, "Use this key", true, function () {
          var l = parse(inp.value);
          if (l == null) return;
          if (st.sel == null) st.sel = IDX.A;
          setKey(st.sel, l);
          draw(false);
          sends.innerHTML = "Layer " + st.layer + " key now sends <b>" + l + "</b> (0x" + code(l) + ")";
        });
        go.style.display = "none";
        row.insertBefore(inp, go);
        row.appendChild(res);
        inp.addEventListener("input", function () {
          st.any = inp.value;
          var l = parse(inp.value);
          go.style.display = l == null ? "none" : "";
          res.textContent = l == null ? (inp.value ? "Not a keycode Vial knows yet" : "") : "Sends " + l + " (0x" + code(l) + ")";
        });
        panel.appendChild(row);
        return;
      }
      var grid = el("div", "grid");
      PICK[st.group].forEach(function (name) {
        var b = el("button", "opt", name);
        b.type = "button";
        b.addEventListener("click", function () {
          if (st.sel == null) st.sel = IDX.A;
          var label = st.group === "basic" || st.group === "shifted" ? withMods(name) : name;
          setKey(st.sel, label);
          draw(false);
          sends.innerHTML = "Layer " + st.layer + " key now sends <b>" + label + "</b> (0x" + code(label) + ")";
        });
        grid.appendChild(b);
      });
      panel.appendChild(grid);
    }

    function draw(announce) {
      paint(keys, layers[st.layer]);
      $$(".chip", layerChips).forEach(function (c, i) { c.classList.toggle("on", i === st.layer); });
      keys.forEach(function (k, i) { k.node.classList.toggle("sel", i === st.sel); });
      if (announce) sends.textContent = "";
      else if (st.sel != null && !sends.textContent) sends.innerHTML = "This key sends <b>" + (layers[st.layer][st.sel] || "nothing") + "</b> right now.";
    }
    panelHtml();
    draw(false);
  }

  function stackDemo(host) {
    var layers = freshLayers();
    var st = { top: 1, rz: -28, rx: 58 };
    var main = frame(host, "keymap", "Showing the demo keyboard.", { side: false });
    var bar = el("div", "bar");
    var chips = el("div", "chips");
    for (var i = 0; i < 4; i++) {
      (function (n) { chipBtn(chips, "Layer " + n, false, function () { st.top = n; draw(); }); })(i);
    }
    bar.appendChild(chips);
    bar.appendChild(el("span", "gap"));
    var toggles = el("div", "chips");
    toggles.appendChild(el("span", "chip", ICON("square") + "2D"));
    toggles.appendChild(el("span", "chip on", ICON("cube") + "3D"));
    bar.appendChild(toggles);
    main.appendChild(bar);
    main.appendChild(el("div", "hint", "Drag empty space to turn the board. Arrow keys move between keys."));
    var stage = el("div", "stack3d");
    var scene = el("div", "scene");
    stage.appendChild(scene);
    main.appendChild(stage);
    var planes = [];
    for (var p = 3; p >= 0; p--) {
      var pl = el("div", "plane");
      pl.style.setProperty("--i", 3 - p);
      pl.appendChild(el("span", "lab", "Layer " + p));
      var keys = buildKeys(pl, {});
      paint(keys, layers[p]);
      planes[p] = pl;
      scene.appendChild(pl);
    }
    function draw() {
      $$(".chip", chips).forEach(function (c, i) { c.classList.toggle("on", i === st.top); });
      planes.forEach(function (pl, i) { pl.classList.toggle("top", i === st.top); });
    }
    function pose() {
      stage.style.setProperty("--rz", st.rz + "deg");
      stage.style.setProperty("--rx", st.rx + "deg");
    }
    var down = null;
    stage.addEventListener("pointerdown", function (e) {
      down = { x: e.clientX, y: e.clientY, rz: st.rz, rx: st.rx };
      stage.classList.add("drag");
      stage.setPointerCapture(e.pointerId);
      clearInterval(auto);
    });
    stage.addEventListener("pointermove", function (e) {
      if (!down) return;
      st.rz = down.rz + (e.clientX - down.x) * 0.35;
      st.rx = clamp(down.rx - (e.clientY - down.y) * 0.3, 20, 80);
      pose();
    });
    function up() { down = null; stage.classList.remove("drag"); }
    stage.addEventListener("pointerup", up);
    stage.addEventListener("pointercancel", up);
    var auto = null;
    onVisible(host, function (v) {
      clearInterval(auto);
      if (v && !reduce) auto = setInterval(function () { if (!down) { st.top = (st.top + 1) % 4; draw(); } }, 2600);
    });
    pose();
    draw();
  }

  var ALIAS = { " ": "Space", "Backspace": "Bksp", "CapsLock": "Caps Lock", "ArrowLeft": "Left", "ArrowDown": "Down", "ArrowRight": "Right", "Escape": "Esc" };
  function sideIdx(name, loc) { return IDX[(loc === 2 ? "R" : "L") + name]; }

  function testerDemo(host) {
    var main = frame(host, "tester", "Press keys on your keyboard. Each key you press lights up here.", { icon: "pulse" });
    var mode = 0, lit = {}, recent = [], touched = false, focused = false, vis = false;
    var bar = el("div", "bar");
    var chips = el("div", "chips");
    chipBtn(chips, ICON("keyboard") + "Typing test", true, function () { setMode(0); });
    chipBtn(chips, ICON("pulse") + "Switch test", false, function () { setMode(1); });
    var count = el("span", "hint", "0 of " + BASE.length + " keys seen");
    var clear = el("button", "chip", ICON("refresh") + "Clear");
    clear.type = "button";
    bar.appendChild(chips);
    bar.appendChild(el("span", "gap"));
    bar.appendChild(count);
    bar.appendChild(clear);
    main.appendChild(bar);
    var area = el("div", "tarea");
    area.tabIndex = 0;
    area.setAttribute("aria-label", "Typing test area");
    var keys = buildKeys(area, { click: true });
    paint(keys, BASE);
    main.appendChild(area);
    var rec = el("div", "recent", "<span class=\"hint\">RECENT</span><span data-r></span>");
    main.appendChild(rec);
    var tip = el("div", "hint", "Click the keyboard, then type. Keys stay lit until you clear them.");
    main.appendChild(tip);
    function setMode(i) {
      mode = i;
      $$(".chip", chips).forEach(function (x, j) { x.classList.toggle("on", j === i); });
      tip.textContent = i ? "The switch test reads the keyboard's own matrix and needs a real, unlocked keyboard, so it is off in this demo." : "Click the keyboard, then type. Keys stay lit until you clear them.";
    }
    function show() {
      count.textContent = Object.keys(lit).length + " of " + BASE.length + " keys seen";
      var r = $("[data-r]", rec);
      r.innerHTML = "";
      recent.slice(-10).forEach(function (l) { r.appendChild(el("span", "slot", l.toUpperCase())); });
    }
    function light(i) {
      if (mode || i == null) return;
      lit[i] = 1;
      keys[i].node.classList.add("lit");
      recent.push(BASE[i]);
      show();
    }
    clear.addEventListener("click", function () {
      lit = {};
      recent = [];
      keys.forEach(function (k) { k.node.classList.remove("lit"); });
      show();
    });
    area.addEventListener("click", function (e) {
      var k = e.target.closest(".k");
      if (k && !k.classList.contains("gap")) { touched = true; light(+k.dataset.i); }
    });
    function find(e) {
      var k = e.key;
      if (k === "Shift") return sideIdx("Shift", e.location);
      if (k === "Control") return sideIdx("Ctrl", e.location);
      if (k === "Alt") return sideIdx("Alt", e.location);
      if (k === "Meta") return sideIdx("Gui", e.location);
      if (ALIAS[k]) return IDX[ALIAS[k]];
      if (k === "Enter" || k === "Tab") return IDX[k];
      if (k.length === 1) return CHAR[k.toUpperCase()] != null ? CHAR[k.toUpperCase()] : CHAR[k];
      return null;
    }
    area.addEventListener("focus", function () { focused = true; });
    area.addEventListener("blur", function () { focused = false; });
    document.addEventListener("keydown", function (e) {
      if (!focused || mode || e.metaKey) return;
      var i = find(e);
      if (i != null) { touched = true; e.preventDefault(); light(i); }
    });
    onVisible(host, function (v) { vis = v; });
    (async function demo() {
      var word = "VIAL RUST".split("");
      while (!touched) {
        await wait(1200);
        if (!vis || reduce) continue;
        for (var c = 0; c < word.length && !touched; c++) {
          light(word[c] === " " ? IDX.Space : CHAR[word[c]]);
          await wait(240);
        }
        await wait(1600);
        if (!touched) clear.click();
      }
    })();
  }

  var SAMPLE = "Hello from my keyboard! Thanks for your email. I will get back to you shortly.";

  function macroDemo(host) {
    var main = frame(host, "macros", "Build a macro from text, key presses and delays, then press Save macros.", { icon: "play" });
    var TOTAL = 512;
    var macros = [[{ t: "text", v: "hello" }, { t: "tap", v: ["Enter"] }], [], [], []];
    var cur = 0, dirty = false;
    var wrap = el("div", "mwrap");
    var listEl = el("div", "mlist");
    var panel = el("div", "mpanel");
    var screen = el("div", "screen");
    wrap.appendChild(listEl);
    wrap.appendChild(panel);
    main.appendChild(wrap);

    function size(steps) {
      return steps.reduce(function (n, s) { return n + (s.t === "text" ? s.v.length : s.t === "wait" ? 3 : 2 + s.v.length * 2); }, 0) + (steps.length ? 1 : 0);
    }
    function refreshMeter() {
      var n = size(macros[cur]);
      $(".used", panel).textContent = n + " of " + TOTAL + " bytes used";
      var m = $(".meter", panel);
      m.classList.toggle("over", n > TOTAL);
      $("i", m).style.width = Math.min(100, n / TOTAL * 100) + "%";
    }
    function render() {
      var steps = macros[cur];
      listEl.innerHTML = "";
      macros.forEach(function (m, i) {
        chipBtn(listEl, "Macro " + i + (i === cur && dirty ? " •" : ""), i === cur, function () { cur = i; render(); }, "wide");
      });
      panel.innerHTML = "";
      var head = el("div", "mhead", "<b>Macro " + cur + " <span class=\"mut\">(use M" + cur + " in the Keymap)</span></b><span class=\"mut used\"></span>");
      panel.appendChild(head);
      panel.appendChild(el("div", "meter", "<i></i>"));
      var list = el("div", "mac");
      steps.forEach(function (s, i) {
        var row = el("div", "act");
        var kind = { text: ["text", "Type text"], tap: ["keyboard", "Tap keys"], down: ["keyboard", "Hold down"], up: ["keyboard", "Release"], wait: ["clock", "Wait"] }[s.t];
        row.appendChild(el("div", "nm", ICON(kind[0]) + kind[1]));
        if (s.t === "text") {
          var ta = el("input", "field");
          ta.type = "text";
          ta.value = s.v;
          ta.setAttribute("aria-label", "Text to type");
          ta.addEventListener("input", function () { s.v = ta.value; dirty = true; refreshMeter(); });
          row.appendChild(ta);
        } else if (s.t === "wait") {
          var w = el("div", "keysrow");
          var v = el("span", "slot big", s.v + " ms");
          var m = el("button", "rb", "−"), p = el("button", "rb", "+");
          m.type = p.type = "button";
          m.setAttribute("aria-label", "Shorter wait");
          p.setAttribute("aria-label", "Longer wait");
          m.addEventListener("click", function () { s.v = clamp(s.v - 100, 0, 5000); v.textContent = s.v + " ms"; dirty = true; });
          p.addEventListener("click", function () { s.v = clamp(s.v + 100, 0, 5000); v.textContent = s.v + " ms"; dirty = true; });
          w.appendChild(m);
          w.appendChild(v);
          w.appendChild(p);
          row.appendChild(w);
        } else {
          var kr = el("div", "keysrow");
          s.v.forEach(function (k, ki) {
            var col = el("div", "kcol", "<span class=\"hint\">Key " + (ki + 1) + "</span>");
            col.appendChild(el("span", "slot big", k));
            kr.appendChild(col);
          });
          var add = el("button", "chip", "+ Key");
          add.type = "button";
          add.addEventListener("click", function () { if (s.v.length < 6) { s.v.push(["Tab", "Enter", "V", "C", "A", "S"][s.v.length % 6]); dirty = true; render(); } });
          var last = el("button", "chip", "− Last key");
          last.type = "button";
          last.addEventListener("click", function () { s.v.pop(); dirty = true; render(); });
          kr.appendChild(add);
          kr.appendChild(last);
          row.appendChild(kr);
        }
        var x = el("button", "x", "×");
        x.type = "button";
        x.setAttribute("aria-label", "Remove step");
        x.addEventListener("click", function () { steps.splice(i, 1); dirty = true; render(); });
        row.appendChild(x);
        list.appendChild(row);
      });
      panel.appendChild(list);
      var adds = el("div", "chips");
      adds.style.marginTop = "12px";
      function add(icon, text, mk) { chipBtn(adds, ICON(icon) + "<span>" + text + "</span>", false, function () { steps.push(mk()); dirty = true; render(); }); }
      add("text", "Text", function () { return { t: "text", v: "" }; });
      add("keyboard", "Tap keys", function () { return { t: "tap", v: ["Enter"] }; });
      add("keyboard", "Hold down", function () { return { t: "down", v: ["LShift"] }; });
      add("keyboard", "Release", function () { return { t: "up", v: ["LShift"] }; });
      add("clock", "Wait", function () { return { t: "wait", v: 100 }; });
      chipBtn(adds, ICON("paste") + "<span>Paste as text</span>", false, async function () {
        var text = "";
        try { text = await navigator.clipboard.readText(); } catch (e) { text = ""; }
        text = (text || "").replace(/[\u0000-\u0008\u000b-\u001f]/g, "");
        steps.push({ t: "text", v: (text || SAMPLE).slice(0, 120) });
        dirty = true;
        render();
      });
      panel.appendChild(adds);
      var acts = el("div", "chips");
      acts.style.marginTop = "8px";
      chipBtn(acts, ICON("save") + "<span>Save macros</span>", true, function () { dirty = false; render(); });
      chipBtn(acts, ICON("left") + "<span>Undo changes</span>", false, function () { macros[cur] = cur === 0 ? [{ t: "text", v: "hello" }, { t: "tap", v: ["Enter"] }] : []; dirty = false; render(); });
      chipBtn(acts, ICON("play") + "<span>Run macro</span>", false, async function (b) {
        if (b.dataset.busy) return;
        b.dataset.busy = 1;
        screen.textContent = "";
        for (var i = 0; i < steps.length; i++) {
          var s = steps[i];
          if (s.t === "text") { for (var c = 0; c < s.v.length; c++) { screen.textContent += s.v[c]; await wait(reduce ? 0 : 28); } }
          else if (s.t === "wait") await wait(Math.min(s.v, 500));
          else { screen.textContent += "[" + (s.t === "up" ? "release " : s.t === "down" ? "hold " : "") + s.v.join("+") + "]"; await wait(240); }
        }
        delete b.dataset.busy;
      });
      panel.appendChild(acts);
      panel.appendChild(screen);
      refreshMeter();
    }
    render();
  }

  function hsv(h, s, v) {
    var f = function (n) { var k = (n + h / 60) % 6; return v - v * s * Math.max(0, Math.min(k, 4 - k, 1)); };
    return [Math.round(f(5) * 255), Math.round(f(3) * 255), Math.round(f(1) * 255)];
  }

  function lightDemo(host) {
    var main = frame(host, "lighting", "Showing the demo keyboard.");
    var MAX = 200;
    var st = { fx: 2, bright: 160, speed: 128, sat: 255, hue: 128 };
    var FX = ["Disable", "Direct Control", "Solid Color", "Alphas Mods", "Gradient Up Down", "Gradient Left Right", "Breathing", "Rainbow Swirl"];
    var panel = el("div", "panel lpanel");
    main.appendChild(panel);
    panel.appendChild(el("div", "sec first", "Effect"));
    var fxs = el("div", "chips");
    FX.forEach(function (n, i) { chipBtn(fxs, n, false, function () { st.fx = i; sync(); }); });
    panel.appendChild(fxs);
    var ctrls = el("div");
    panel.appendChild(ctrls);
    function stepper(label, key, step, max, scale) {
      var row = el("div", "ctl");
      row.appendChild(el("label", "", label));
      var m = el("button", "rb", "−"), p = el("button", "rb", "+");
      m.type = p.type = "button";
      m.setAttribute("aria-label", "Less " + label);
      p.setAttribute("aria-label", "More " + label);
      var track = el("div", "track", "<i></i>");
      if (scale) track.appendChild(el("u"));
      var val = el("span", "val");
      m.addEventListener("click", function () { st[key] = clamp(st[key] - step, 0, max); sync(); });
      p.addEventListener("click", function () { st[key] = clamp(st[key] + step, 0, max); sync(); });
      row.appendChild(m);
      row.appendChild(track);
      row.appendChild(p);
      row.appendChild(val);
      ctrls.appendChild(row);
      return function () {
        $("i", track).style.width = st[key] / 255 * 100 + "%";
        if (scale) $("u", track).style.left = max / 255 * 100 + "%";
        val.textContent = st[key];
      };
    }
    var upB = stepper("Brightness", "bright", 16, MAX, true);
    var upS = stepper("Speed", "speed", 16, 255, false);
    var upC = stepper("Colour strength", "sat", 16, 255, false);
    var swRow = el("div", "ctl");
    swRow.appendChild(el("label", "", "Colour"));
    var sw = el("div", "sw");
    for (var n = 0; n < 12; n++) {
      (function (h) {
        var b = el("button");
        b.type = "button";
        b.setAttribute("aria-label", "Colour " + h);
        b.style.background = "rgb(" + hsv(h, 1, 1).join(",") + ")";
        b.addEventListener("click", function () { st.hue = Math.round(h / 360 * 255); sync(); });
        sw.appendChild(b);
      })(n * 30);
    }
    swRow.appendChild(sw);
    ctrls.appendChild(swRow);
    var board = el("div");
    board.style.marginTop = "14px";
    var keys = buildKeys(board, {});
    paint(keys, BASE);
    keys.forEach(function (k) { k.node.classList.add("glow"); });
    panel.appendChild(board);
    panel.appendChild(el("div", "note", "This board reports a maximum brightness of <b>" + MAX + "</b>. The slider stops at the green mark and nothing above it is written."));
    function sync() {
      $$(".chip", fxs).forEach(function (c, i) { c.classList.toggle("on", i === st.fx); });
      $$("button", sw).forEach(function (b, i) { b.classList.toggle("on", Math.abs(Math.round(i * 30 / 360 * 255) - st.hue) < 8); });
      upB();
      upS();
      upC();
    }
    sync();
    var vis = false, t0 = performance.now();
    onVisible(host, function (v) { vis = v; });
    function tick(now) {
      requestAnimationFrame(tick);
      if (!vis) return;
      var t = (now - t0) / 1000, sp = st.speed / 128, v = Math.min(st.bright, MAX) / 255, sat = st.sat / 255, H = st.hue / 255 * 360;
      keys.forEach(function (k, i) {
        var f = FLAT[i], x = i % 14 / 14, y = f.row / 4, h = H, val = v;
        if (st.fx === 0) val = 0;
        else if (st.fx === 1) { val = i % 3 === 0 ? v : v * 0.25; h = (H + i * 7) % 360; }
        else if (st.fx === 3) val = /^[A-Z]$/.test(f.label) ? v * 0.3 : v;
        else if (st.fx === 4) h = (H + y * 120) % 360;
        else if (st.fx === 5) h = (H + x * 120) % 360;
        else if (st.fx === 6) val = v * (0.5 + 0.5 * Math.sin(t * 2 * sp));
        else if (st.fx === 7) h = (x * 360 + t * 70 * sp) % 360;
        k.node.style.setProperty("--g", "rgb(" + hsv(h, sat, Math.max(0.03, val * 1.3)).join(",") + ")");
      });
    }
    if (!reduce) requestAnimationFrame(tick);
    else keys.forEach(function (k) { k.node.style.setProperty("--g", "rgb(" + hsv(st.hue / 255 * 360, 1, 0.5).join(",") + ")"); });
  }

  function tapDemo(host) {
    var main = frame(host, "tap", "Showing the demo keyboard.");
    var cur = 0, slot = 0, term = 200;
    var TD = [["A", "LShift", "B", ""], ["Esc", "LCtrl", "Caps Lock", ""], ["M0", "", "", ""], ["", "", "", ""]];
    var NAMES = ["Tap once", "Hold", "Tap twice", "Tap, then hold"];
    var wrap = el("div", "mwrap");
    var list = el("div", "mlist");
    var pane = el("div", "mpanel");
    wrap.appendChild(list);
    wrap.appendChild(pane);
    main.appendChild(wrap);
    function render() {
      list.innerHTML = "";
      TD.forEach(function (t, i) { chipBtn(list, "Tap dance " + i, i === cur, function () { cur = i; slot = 0; render(); }, "wide"); });
      pane.innerHTML = "<div class=\"mhead\"><b>Tap dance " + cur + "</b></div><p class=\"hint\" style=\"margin:6px 0 14px\">One key, up to four actions, depending on how you tap or hold it. Click a box, then pick a key below. Use TD(n) in the Keymap to put this on a key.</p>";
      var row = el("div", "tdrow");
      NAMES.forEach(function (n, i) {
        var c = el("button", "tdslot" + (i === slot ? " on" : ""), "<span class=\"hint\">" + n + "</span><span class=\"slot big\">" + (TD[cur][i] || "&nbsp;") + "</span>");
        c.type = "button";
        c.addEventListener("click", function () { slot = i; render(); });
        row.appendChild(c);
      });
      pane.appendChild(row);
      var t = el("div", "ctl");
      t.innerHTML = "<label style=\"width:auto\">Tap window: " + term + " ms</label>";
      var m = el("button", "rb", "−"), p = el("button", "rb", "+");
      m.type = p.type = "button";
      m.addEventListener("click", function () { term = clamp(term - 10, 50, 500); render(); });
      p.addEventListener("click", function () { term = clamp(term + 10, 50, 500); render(); });
      t.appendChild(m);
      t.appendChild(p);
      pane.appendChild(t);
      var picks = el("div", "grid");
      picks.style.marginTop = "14px";
      ["A", "B", "C", "Esc", "Enter", "LShift", "LCtrl", "LAlt", "Caps Lock", "Space", "MO(1)", "M0"].forEach(function (k) {
        var b = el("button", "opt", k);
        b.type = "button";
        b.addEventListener("click", function () { TD[cur][slot] = k; render(); });
        picks.appendChild(b);
      });
      pane.appendChild(picks);
    }
    render();
  }

  function peekDemo(host) {
    host.innerHTML = "";
    var desk = el("div", "desk");
    var ctl = el("div", "deskctl");
    var st = { follow: 0, layer: 0 };
    var layers = freshLayers();
    ["Base layer", "Follow layers"].forEach(function (n, i) {
      chipBtn(ctl, n, i === 0, function () {
        st.follow = i;
        $$(".chip", ctl).forEach(function (x, j) { x.classList.toggle("on", j === i); });
      }, "sm");
    });
    var word = el("div", "deskword");
    var peek = el("div", "peek off");
    var keys = buildKeys(peek, {});
    paint(keys, BASE);
    var task = el("div", "task", "<i></i><i></i><i></i><i></i><span class=\"tray\">" + ICON("logo", "fill") + "<span>12:04</span></span>");
    desk.appendChild(ctl);
    desk.appendChild(word);
    desk.appendChild(peek);
    desk.appendChild(task);
    host.appendChild(desk);
    var vis = false;
    onVisible(host, function (v) { vis = v; });
    var script = ["HELLO", "VIAL", "KEYS", "TYPE"];
    (async function loop() {
      var n = 0;
      while (true) {
        await wait(900);
        if (!vis || reduce) continue;
        if (st.follow) { st.layer = (st.layer + 1) % 4; paint(keys, layers[st.layer]); }
        else paint(keys, BASE);
        peek.classList.remove("off");
        var w = script[n++ % script.length], typed = "";
        for (var i = 0; i < w.length; i++) {
          var key = w[i];
          var l = layers[st.layer];
          var idx = st.follow && l.indexOf(key) >= 0 ? l.indexOf(key) : CHAR[key];
          if (idx != null) {
            keys[idx].node.classList.add("lit");
            (function (k) { setTimeout(function () { k.node.classList.remove("lit"); }, 380); })(keys[idx]);
          }
          typed += key.toLowerCase();
          word.textContent = typed;
          await wait(300);
        }
        await wait(1100);
        peek.classList.add("off");
        await wait(900);
        word.textContent = "";
      }
    })();
  }

  var TOOLS = {
    "Atmel DFU": ["ATmega32U4 (Atmel DFU)", ["dfu-programmer atmega32u4 erase --force", "dfu-programmer atmega32u4 flash --force firmware.hex", "dfu-programmer atmega32u4 reset"]],
    "Caterina": ["Pro Micro (Caterina)", ["avrdude -p atmega32u4 -c avr109 -P COM3 -U flash:w:firmware.hex:i"]],
    "STM32": ["STM32 (DFU)", ["dfu-util -a 0 -d 0483:df11 -s 0x08000000:leave -D firmware.bin"]],
    "RP2040 UF2": ["RP2040 (UF2 drive)", ["copy firmware.uf2 to RPI-RP2"]],
    "Teensy": ["Teensy (HalfKay)", ["teensy_loader_cli -mmcu=imxrt1062 -w firmware.hex"]]
  };

  function flashDemo(host) {
    var main = frame(host, "toolbox", "Flash new firmware. Put the keyboard in bootloader mode, choose the file, press Flash.", { icon: "save" });
    var names = Object.keys(TOOLS), cur = null, busy = false, file = false;
    var panel = el("div", "panel tbx");
    main.appendChild(panel);
    panel.appendChild(el("div", "sec first", "Firmware file"));
    var frow = el("div", "row");
    var fname = el("span", "hint", "No file chosen");
    chipBtn(frow, ICON("save") + "<span>Choose file</span>", false, function () { file = true; fname.textContent = "firmware.hex"; });
    frow.appendChild(fname);
    panel.appendChild(frow);
    panel.appendChild(el("div", "sec", "Keyboard"));
    var kb = el("div", "hint kbmsg", "No keyboard in bootloader mode. Press the keyboard's reset button, or the RESET key, and it appears here.");
    panel.appendChild(kb);
    var sim = el("div", "chips");
    sim.appendChild(el("span", "hint", "Pretend a board is in:"));
    names.forEach(function (n) {
      chipBtn(sim, n, false, function (c) {
        if (busy) return;
        cur = n;
        $$(".chip", sim).forEach(function (x) { x.classList.toggle("on", x === c); });
        kb.innerHTML = "Found <b>" + TOOLS[n][0] + "</b>";
      }, "sm");
    });
    sim.style.margin = "8px 0";
    panel.appendChild(sim);
    var term = el("div", "term");
    var prog = el("div", "prog", "<i></i>");
    var acts = el("div", "chips");
    chipBtn(acts, ICON("play") + "<span>Flash</span>", false, flash);
    chipBtn(acts, ICON("pulse") + "<span>Show keyboard console</span>", false, function () { line("Console is empty in this demo.", "d"); });
    chipBtn(acts, ICON("save") + "<span>Install flash tools</span>", false, function () { line("Flash tools are ready.", "g"); });
    chipBtn(acts, ICON("save") + "<span>Install USB drivers</span>", false, function () { line("USB drivers are ready.", "g"); });
    chipBtn(acts, ICON("refresh") + "<span>Clear log</span>", false, function () { term.innerHTML = ""; $("i", prog).style.width = "0"; });
    panel.appendChild(acts);
    panel.appendChild(el("div", "sec", "Log"));
    panel.appendChild(prog);
    panel.appendChild(term);
    function line(t, c) {
      var d = el("div", c || "");
      d.textContent = t;
      term.appendChild(d);
      while (term.children.length > 9) term.removeChild(term.firstChild);
    }
    async function flash() {
      if (busy) return;
      if (!file) { line("Choose a firmware file first.", "d"); return; }
      if (!cur) { line("No keyboard in bootloader mode.", "d"); return; }
      busy = true;
      term.innerHTML = "";
      var cmds = TOOLS[cur][1];
      line("Found " + TOOLS[cur][0], "g");
      for (var i = 0; i < cmds.length; i++) {
        await wait(reduce ? 0 : 450);
        line("> " + cmds[i], "d");
        for (var s = 1; s <= 8; s++) {
          await wait(reduce ? 0 : 90);
          $("i", prog).style.width = (i + s / 8) / cmds.length * 100 + "%";
        }
        line("Step " + (i + 1) + " of " + cmds.length + " ... ok");
      }
      await wait(300);
      line("Done. The keyboard restarts.", "g");
      busy = false;
    }
    line("Pick a file and a board above, then press Flash.", "d");
  }

  var BOARDS = [
    ["Vial", "Boards on Vial firmware. The definition is read from the keyboard itself.", [["Keymap", "ok", "ready"], ["Macros", "ok", "ready"], ["Tap dance and combos", "ok", "ready"], ["QMK settings", "ok", "ready"], ["Lighting", "ok", "ready"], ["Unlock", "ok", "ready"]]],
    ["VIA with a profile", "Plain VIA firmware. A small JSON profile supplies the layout.", [["Keymap", "ok", "ready"], ["Macros", "no", "not on this board"], ["Tap dance and combos", "no", "not on this board"], ["QMK settings", "no", "not on this board"], ["Lighting", "bad", "failed: no reply"], ["Unlock", "no", "not on this board"]]],
    ["XAP (experimental)", "QMK's experimental XAP firmware. The board reports its own layout.", [["Keymap", "ok", "ready"], ["Macros", "no", "not yet"], ["Tap dance and combos", "no", "not yet"], ["QMK settings", "no", "not yet"], ["Lighting", "no", "not yet"], ["Unlock", "ok", "ready"]]]
  ];

  function boardsDemo(host) {
    host.innerHTML = "";
    BOARDS.forEach(function (b, bi) {
      var c = el("div", "card board");
      c.innerHTML = "<h4>" + ICON("keyboard") + b[0] + "</h4><p>" + b[1] + "</p>";
      var ul = el("ul", "probe");
      b[2].forEach(function (r) {
        var ic = r[1] === "ok" ? "check" : r[1] === "bad" ? "x" : "minus";
        ul.appendChild(el("li", r[1], ICON(ic) + "<span>" + r[0] + "</span><span class=\"tag " + r[1] + "\">" + r[2] + "</span>"));
      });
      c.appendChild(ul);
      host.appendChild(c);
      onVisible(c, function (v) {
        if (!v) return;
        $$("li", ul).forEach(function (li, i) { setTimeout(function () { li.classList.add("in"); }, reduce ? 0 : 160 * i + bi * 220); });
      }, true);
    });
  }

  document.addEventListener("DOMContentLoaded", function () {
    theme();
    nav();
    release();
    keymapDemo($("#hero-app"), {});
    keymapDemo($("#keymap-demo"), { frame: { side: false } });
    stackDemo($("#layers-demo"));
    testerDemo($("#tester-demo"));
    macroDemo($("#macro-demo"));
    lightDemo($("#light-demo"));
    if ($("#tap-demo")) tapDemo($("#tap-demo"));
    peekDemo($("#peek-demo"));
    flashDemo($("#flash-demo"));
    boardsDemo($("#boards-demo"));
  });
})();
