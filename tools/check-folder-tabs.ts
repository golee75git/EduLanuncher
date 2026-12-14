// 폴더 화면의 책갈피: 폴더가 맨 앞이고 처음에 폴더 목록이 보인다.
import assert from "node:assert/strict";
import { rmSync, writeFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";

const root = (path: string) => fileURLToPath(new URL(`../${path}`, import.meta.url));

const bundled = await build({
  stdin: {
    contents: `
      import { createElement } from "react";
      import { renderToStaticMarkup } from "react-dom/server";
      import { FolderHighlights } from "./src/components/FolderHighlights";
      export const paint = () =>
        renderToStaticMarkup(createElement(FolderHighlights, { onMore: () => {} }, createElement("p", null, "넣어 둔 폴더 목록")));
    `,
    resolveDir: root("."),
    loader: "tsx",
  },
  bundle: true,
  format: "esm",
  platform: "node",
  jsx: "automatic",
  write: false,
  banner: { js: 'import { createRequire } from "node:module"; const require = createRequire(import.meta.url);' },
});

const file = root("node_modules/.check-folder-tabs.mjs");
writeFileSync(file, bundled.outputFiles[0].text);
try {
  const { paint } = await import(pathToFileURL(file).href);

  (globalThis as Record<string, unknown>).window = { __TAURI_INTERNALS__: {} };
  const inApp = paint() as string;
  const tabs = [...inApp.matchAll(/role="tab" aria-selected="(true|false)"[^>]*>([^<]+)</g)].map((hit) => [hit[2], hit[1]]);
  assert.deepEqual(tabs, [
    ["폴더", "true"],
    ["받은 파일", "false"],
    ["수정한 파일", "false"],
  ]);
  assert.ok(inApp.includes("넣어 둔 폴더 목록"), "처음 책갈피에 폴더 목록이 보여야 합니다.");
  assert.ok(!inApp.includes("작업한 폴더"));

  // 소개 사이트 미리보기에는 책갈피 없이 폴더 목록만 둔다.
  (globalThis as Record<string, unknown>).window = {};
  assert.equal(paint(), "<p>넣어 둔 폴더 목록</p>");
} finally {
  rmSync(file, { force: true });
}

console.log("check:tabs ok");
