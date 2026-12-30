// Copies the normalized, user-selected app logo from assets/ and renders kHeart from SVG.
//   assets/monitor-de-sistema-logo-normalized.png  PNG-compatible selected logo
//   assets/icon.png  app tile source for `npx tauri icon assets/icon.png`
//   public/icon.png  frontend favicon and in-app brand mark
// Uses the root dev dependency @resvg/resvg-js; install with `npm install` from the repo root.

import { createRequire } from "node:module";
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";

const require = createRequire(new URL("../package.json", import.meta.url));
const { Resvg } = require("@resvg/resvg-js");

const render = (svg, size, out) => {
  writeFileSync(out, new Resvg(readFileSync(svg, "utf8"), { fitTo: { mode: "width", value: size } }).render().asPng());
  console.log(`ok  ${out}`);
};

render("assets/heart-icon.svg", 512, "heart-icon.png");
copyFileSync("assets/monitor-de-sistema-logo-normalized.png", "assets/icon.png");
console.log("ok  assets/icon.png");
copyFileSync("assets/monitor-de-sistema-logo-normalized.png", "public/icon.png");
console.log("ok  public/icon.png");
