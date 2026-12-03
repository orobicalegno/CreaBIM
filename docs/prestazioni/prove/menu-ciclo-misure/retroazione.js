// Isolated test (never part of the program): does the size the menu page
// asks for depend on the size its box already has? The real page
// (ui/app.css, ui/icons.js, ui/app.js) in Chromium, as prova.js. Once the
// menu is placed, its first box's height is changed by hand (as a size
// left over from a placement before would), then the page gets a resize
// event, as when the app resizes it: if the height asked for follows the
// box's, the size measured is not the menu's own, and every placement
// feeds the next.
//
// Use: node retroazione.js <menu-states.json> <ui dir> <menu key> [scale]
const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");

const [statesFile, uiDir, key, scaleArg] = process.argv.slice(2);
const scale = Number(scaleArg || 1.5);
const states = JSON.parse(fs.readFileSync(statesFile, "utf8"));
const read = (f) => fs.readFileSync(path.join(uiDir, f), "utf8");
const html = `<!doctype html><html data-pane="popup"><head><meta charset="utf-8"><style>${read("app.css")}</style></head>` +
  `<body><div id="root"></div><script>window.__sizes=[];window.ipc={postMessage:(m)=>{const b=JSON.parse(m);if(b.t==="size")window.__sizes.push([b.w,b.h,b.lx]);}};</script>` +
  `<script>${read("icons.js")}</script><script>${read("app.js")}</script></body></html>`;

(async () => {
  const browser = await chromium.launch();
  const ctx = await browser.newContext({ deviceScaleFactor: scale, viewport: { width: 1200, height: 1200 } });
  const pg = await ctx.newPage();
  await pg.setContent(html);
  const room = { r: 2000, l: 100, d: 1250, u: 0 };
  await pg.evaluate(([s]) => window.CB.state(s), [{ ...states[key], room }]);
  await pg.waitForTimeout(300);
  const first = await pg.evaluate(() => window.__sizes.slice());
  const box = await pg.evaluate(() => {
    const b = document.querySelector(".mbox");
    return { styleH: b.style.height, rectH: b.getBoundingClientRect().height, menuH: b.querySelector(".menu").getBoundingClientRect().height };
  });
  console.log(`scala ${scale} ${key}: misura chiesta all'apertura ${JSON.stringify(first)}; riquadro ${JSON.stringify(box)}`);
  for (const extra of [40, -40, 1, 0.5]) {
    const r = await pg.evaluate((extra) => {
      const b = document.querySelector(".mbox");
      const h = parseFloat(b.style.height) + extra;
      b.style.height = `${h}px`;
      const before = window.__sizes.length;
      window.dispatchEvent(new Event("resize"));
      const asked = window.__sizes.slice(before);
      return { set: h, asked, menuNow: document.querySelector(".mbox .menu").getBoundingClientRect().height };
    }, extra);
    console.log(`  riquadro portato a ${r.set} px -> misure chieste dopo un evento resize: ${JSON.stringify(r.asked)} (altezza del menu misurata ora ${r.menuNow.toFixed(3)})`);
  }
  // the loop as the app would run it: each height asked becomes the box's
  // own (as placeCascade sets it), then a resize event; ten rounds
  const loop = await pg.evaluate(() => {
    const out = [];
    for (let i = 0; i < 10; i++) {
      const before = window.__sizes.length;
      window.dispatchEvent(new Event("resize"));
      const a = window.__sizes.slice(before);
      out.push(a.length ? a[a.length - 1][1] : "-");
    }
    return out;
  });
  console.log(`  dieci eventi resize di fila: altezze chieste ${JSON.stringify(loop)}`);
  await browser.close();
})();
