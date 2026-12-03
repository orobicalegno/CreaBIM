// Isolated test (never part of the program): Volumen's real menu page
// (ui/app.css, ui/icons.js, ui/app.js), in Chromium (the engine of
// WebView2), inside a frame that plays the app's part as shell.rs and
// webui.rs do. It sends the menu state (CB.state); on each "size" message
// it takes the size and the lead, works out the popup's rectangle
// (popup_size, the screen's margins) and places it as WebUi::place does
// (physical pixels rounded at the window's scale), only when the rectangle
// changed. Counts the "size" messages and the sizes asked, with the menu
// still and with the pointer over its rows and submenus, at the scales
// given.
//
// Use: node prova.js <menu-states.json> <ui dir> [scales, e.g. 1,1.25,1.5]
// menu-states.json: {"menu:File": state, ...} as the app sends them.
const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");

const [statesFile, uiDir, scalesArg] = process.argv.slice(2);
const states = JSON.parse(fs.readFileSync(statesFile, "utf8"));
// SIMULA_BORDI=1: the menu boxes' borders as the WebView2 of December 2026
// (Edge 158) draws them at 150%: a 1px border is one physical pixel, 2/3 of a
// page pixel. Played here by a border of 0 and a padding of 2/3 px, which
// leaves the same room inside the box (this Chromium keeps 1px borders whole).
const sim = process.env.SIMULA_BORDI ? ".mbox{border-width:0!important;padding:0.6667px!important}" : "";
const css = fs.readFileSync(path.join(uiDir, "app.css"), "utf8") + sim;
const icons = fs.readFileSync(path.join(uiDir, "icons.js"), "utf8");
const js = fs.readFileSync(path.join(uiDir, "app.js"), "utf8");
const scales = (scalesArg || "1,1.25,1.5").split(",").map(Number);
// the user's window: 3840 x 1974 physical pixels
const PHYS = { w: 3840, h: 1974 };

function page() {
  // the IPC bridge wry gives the page, sent to the parent here
  const ipc = `<script>window.ipc={postMessage:(m)=>parent.__msg(m)};</script>`;
  return `<!doctype html><html data-pane="popup"><head><meta charset="utf-8"><style>${css}</style></head>` +
    `<body><div id="root"></div>${ipc}<script>${icons}</script><script>${js}</script></body></html>`;
}

async function run(scale, key, browser) {
  const screen = { w: PHYS.w / scale, h: PHYS.h / scale };
  const ctx = await browser.newContext({ deviceScaleFactor: scale, viewport: { width: Math.round(screen.w), height: Math.round(screen.h) } });
  const pg = await ctx.newPage();
  await pg.setContent(`<!doctype html><html><body style="margin:0;background:#888"><iframe id="f" style="position:absolute;border:0;background:transparent"></iframe></body></html>`);
  const n = states[key].items.length;
  // as toggle_popup: under its button (here at x=170, the File button's place)
  const p = { at: { x: 170, y: 34 }, size: { w: 240, h: 12 + 29 * n }, lead: 0 };
  const sizes = [];
  let placed = null;
  let resizes = 0;
  const place = async () => {
    // popup_size and the placement of web_panels
    const margin = 6;
    let room = screen.h - p.at.y - margin;
    if (room < 240) room = screen.h - 2 * margin;
    const w = Math.min(p.size.w, screen.w - 2 * margin);
    const h = Math.max(Math.min(p.size.h, room), 40);
    let x = p.at.x - p.lead, y = p.at.y;
    x = Math.max(Math.min(x, screen.w - w - 4), 4);
    y = Math.max(Math.min(y, screen.h - h - 4), 4);
    // WebUi::place: physical pixels, rounded
    const r = { x: Math.round(x * scale), y: Math.round(y * scale), w: Math.max(1, Math.round(w * scale)), h: Math.max(1, Math.round(h * scale)) };
    const k = JSON.stringify(r);
    if (k === placed) return;
    placed = k;
    resizes++;
    await pg.evaluate((r) => {
      const f = document.getElementById("f");
      const s = window.devicePixelRatio;
      Object.assign(f.style, { left: `${r.x / s}px`, top: `${r.y / s}px`, width: `${r.w / s}px`, height: `${r.h / s}px` });
    }, r);
  };
  await pg.exposeFunction("__msg", async (m) => {
    const b = JSON.parse(m);
    if (b.t === "size") {
      sizes.push([Date.now(), b.w, b.h, b.lx]);
      p.size = { w: b.w, h: b.h };
      p.lead = b.lx || 0;
      await place();
    }
  });
  await place();
  await pg.evaluate((html) => new Promise((ok) => {
    const f = document.getElementById("f");
    f.onload = ok;
    f.srcdoc = html;
  }), page());
  const room = { r: screen.w - 6 - p.at.x, l: p.at.x - 6, d: screen.h - 6 - p.at.y, u: 0 };
  await pg.evaluate(([s]) => document.getElementById("f").contentWindow.CB.state(s), [{ ...states[key], room }]);
  const t0 = Date.now();
  await pg.waitForTimeout(1500);
  const still = sizes.length;
  // the pointer down the rows, resting on each (submenus open after 180 ms)
  const frame = pg.frames()[1];
  const rows = await frame.$$(".mbox[data-lvl='0'] .mi");
  for (const r of rows.slice(0, 25)) {
    const bb = await r.boundingBox();
    if (!bb) continue;
    await pg.mouse.move(bb.x + bb.width / 2, bb.y + bb.height / 2, { steps: 3 });
    await pg.waitForTimeout(350);
  }
  const moving = sizes.length - still;
  await pg.waitForTimeout(1500);
  const after = sizes.length - still - moving;
  const distinct = new Set(sizes.map((s) => `${s[1]}x${s[2]}`));
  const seq = sizes.slice(-8).map((s) => `${s[1]}x${s[2]}`).join(" ");
  await ctx.close();
  return { scale, key, still, moving, after, resizes, distinct: distinct.size, seq, secs: ((Date.now() - t0) / 1000).toFixed(1) };
}

(async () => {
  const browser = await chromium.launch();
  for (const scale of scales) {
    for (const key of Object.keys(states)) {
      const r = await run(scale, key, browser);
      console.log(`scala ${r.scale} ${r.key.padEnd(15)} | misure: ferme ${r.still}, col mouse sulle voci ${r.moving}, dopo ${r.after} | ridimensionamenti ${r.resizes} | misure diverse ${r.distinct} | ultime: ${r.seq}`);
    }
  }
  await browser.close();
})();
