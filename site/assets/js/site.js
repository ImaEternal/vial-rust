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
    [["`"], ["1"], ["2"], ["3"], ["4"], ["5"], ["6"], ["7"], ["8"], ["9"], ["0"], ["-"], ["="], ["Bksp", 2]],
    [["Tab", 1.5], ["Q"], ["W"], ["E"], ["R"], ["T"], ["Y"], ["U"], ["I"], ["O"], ["P"], ["["], ["]"], ["\\", 1.5]],
    [["Caps", 1.75], ["A"], ["S"], ["D"], ["F"], ["G"], ["H"], ["J"], ["K"], ["L"], [";"], ["'"], ["Enter", 2.25]],
    [["Shift", 2.25], ["Z"], ["X"], ["C"], ["V"], ["B"], ["N"], ["M"], [","], ["."], ["/"], ["Shift", 2.75]],
    [["Ctrl", 1.25], ["Win", 1.25], ["Alt", 1.25], ["Space", 6.25], ["Alt"], ["MO(1)"], ["←"], ["↓"], ["→"]]
  ];
  var FLAT = [];
  ROWS.forEach(function (r, ri) { r.forEach(function (k) { FLAT.push({ label: k[0], w: k[1] || 1, row: ri }); }); });
  var BASE = FLAT.map(function (k) { return k.label; });
  var IDX = {};
  BASE.forEach(function (l, i) { if (!(l in IDX)) IDX[l] = i; });
  var TR = "▽";

  function layerMap(pairs) {
    var out = BASE.map(function () { return TR; });
    Object.keys(pairs).forEach(function (k) { if (k in IDX) out[IDX[k]] = pairs[k]; });
    return out;
  }

  function freshLayers() {
    var l1 = { "1": "F1", "2": "F2", "3": "F3", "4": "F4", "5": "F5", "6": "F6", "7": "F7", "8": "F8", "9": "F9", "0": "F10", "-": "F11", "=": "F12", "Bksp": "Del", "H": "←", "J": "↓", "K": "↑", "L": "→", "MO(1)": "MO(1)" };
    var l2 = { "Q": "RGB", "W": "Hue+", "E": "Hue-", "R": "Sat+", "T": "Sat-", "Y": "Val+", "U": "Val-", "I": "Mode", "MO(1)": "MO(1)" };
    var l3 = { "Q": "M0", "W": "M1", "E": "M2", "R": "M3", "T": "TD(0)", "Y": "TD(1)", "1": "Mode", "2": "Dbg", "3": "Light", "4": "Boot", "MO(1)": "MO(1)" };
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
        var k_ = el("div", "k"), face = el("i");
        k_.style.setProperty("--w", k[1] || 1);
        k_.appendChild(face);
        if (opts.click) k_.classList.add("click");
        k_.dataset.i = i;
        keys.push({ node: k_, face: face });
        row.appendChild(k_);
        i++;
      });
      inner.appendChild(row);
    });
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
      k.node.classList.toggle("small", t.length > 2 && t.length <= 5);
      k.node.classList.toggle("tiny", t.length > 5);
    });
  }

  function code(label) {
    var n = 0;
    for (var i = 0; i < label.length; i++) n = (n * 31 + label.charCodeAt(i)) & 0xffff;
    return ("0000" + n.toString(16).toUpperCase()).slice(-4);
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
    var ua = navigator.userAgent, win = /Windows/i.test(ua), lin = /Linux/i.test(ua) && !/Android/i.test(ua);
    var dl = $("[data-dl-label]"), meta = $("[data-dl-meta]");
    var base = "https://github.com/" + REPO + "/releases/latest/download/";
    if (win || lin) {
      var file = win ? "Vial-Installer.exe" : "vial-linux-x86_64.tar.gz";
      $$("[data-dl]").forEach(function (a) { a.href = base + file; });
      if (dl) dl.textContent = win ? "Download for Windows" : "Download for Linux";
      var card = $('[data-os="' + (win ? "windows" : "linux") + '"]');
      if (card) card.classList.add("rec");
    }
    fetch("https://api.github.com/repos/" + REPO + "/releases/latest", { headers: { Accept: "application/vnd.github+json" } })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (j) {
        if (!j || !j.tag_name) return;
        if (meta) meta.textContent = j.tag_name + " · " + (win ? "Windows 10/11" : lin ? "Linux x86-64" : "Windows 10/11 and Linux x86-64");
        var v = $("#verline");
        if (v) v.innerHTML = "Latest release: <b>" + j.tag_name + "</b>. All releases are on <a href=\"https://github.com/" + REPO + "/releases\" rel=\"noopener\" style=\"text-decoration:underline\">GitHub</a>. After that, Vial updates itself.";
      })
      .catch(function () {});
  }

  var PICK = {
    basic: "A B C D E F G H I J K L M N O P Q R S T U V W X Y Z Enter Esc Bksp Tab Space".split(" "),
    shifted: ["! 1", "@ 2", "# 3", "$ 4", "% 5", "^ 6", "& 7", "* 8", "( 9", ") 0", "_ -", "+ =", "{ [", "} ]", "| \\", ": ;", "\" '", "< ,", "> .", "? /"],
    layers: ["MO(0)", "MO(1)", "MO(2)", "MO(3)", "TO(0)", "TO(1)", "TO(2)", "TG(1)", "TG(2)", "TG(3)", "DF(0)", "OSL(1)"],
    media: ["Mute", "Vol+", "Vol-", "Play", "Next", "Prev", "Stop", "Bri+", "Bri-"],
    macros: ["M0", "M1", "M2", "M3", "M4", "M5", "M6", "M7"],
    custom: ["Mode", "Dbg", "Light", "Boot", "Flash", "Sleep"]
  };
  var GROUPS = [["basic", "Basic"], ["shifted", "Shifted"], ["layers", "Layers"], ["media", "Media"], ["macros", "Macros"], ["custom", "Custom"], ["uc", "Use cases"]];

  var USE_CASES = [
    ["Vim arrows", "H J K L become ← ↓ ↑ →", { H: "←", J: "↓", K: "↑", L: "→" }],
    ["Number pad", "A pad under the right hand", { U: "7", I: "8", O: "9", J: "4", K: "5", L: "6", M: "1", ",": "2", ".": "3", "/": "0" }],
    ["Media on the F row", "Number row controls volume", { "1": "Mute", "2": "Vol-", "3": "Vol+", "4": "Prev", "5": "Play", "6": "Next" }],
    ["Caps as Ctrl", "Caps Lock sends Ctrl", { Caps: "Ctrl" }],
    ["No Windows keys", "Handy for gaming", { Win: "" }]
  ];

  function keymapDemo(host, opts) {
    opts = opts || {};
    var layers = freshLayers(), saved = layers.map(function (l) { return l.slice(); });
    var st = { layer: 0, sel: null, group: "basic", armed: 0 };
    host.innerHTML = "";
    var notice = el("div", "notice", ICON("info") + "<span>Showing the demo keyboard.</span>");
    var bar = el("div", "bar");
    var layerChips = el("div", "chips");
    var tools = el("div", "chips");
    bar.appendChild(layerChips);
    bar.appendChild(el("span", "gap"));
    bar.appendChild(tools);
    var hint = el("div", "hint", "Click a key, then choose what it should do below.");
    var board = el("div");
    var keys = buildKeys(board, { click: true });
    var panel = el("div", "panel");
    var sends = el("div", "sends");
    if (opts.notice !== false) host.appendChild(notice);
    host.appendChild(bar);
    host.appendChild(hint);
    host.appendChild(board);
    host.appendChild(sends);
    host.appendChild(panel);

    for (var i = 0; i < 4; i++) {
      (function (n) {
        var c = el("button", "chip", "Layer " + n);
        c.type = "button";
        c.addEventListener("click", function () { st.layer = n; draw(true); });
        layerChips.appendChild(c);
      })(i);
    }
    var clip = null;
    function tool(icon, text, fn) {
      var b = el("button", "chip sm", ICON(icon) + "<span>" + text + "</span>");
      b.type = "button";
      b.addEventListener("click", function () { fn(b); });
      tools.appendChild(b);
      return b;
    }
    tool("copy", "Copy layer", function () { clip = layers[st.layer].slice(); flash(); });
    var pasteBtn = tool("paste", "Paste layer", function () {
      if (!clip) return;
      layers[st.layer] = clip.slice();
      draw(true);
    });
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
    function flash() { sends.innerHTML = "Layer " + st.layer + " copied."; }

    board.addEventListener("click", function (e) {
      var k = e.target.closest(".k");
      if (!k) return;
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

    function panelHtml() {
      panel.innerHTML = "";
      panel.appendChild(el("h5", "", ICON("keyboard") + "Choose a key"));
      var g = el("div", "chips");
      GROUPS.forEach(function (x) {
        var c = el("button", "chip sm" + (st.group === x[0] ? " on" : ""), x[1]);
        c.type = "button";
        c.addEventListener("click", function () { st.group = x[0]; panelHtml(); });
        g.appendChild(c);
      });
      panel.appendChild(g);
      panel.appendChild(el("div", "sec", st.group === "uc" ? "Apply to Layer " + st.layer : st.group === "custom" ? "Custom keycodes from the board" : "Click to assign"));
      if (st.group === "uc") {
        var uc = el("div", "uc");
        USE_CASES.forEach(function (u) {
          var b = el("button", "", "<b>" + u[0] + "</b><span>" + u[1] + "</span>");
          b.type = "button";
          b.addEventListener("click", function () {
            Object.keys(u[2]).forEach(function (key) { if (key in IDX) setKey(IDX[key], u[2][key] || ""); });
            draw(false);
            sends.innerHTML = "Applied <b>" + u[0] + "</b> to Layer " + st.layer + ".";
          });
          uc.appendChild(b);
        });
        panel.appendChild(uc);
        return;
      }
      var grid = el("div", "grid");
      PICK[st.group].forEach(function (name) {
        var b = el("button", "opt", name);
        b.type = "button";
        b.addEventListener("click", function () {
          if (st.sel == null) { st.sel = IDX.A; }
          setKey(st.sel, name);
          draw(false);
          sends.innerHTML = "Layer " + st.layer + " key now sends <b>" + name + "</b> (0x" + code(name) + ")";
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
      if (st.sel != null && !announce) {
        var t = layers[st.layer][st.sel];
        if (!sends.textContent) sends.innerHTML = "This key sends <b>" + (t || "nothing") + "</b> right now.";
      }
    }
    panelHtml();
    draw(false);
    return { keys: keys, state: st, layers: layers };
  }

  function stackDemo(host) {
    var layers = freshLayers();
    var st = { top: 1, rz: -28, rx: 58 };
    host.innerHTML = "";
    var bar = el("div", "bar");
    var chips = el("div", "chips");
    for (var i = 0; i < 4; i++) {
      (function (n) {
        var c = el("button", "chip", "Layer " + n);
        c.type = "button";
        c.addEventListener("click", function () { st.top = n; draw(); });
        chips.appendChild(c);
      })(i);
    }
    bar.appendChild(chips);
    bar.appendChild(el("span", "gap"));
    bar.appendChild(el("span", "hint", "Drag to turn the board"));
    host.appendChild(bar);
    var stage = el("div", "stack3d");
    var scene = el("div", "scene");
    stage.appendChild(scene);
    host.appendChild(stage);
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
    stage.addEventListener("pointerdown", function () { clearInterval(auto); });
    pose();
    draw();
  }

  var KEYMAP_ALIAS = { " ": "Space", "Backspace": "Bksp", "Control": "Ctrl", "Meta": "Win", "CapsLock": "Caps", "ArrowLeft": "←", "ArrowDown": "↓", "ArrowRight": "→", "Escape": "Esc" };

  function testerDemo(host) {
    host.innerHTML = "";
    var mode = 0, lit = {}, last = "none", touched = false;
    var bar = el("div", "bar");
    var chips = el("div", "chips");
    var names = ["Typing test", "Switch test"];
    names.forEach(function (n, i) {
      var c = el("button", "chip" + (i === 0 ? " on" : ""), n);
      c.type = "button";
      c.addEventListener("click", function () {
        mode = i;
        $$(".chip", chips).forEach(function (x, j) { x.classList.toggle("on", j === i); });
        tip.textContent = i ? "The switch test reads the keyboard's own matrix. The board has to be unlocked. It is not available in this demo." : "Type on your keyboard. Keys stay lit until you clear them.";
      });
      chips.appendChild(c);
    });
    var clear = el("button", "chip sm", ICON("refresh") + "Clear");
    clear.type = "button";
    bar.appendChild(chips);
    bar.appendChild(el("span", "gap"));
    bar.appendChild(clear);
    host.appendChild(bar);
    var area = el("div");
    area.style.margin = "14px 0 0";
    area.tabIndex = 0;
    area.setAttribute("aria-label", "Typing test area");
    var keys = buildKeys(area, { click: true });
    paint(keys, BASE);
    host.appendChild(area);
    var out = el("div", "out", "<span>Keys lit <b data-n>0</b> of " + BASE.length + "</span><span>Last <b data-last>none</b></span>");
    host.appendChild(out);
    var tip = el("div", "tip", "Type on your keyboard. Keys stay lit until you clear them.");
    host.appendChild(tip);
    function show() {
      $("[data-n]", out).textContent = Object.keys(lit).length;
      $("[data-last]", out).textContent = last;
    }
    function light(i) {
      if (mode) return;
      lit[i] = 1;
      keys[i].node.classList.add("lit");
      last = BASE[i];
      show();
    }
    clear.addEventListener("click", function () {
      lit = {};
      last = "none";
      keys.forEach(function (k) { k.node.classList.remove("lit"); });
      show();
    });
    area.addEventListener("click", function (e) {
      var k = e.target.closest(".k");
      if (k) { touched = true; light(+k.dataset.i); }
    });
    function find(e) {
      var key = KEYMAP_ALIAS[e.key] || (e.key.length === 1 ? e.key.toUpperCase() : e.key);
      if (e.key === "Shift") return [shiftIdx(e.location)];
      if (e.key === "Alt") return [altIdx(e.location)];
      return key in IDX ? [IDX[key]] : [];
    }
    function shiftIdx(loc) { var a = []; BASE.forEach(function (l, i) { if (l === "Shift") a.push(i); }); return loc === 2 ? a[1] : a[0]; }
    function altIdx(loc) { var a = []; BASE.forEach(function (l, i) { if (l === "Alt") a.push(i); }); return loc === 2 ? a[1] : a[0]; }
    var focused = false;
    area.addEventListener("focus", function () { focused = true; });
    area.addEventListener("blur", function () { focused = false; });
    document.addEventListener("keydown", function (e) {
      if (!focused || mode || e.ctrlKey || e.metaKey) return;
      var hit = find(e);
      if (hit.length) { touched = true; e.preventDefault(); hit.forEach(light); }
    });
    var vis = false;
    onVisible(host, function (v) { vis = v; });
    (async function demo() {
      var word = "VIAL RUST".split("");
      while (true) {
        await wait(1200);
        if (!vis || touched || reduce) { if (touched) return; continue; }
        for (var c = 0; c < word.length && !touched; c++) {
          var key = word[c] === " " ? "Space" : word[c];
          if (key in IDX) light(IDX[key]);
          await wait(260);
        }
        await wait(1600);
        if (!touched) clear.click();
      }
    })();
  }

  var SAMPLE = "Hello from my keyboard! Thanks for your email. I will get back to you shortly.";

  function macroDemo(host) {
    host.innerHTML = "";
    var steps = [{ t: "text", v: "Best regards,\nAlex" }, { t: "tap", v: ["Ctrl", "S"] }, { t: "wait", v: 100 }];
    var TOTAL = 936;
    var head = el("div", "mhead");
    var bytes = el("span");
    head.appendChild(el("b", "", "Macro 0 <span class=\"mut\" style=\"font-weight:400;opacity:.6\">(use M0 in the Keymap)</span>"));
    head.appendChild(bytes);
    var meter = el("div", "meter", "<i></i>");
    var list = el("div", "mac");
    list.style.marginTop = "12px";
    var bar = el("div", "chips");
    bar.style.marginTop = "12px";
    var screen = el("div", "screen");
    host.appendChild(head);
    host.appendChild(meter);
    host.appendChild(list);
    host.appendChild(bar);
    host.appendChild(screen);

    function size() {
      return steps.reduce(function (n, s) { return n + (s.t === "text" ? 1 + s.v.length : s.t === "tap" ? 1 + s.v.length * 2 : 3); }, 1);
    }
    function render() {
      list.innerHTML = "";
      steps.forEach(function (s, i) {
        var row = el("div", "act");
        var nm = el("div", "nm", s.t === "text" ? ICON("text") + "Type text" : s.t === "tap" ? ICON("keyboard") + "Tap keys" : ICON("clock") + "Wait");
        row.appendChild(nm);
        if (s.t === "text") {
          var ta = el("textarea");
          ta.value = s.v;
          ta.rows = 2;
          ta.setAttribute("aria-label", "Text to type");
          ta.addEventListener("input", function () { s.v = ta.value; meterUpdate(); });
          row.appendChild(ta);
        } else if (s.t === "tap") {
          var kr = el("div", "keysrow");
          s.v.forEach(function (k) { kr.appendChild(el("span", "slot", k)); });
          var add = el("button", "chip sm", "+ Key");
          add.type = "button";
          add.addEventListener("click", function () { if (s.v.length < 6) { s.v.push(["Tab", "Enter", "V", "C", "A"][s.v.length % 5]); render(); } });
          kr.appendChild(add);
          row.appendChild(kr);
        } else {
          var w = el("div", "keysrow");
          var m = el("button", "rb", "−"), p = el("button", "rb", "+"), v = el("span", "slot", s.v + " ms");
          m.type = p.type = "button";
          m.addEventListener("click", function () { s.v = clamp(s.v - 100, 0, 5000); v.textContent = s.v + " ms"; });
          p.addEventListener("click", function () { s.v = clamp(s.v + 100, 0, 5000); v.textContent = s.v + " ms"; });
          w.appendChild(m); w.appendChild(v); w.appendChild(p);
          row.appendChild(w);
        }
        var x = el("button", "x", "×");
        x.type = "button";
        x.setAttribute("aria-label", "Remove step");
        x.addEventListener("click", function () { steps.splice(i, 1); render(); });
        row.appendChild(x);
        list.appendChild(row);
      });
      meterUpdate();
    }
    function meterUpdate() {
      var n = size();
      bytes.textContent = n + " of " + TOTAL + " bytes used";
      meter.classList.toggle("over", n > TOTAL);
      $("i", meter).style.width = Math.min(100, n / TOTAL * 100) + "%";
    }
    function chip(icon, text, fn, on) {
      var b = el("button", "chip" + (on ? " on" : ""), ICON(icon) + "<span>" + text + "</span>");
      b.type = "button";
      b.addEventListener("click", function () { fn(b); });
      bar.appendChild(b);
      return b;
    }
    chip("text", "Text", function () { steps.push({ t: "text", v: "" }); render(); });
    chip("keyboard", "Tap keys", function () { steps.push({ t: "tap", v: ["Enter"] }); render(); });
    chip("clock", "Wait", function () { steps.push({ t: "wait", v: 100 }); render(); });
    chip("paste", "Paste as text", async function () {
      var text = "";
      try { text = await navigator.clipboard.readText(); } catch (e) {}
      text = (text || "").replace(/[\u0000-\u0008\u000b-\u001f]/g, "");
      if (!text) text = SAMPLE;
      steps.push({ t: "text", v: text.slice(0, 200) });
      render();
    });
    var run = chip("play", "Run macro", async function (b) {
      if (b.dataset.busy) return;
      b.dataset.busy = 1;
      b.classList.add("on");
      screen.textContent = "";
      for (var i = 0; i < steps.length; i++) {
        var s = steps[i];
        if (s.t === "text") {
          for (var c = 0; c < s.v.length; c++) { screen.textContent += s.v[c]; await wait(reduce ? 0 : 28); }
        } else if (s.t === "tap") {
          screen.textContent += "[" + s.v.join("+") + "]";
          await wait(260);
        } else await wait(Math.min(s.v, 600));
      }
      delete b.dataset.busy;
      b.classList.remove("on");
    });
    render();
  }

  function hsv(h, s, v) {
    var f = function (n) { var k = (n + h / 60) % 6; return v - v * s * Math.max(0, Math.min(k, 4 - k, 1)); };
    return [Math.round(f(5) * 255), Math.round(f(3) * 255), Math.round(f(1) * 255)];
  }

  function lightDemo(host) {
    host.innerHTML = "";
    var MAX = 120;
    var st = { fx: 2, bright: 90, speed: 128, hue: 160 };
    var FX = ["Solid colour", "Breathing", "Rainbow swirl", "Cycle all", "Gradient"];
    var board = el("div");
    var keys = buildKeys(board, {});
    paint(keys, BASE);
    keys.forEach(function (k) { k.node.classList.add("glow"); });
    host.appendChild(board);
    var fxs = el("div", "chips");
    fxs.style.margin = "14px 0 6px";
    FX.forEach(function (n, i) {
      var c = el("button", "chip sm", n);
      c.type = "button";
      c.addEventListener("click", function () { st.fx = i; sync(); });
      fxs.appendChild(c);
    });
    host.appendChild(fxs);
    var ctrls = el("div");
    host.appendChild(ctrls);
    function stepper(label, key, step, max, maxMark) {
      var row = el("div", "ctl");
      row.appendChild(el("label", "", label));
      var m = el("button", "rb", "−"), p = el("button", "rb", "+");
      m.type = p.type = "button";
      m.setAttribute("aria-label", "Less " + label);
      p.setAttribute("aria-label", "More " + label);
      var track = el("div", "track", "<i></i>");
      if (maxMark) track.appendChild(el("u"));
      var val = el("span", "val");
      m.addEventListener("click", function () { st[key] = clamp(st[key] - step, 0, max); sync(); });
      p.addEventListener("click", function () { st[key] = clamp(st[key] + step, 0, max); sync(); });
      row.appendChild(m); row.appendChild(track); row.appendChild(p); row.appendChild(val);
      ctrls.appendChild(row);
      return function () {
        $("i", track).style.width = st[key] / (maxMark ? 255 : max) * 100 + "%";
        if (maxMark) $("u", track).style.left = max / 255 * 100 + "%";
        val.textContent = st[key] + (maxMark ? " / " + max : "");
      };
    }
    var upB = stepper("Brightness", "bright", 16, MAX, true);
    var upS = stepper("Speed", "speed", 16, 255, false);
    var swRow = el("div", "ctl");
    swRow.appendChild(el("label", "", "Colour"));
    var sw = el("div", "sw");
    for (var n = 0; n < 12; n++) {
      (function (h) {
        var b = el("button");
        b.type = "button";
        b.setAttribute("aria-label", "Colour " + h);
        b.style.background = "rgb(" + hsv(h, 0.85, 1).join(",") + ")";
        b.addEventListener("click", function () { st.hue = h; sync(); });
        sw.appendChild(b);
      })(n * 30);
    }
    swRow.appendChild(sw);
    ctrls.appendChild(swRow);
    var note = el("div", "note", "This board reports a maximum brightness of <b>" + MAX + "</b>. The slider stops at the green mark, and nothing above it is ever written.");
    host.appendChild(note);
    function sync() {
      $$(".chip", fxs).forEach(function (c, i) { c.classList.toggle("on", i === st.fx); });
      $$("button", sw).forEach(function (b, i) { b.classList.toggle("on", i * 30 === st.hue); });
      upB(); upS();
    }
    sync();
    var vis = false, t0 = performance.now();
    onVisible(host, function (v) { vis = v; });
    function tick(now) {
      requestAnimationFrame(tick);
      if (!vis) return;
      var t = (now - t0) / 1000, sp = st.speed / 128, v = Math.min(st.bright, MAX) / 255;
      keys.forEach(function (k, i) {
        var x = FLAT.length ? (i % 15) / 15 : 0, h = st.hue, val = v;
        if (st.fx === 1) val = v * (0.5 + 0.5 * Math.sin(t * 2 * sp));
        else if (st.fx === 2) h = (x * 360 + t * 70 * sp) % 360;
        else if (st.fx === 3) h = (t * 50 * sp) % 360;
        else if (st.fx === 4) h = (st.hue + x * 90) % 360;
        var rgb = hsv(h, 0.9, Math.max(0.04, val * 1.4));
        k.node.style.setProperty("--g", "rgb(" + rgb.join(",") + ")");
      });
    }
    if (!reduce) requestAnimationFrame(tick);
    else keys.forEach(function (k) { k.node.style.setProperty("--g", "rgb(" + hsv(st.hue, 0.9, 0.4).join(",") + ")"); });
  }

  function peekDemo(host) {
    host.innerHTML = "";
    var desk = el("div", "desk");
    var ctl = el("div", "deskctl");
    var modes = ["Base layer", "Follow layers"];
    var st = { follow: 0, layer: 0 };
    var layers = freshLayers();
    modes.forEach(function (n, i) {
      var c = el("button", "chip sm" + (i === 0 ? " on" : ""), n);
      c.type = "button";
      c.addEventListener("click", function () {
        st.follow = i;
        $$(".chip", ctl).forEach(function (x, j) { x.classList.toggle("on", j === i); });
      });
      ctl.appendChild(c);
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
    var vis = false, typed = "";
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
        var w = script[n++ % script.length];
        typed = "";
        for (var i = 0; i < w.length; i++) {
          var key = w[i];
          var idx = st.follow ? (function () { var l = layers[st.layer]; return l.indexOf(key) >= 0 ? l.indexOf(key) : IDX[key]; })() : IDX[key];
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
    "Atmel DFU": ["ATmega32U4 (DFU) at 03eb:2ff4", ["dfu-programmer atmega32u4 erase --force", "dfu-programmer atmega32u4 flash --force firmware.hex", "dfu-programmer atmega32u4 reset"]],
    "Caterina": ["Pro Micro (Caterina) on COM3", ["avrdude -p atmega32u4 -c avr109 -P COM3 -U flash:w:firmware.hex:i"]],
    "STM32": ["STM32 (DFU) at 0483:df11", ["dfu-util -a 0 -d 0483:df11 -s 0x08000000:leave -D firmware.bin"]],
    "RP2040 UF2": ["RP2040 (UF2) drive RPI-RP2", ["copy firmware.uf2 to RPI-RP2"]],
    "Teensy": ["Teensy 4.0 (HalfKay)", ["teensy_loader_cli -mmcu=imxrt1062 -w firmware.hex"]]
  };

  function flashDemo(host) {
    host.innerHTML = "";
    var names = Object.keys(TOOLS), cur = names[0], busy = false;
    var wrap = el("div", "fl");
    var chips = el("div", "tools");
    names.forEach(function (n, i) {
      var c = el("button", "chip sm" + (i === 0 ? " on" : ""), n);
      c.type = "button";
      c.addEventListener("click", function () {
        if (busy) return;
        cur = n;
        $$(".chip", chips).forEach(function (x) { x.classList.toggle("on", x === c); });
        found.innerHTML = "Found <b>" + TOOLS[cur][0] + "</b>";
        reset();
      });
      chips.appendChild(c);
    });
    var found = el("div", "hint", "Found <b>" + TOOLS[cur][0] + "</b>");
    var term = el("div", "term");
    var prog = el("div", "prog", "<i></i>");
    var go = el("button", "btn primary", ICON("bolt") + "Flash firmware");
    go.type = "button";
    function reset() { term.innerHTML = "<div class=\"d\">Waiting for a keyboard in bootloader mode...</div>"; $("i", prog).style.width = "0"; }
    function line(t, c) { var d = el("div", c || "", ""); d.textContent = t; term.appendChild(d); while (term.children.length > 8) term.removeChild(term.firstChild); }
    go.addEventListener("click", async function () {
      if (busy) return;
      busy = true;
      go.disabled = true;
      term.innerHTML = "";
      var cmds = TOOLS[cur][1];
      line("Found " + TOOLS[cur][0], "g");
      for (var i = 0; i < cmds.length; i++) {
        await wait(reduce ? 0 : 450);
        line("> " + cmds[i], "d");
        var steps = 8;
        for (var s = 1; s <= steps; s++) {
          await wait(reduce ? 0 : 90);
          $("i", prog).style.width = ((i + s / steps) / cmds.length * 100) + "%";
        }
        line("Checking " + (i + 1) + " of " + cmds.length + " ... ok");
      }
      await wait(300);
      line("Done. The keyboard restarts.", "g");
      busy = false;
      go.disabled = false;
    });
    wrap.appendChild(chips);
    wrap.appendChild(found);
    wrap.appendChild(term);
    wrap.appendChild(prog);
    wrap.appendChild(go);
    host.appendChild(wrap);
    reset();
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
        var li = el("li", r[1], ICON(ic) + "<span style=\"margin:0\">" + r[0] + "</span><span class=\"tag " + r[1] + "\" style=\"margin-left:auto\">" + r[2] + "</span>");
        ul.appendChild(li);
      });
      c.appendChild(ul);
      host.appendChild(c);
      onVisible(c, function (v) {
        if (!v) return;
        var items = $$("li", ul);
        items.forEach(function (li, i) { setTimeout(function () { li.classList.add("in"); }, reduce ? 0 : 160 * i + bi * 220); });
      }, true);
    });
  }

  function heroApp() {
    var host = $("#hero-app");
    keymapDemo(host);
  }

  document.addEventListener("DOMContentLoaded", function () {
    theme();
    nav();
    release();
    heroApp();
    keymapDemo($("#keymap-demo"), { notice: false });
    stackDemo($("#layers-demo"));
    testerDemo($("#tester-demo"));
    macroDemo($("#macro-demo"));
    lightDemo($("#light-demo"));
    peekDemo($("#peek-demo"));
    flashDemo($("#flash-demo"));
    boardsDemo($("#boards-demo"));
  });
})();
