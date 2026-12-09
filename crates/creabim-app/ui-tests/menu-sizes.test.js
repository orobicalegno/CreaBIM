// The sizes Volumen's menu pages ask for, and that they ask once.
//
// The real page (ui/app.css, ui/icons.js, ui/app.js) in Chromium, inside a
// frame that plays Volumen's part as shell.rs and webui.rs do: on each
// "size" message it takes the size and the lead, works out the popup's
// rectangle (popup_size, opens_up, the window's edges) and places the
// page there, in physical pixels rounded at the window's scale, only when
// the rectangle changed (WebUi::place). The page then gets a resize event,
// as in WebView2.
//
// Each menu of the top bar (with every submenu opened by the pointer), a
// right-click menu opening upwards, and the command palette while typing,
// at scales 1 to 2, on a large and a small screen; opened three times.
// Twice: with the page's borders as this Chromium draws them, and with
// the borders as WebView2 158 appeared to draw them at 150% on the
// user's PC (3/12/2026, docs/prestazioni/menu-regressione-analisi.md):
// one physical pixel, so the room inside a box is H - 4/3 rather than
// H - 2. That case is simulated, not WebView2 itself: a border of 0 and
// an inner padding of 2/3 px leave the same room.
//
// Fails when:
// - an opening, a submenu or a keystroke in the palette makes the page
//   ask for more than 3 sizes before it settles (the bug of 3/12/2026:
//   28 and more, one pixel taller each time);
// - placed at the size it asked for, the page asks for another one;
// - opening the same menu again asks for a different number of sizes;
// - a menu or submenu is cut: it does not fit its box and does not
//   scroll there, or its box does not fit the page Volumen placed;
// - the palette's size does not follow its list as it changes.
//
// Use: node menu-sizes.test.js [ui dir] (default ../ui). Exit code 1 on a
// failure, with each failure listed.
const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");

const uiDir = path.resolve(process.argv[2] || path.join(__dirname, "..", "ui"));
const menus = JSON.parse(fs.readFileSync(path.join(__dirname, "menus.json"), "utf8"));
const read = (f) => fs.readFileSync(path.join(uiDir, f), "utf8");
const SCALES = [1, 1.25, 1.5, 1.75, 2];
// physical pixels of the window: the user's (4K at 150%) and a small one
const SCREENS = [{ name: "4K", w: 3840, h: 1974 }, { name: "1080", w: 1920, h: 1040 }];
const MAX_ASKED = 3;
// a page has settled when it asks nothing for this long: longer than the
// 300 ms after which the page closes a submenu the pointer left
const QUIET_MS = 600;
const LONGEST_MS = 3000;
const SIMULATED = ".mbox{border-width:0!important;padding:0.6667px!important}";

function page(borders) {
  const ipc = `<script>window.ipc={postMessage:(m)=>parent.__msg(m)};</script>`;
  return `<!doctype html><html data-pane="popup"><head><meta charset="utf-8"><style>${read("app.css")}${borders}</style></head>` +
    `<body><div id="root"></div>${ipc}<script>${read("icons.js")}</script><script>${read("app.js")}</script></body></html>`;
}

// every item of the menus, for the palette
function paletteItems() {
  const out = [];
  const walk = (items) => items.forEach((i) => (i.items ? walk(i.items) : i.id && out.push(i)));
  Object.values(menus).forEach((m) => walk(m.items));
  return out;
}

