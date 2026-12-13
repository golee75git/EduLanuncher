import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const root = (path: string) => fileURLToPath(new URL(`../${path}`, import.meta.url));

const bundled = await build({
  entryPoints: [root("src/types/settings.ts")],
  bundle: true,
  format: "esm",
  write: false,
});
const { PANEL_SKIN_OPTIONS, DEFAULT_SETTINGS, asPanelSkin, isPriorSkin } = await import(
  `data:text/javascript;base64,${Buffer.from(bundled.outputFiles[0].text).toString("base64")}`
);
const css = readFileSync(root("src/index.css"), "utf8") + readFileSync(root("src/skins.css"), "utf8");

/** `html[data-skin="id"] {` 블록 안의 색 값 */
function colorsOf(id: string): Record<string, string> {
  const head = `html[data-skin="${id}"] {`;
  const start = css.indexOf(head);
  assert.ok(start >= 0, `${id}: 색 블록이 없습니다.`);
  const body = css.slice(start + head.length, css.indexOf("}", start));
  return Object.fromEntries([...body.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((hit) => [hit[1], hit[2].trim()]));
}

function contrast(left: string, right: string): number {
  const light = (hex: string) => {
    assert.match(hex, /^#[0-9a-f]{6}$/i);
    const [r, g, b] = [1, 3, 5].map((at) => {
      const v = parseInt(hex.slice(at, at + 2), 16) / 255;
      return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const [hi, lo] = [light(left), light(right)].sort((a, b) => b - a);
  return (hi + 0.05) / (lo + 0.05);
}

const added = [
  ["folder-tab", "서류철"],
  ["grid-note", "모눈종이"],
  ["timetable", "시간표"],
  ["window", "창가"],
  ["chalk", "칠판"],
];

for (const [id, label] of added) {
  assert.equal(asPanelSkin(id), id, `${id}: 저장한 값이 유지돼야 합니다.`);
  assert.equal(isPriorSkin(id), false, id);
  assert.equal(PANEL_SKIN_OPTIONS.find((item: { id: string }) => item.id === id)?.label, label);

  const color = colorsOf(id);
  for (const name of ["--color-desk", "--color-quiet", "--color-ink"]) {
    for (const ground of ["--color-paper", "--color-card"]) {
      const ratio = contrast(color[name], color[ground]);
      assert.ok(ratio >= 4.5, `${id}: ${name} 대 ${ground} 대비 ${ratio.toFixed(2)}`);
    }
  }
  // 강조색 버튼의 글자. 따로 정하지 않으면 흰색이다.
  const onInk = color["--skin-on-ink"] ?? "#ffffff";
  assert.ok(contrast(onInk, color["--color-ink"]) >= 4.5, `${id}: 강조 버튼 글자가 흐립니다.`);
}

// 기존 선택은 그대로다.
for (const id of ["paper", "bright", "dusk", "prior", "teal", "teal-dark"]) {
  assert.equal(asPanelSkin(id), id);
}
assert.equal(asPanelSkin("없는값"), "paper");
assert.equal(DEFAULT_SETTINGS.panelSkin, "teal");

console.log("check:skins ok");