async function run(browser, scale, screenPx, simulated) {
  const screen = { w: screenPx.w / scale, h: screenPx.h / scale };
  const ctx = await browser.newContext({ deviceScaleFactor: scale, viewport: { width: Math.round(screen.w), height: Math.round(screen.h) } });
  const pg = await ctx.newPage();
  await pg.setContent(`<!doctype html><html><body style="margin:0;background:#888"><iframe id="f" style="position:absolute;border:0;background:transparent"></iframe></body></html>`);
  const where = `scale ${scale}, ${screenPx.name}, ${simulated ? "WebView2 borders (simulated)" : "Chromium borders"}`;
  const fails = [];
  const fail = (what) => fails.push(`${where}: ${what}`);
  // the popup as shell.rs keeps it
  let p = null;
  let placed = null;
  let asked = [];
  const place = async () => {
    const margin = 6;
    const below = screen.h - p.at.y - margin;
    const above = p.above == null ? null : p.above - margin;
    const up = above != null && below < p.size.h && above > below ? p.above : null;
    let room = up != null ? up - margin : screen.h - p.at.y - margin;
    if (room < 240) room = screen.h - 2 * margin;
    const w = Math.min(p.size.w, screen.w - 2 * margin);
    const h = Math.max(Math.min(p.size.h, room), 40);
    let x = p.at.x - p.lead;
    let y = up != null ? up - h : p.at.y;
    x = Math.max(Math.min(x, screen.w - w - 4), 4);
    y = Math.max(Math.min(y, screen.h - h - 4), 4);
    const r = { x: Math.round(x * scale), y: Math.round(y * scale), w: Math.max(1, Math.round(w * scale)), h: Math.max(1, Math.round(h * scale)) };
    const k = JSON.stringify(r);
    if (k === placed) return;
    placed = k;
    await pg.evaluate((r) => {
      const f = document.getElementById("f");
      const s = window.devicePixelRatio;
      Object.assign(f.style, { left: `${r.x / s}px`, top: `${r.y / s}px`, width: `${r.w / s}px`, height: `${r.h / s}px` });
    }, r);
    return up;
  };
  await pg.exposeFunction("__msg", async (m) => {
    const b = JSON.parse(m);
    if (b.t !== "size" || !p) return;
    asked.push([b.w, b.h]);
    p.size = { w: p.key === "palette" ? p.size.w : b.w, h: b.h };
    p.lead = b.lx || 0;
    await place();
  });
  await pg.evaluate((html) => new Promise((ok) => {
    const f = document.getElementById("f");
    f.onload = ok;
    f.srcdoc = html;
  }), page(simulated ? SIMULATED : ""));
  const frame = pg.frames()[1];
  const settle = async () => {
    let n = -1;
    let quiet = Date.now();
    const t0 = Date.now();
    for (;;) {
      await pg.waitForTimeout(50);
      if (asked.length !== n) { n = asked.length; quiet = Date.now(); }
      if (Date.now() - quiet >= QUIET_MS || Date.now() - t0 > LONGEST_MS) return;
    }
  };
  // how many sizes `act` makes the page ask for, once it has settled
  const count = async (act) => {
    asked = [];
    await act();
    await settle();
    return asked.slice();
  };
  // placed where it asked, the page asks nothing more
  const still = async (what) => {
    const a = await count(() => frame.evaluate(() => window.dispatchEvent(new Event("resize"))));
    if (a.length) fail(`${what}: placed at the size it asked for, it asked again ${JSON.stringify(a)}`);
  };
  // nothing cut: each box holds its menu or scrolls it at its full room;
  // each box inside the page Volumen placed
  const whole = async (what) => {
    const bad = await frame.evaluate(() => {
      const out = [];
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      document.querySelectorAll(".mbox").forEach((b, k) => {
        const r = b.getBoundingClientRect();
        if (r.right > vw + 1 || r.bottom > vh + 1 || r.left < -1 || r.top < -1) {
          out.push(`box ${k} at ${r.left.toFixed(1)},${r.top.toFixed(1)} ${r.width.toFixed(1)}x${r.height.toFixed(1)} outside the page ${vw}x${vh}`);
        }
        const m = b.querySelector(".menu");
        const scrolls = getComputedStyle(m).overflowY !== "hidden" && m.scrollHeight > m.clientHeight + 1;
        const fits = m.scrollHeight <= m.clientHeight + 1;
        if (!fits && !scrolls) out.push(`box ${k}: menu ${m.scrollHeight} px tall in ${m.clientHeight} px, not scrolling`);
        if (m.scrollWidth > m.clientWidth + 1) out.push(`box ${k}: menu ${m.scrollWidth} px wide in ${m.clientWidth} px`);
      });
      const pal = document.querySelector(".palette");
      if (pal) {
        const r = pal.getBoundingClientRect();
        if (r.bottom > vh + 1) out.push(`palette ${r.height.toFixed(1)} px tall in a page of ${vh}`);
      }
      return out;
    });
    bad.forEach((b) => fail(`${what}: ${b}`));
  };
  // the pointer moved onto a row, as a person would: no waiting for the
  // page to hold still (a page that keeps resizing never does)
  const point = async (el) => {
    const bb = await el.boundingBox();
    if (bb) await pg.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2, { steps: 3 });
  };
  const check = (what, a) => {
    if (a.length > MAX_ASKED) fail(`${what}: asked for ${a.length} sizes (at most ${MAX_ASKED}): ${a.slice(0, 6).map((s) => s.join("x")).join(" ")}${a.length > 6 ? " ..." : ""}`);
  };

  const open = async (key, state, popup) => {
    p = { key, ...popup };
    placed = null;
    const up = await place();
    const room = {
      r: screen.w - 6 - p.at.x,
      l: p.at.x - 6,
      d: screen.h - 6 - p.at.y,
      u: up != null ? up - 6 : 0,
    };
    return count(() => frame.evaluate(([s]) => window.CB.state(s), [{ ...state, up: up != null, room }]));
  };
  const close = async () => {
    await frame.evaluate(() => window.CB.state({ theme: "sage", key: "", items: [] }));
    p = null;
    await pg.mouse.move(1, 1);
  };

  const cases = Object.entries(menus).map(([key, s]) => ({ key, state: s, popup: { at: { x: 170, y: 34 }, above: null } }));
  // a right-click menu near the window's bottom: it opens upwards
  cases.push({
    key: "context",
    state: { ...menus["menu:Edit"], key: "osnapmenu", columns: 1 },
    popup: { at: { x: 400, y: screen.h - 120 }, above: screen.h - 124 },
  });
  for (const c of cases) {
    const counts = [];
    for (let round = 0; round < 3; round++) {
      const first = { w: 240, h: 12 + 29 * c.state.items.length };
      const a = await open(c.key, c.state, { ...c.popup, size: first, lead: 0 });
      check(`${c.key}, opening ${round + 1}`, a);
      await whole(`${c.key}, opened`);
      await still(`${c.key}, opened`);
      const seen = [a.length];
      // the pointer on each row that opens a submenu, then on a plain row
      const subs = await frame.$$(".mbox[data-lvl='0'] .mi[data-sub]:not(:disabled)");
      for (let i = 0; i < subs.length; i++) {
        const row = (await frame.$$(".mbox[data-lvl='0'] .mi[data-sub]:not(:disabled)"))[i];
        const label = await row.getAttribute("data-sub");
        const s = await count(() => point(row));
        check(`${c.key} > ${label}`, s);
        await whole(`${c.key} > ${label}`);
        await still(`${c.key} > ${label}`);
        seen.push(s.length);
      }
      const plain = await frame.$(".mbox[data-lvl='0'] .mi:not([data-sub]):not(:disabled)");
      if (plain && subs.length) {
        const s = await count(() => point(plain));
        check(`${c.key}, submenu closed`, s);
        await whole(`${c.key}, submenu closed`);
        seen.push(s.length);
      }
      counts.push(seen.join(","));
      await close();
    }
    if (new Set(counts).size > 1) fail(`${c.key}: opened again, it asked for a different number of sizes: ${counts.join(" / ")}`);
  }

  // the palette: as wide as it opened, as tall as its list, which changes
  // with each key
  const items = paletteItems();
  const heights = [];
  const a = await open("palette", { theme: "sage", key: "palette", items }, { at: { x: screen.w / 2 - 300, y: 90 }, above: null, size: { w: 600, h: 400 }, lead: 0 });
  check("palette, opening", a);
  heights.push(p.size.h);
  for (const t of ["m", "o", "v", "e"]) {
    const s = await count(() => frame.evaluate((t) => window.CB.feed({ text: t, keys: [] }), t));
    check(`palette, typing "${t}"`, s);
    await whole(`palette, typing "${t}"`);
    heights.push(p.size.h);
  }
  const want = await frame.evaluate(() => {
    const pal = document.querySelector(".palette");
    pal.style.maxHeight = "none";
    const h = Math.ceil(pal.scrollHeight) + 2;
    pal.style.maxHeight = "";
    return h;
  });
  if (p.size.h !== want) fail(`palette: asked ${p.size.h} px, its list wants ${want}`);
  if (!(heights[heights.length - 1] < heights[0])) fail(`palette: the size did not follow the shorter list: ${heights.join(" ")}`);
  await close();
  await ctx.close();
  return fails;
}

(async () => {
  const t0 = Date.now();
  const browser = await chromium.launch();
  const runs = [];
  for (const simulated of [false, true]) {
    for (const s of SCREENS) {
      runs.push(Promise.all(SCALES.map((scale) => run(browser, scale, s, simulated))));
    }
  }
  const fails = (await Promise.all(runs)).flat(2);
  await browser.close();
  const secs = ((Date.now() - t0) / 1000).toFixed(0);
  if (fails.length) {
    console.log(`menu sizes: ${fails.length} failures (${secs} s)`);
    const by = {};
    fails.forEach((f) => { const k = f.split(": ")[0]; by[k] = (by[k] || 0) + 1; });
    Object.entries(by).forEach(([k, v]) => console.log(`  ${v} in ${k}`));
    fails.slice(0, 60).forEach((f) => console.log(`  ${f}`));
    if (fails.length > 60) console.log(`  ... and ${fails.length - 60} more`);
    process.exit(1);
  }
  console.log(`menu sizes: ok, ${SCALES.length} scales x ${SCREENS.length} screens x 2 kinds of borders (${secs} s)`);
})();
