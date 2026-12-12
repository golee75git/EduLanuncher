import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { dayGroup, timeLabel, wantsReceived } from "../src/services/receivedGroups.ts";

/** 2026-12-16(수) 15:00 로컬 */
const at = (day: number, hour: number, minute: number) => new Date(2026, 11, day, hour, minute).getTime();
const now = at(16, 15, 0);

assert.equal(dayGroup(at(16, 0, 1), now), "오늘");
assert.equal(dayGroup(at(17, 9, 0), now), "오늘");
assert.equal(dayGroup(at(15, 23, 59), now), "어제");
assert.equal(dayGroup(at(14, 9, 0), now), "이번 주");
assert.equal(dayGroup(at(13, 9, 0), now), "이전");

assert.equal(timeLabel(now - 30_000, now), "방금");
assert.equal(timeLabel(at(16, 9, 5), now), "09:05");
assert.equal(timeLabel(at(15, 17, 48), now), "17:48");
assert.equal(timeLabel(at(2, 9, 0), now), "12.2");

for (const query of ["받은", "받은 파일", "받은파일", " 받은.. ", "다운", "다운로드", "다운.."]) {
  assert.equal(wantsReceived(query), true, query);
}
for (const query of ["", "받", "다", "파일", "보낸", "급식"]) {
  assert.equal(wantsReceived(query), false, query);
}

// 화면에서 부르는 명령을 가짜 Tauri로 받아 본다.
const calls: string[] = [];
const waiting: Array<() => void> = [];
const fake = {
  invoke: (command: string) => {
    calls.push(command);
    if (command === "list_received_files" || command === "list_edited_files") {
      return new Promise((resolve) => waiting.push(() => resolve({ files: [], folders: [] })));
    }
    return Promise.resolve({ ok: true });
  },
};
Object.assign(globalThis, { window: { __TAURI_INTERNALS__: fake }, __TAURI_INTERNALS__: fake });

const bundle = await build({
  entryPoints: [fileURLToPath(new URL("../src/services/receivedService.ts", import.meta.url))],
  bundle: true,
  write: false,
  format: "esm",
  platform: "node",
  logLevel: "silent",
});
const service = await import(`data:text/javascript;base64,${Buffer.from(bundle.outputFiles[0].text).toString("base64")}`);
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// 임시 번호로 여는 명령이어야 한다. launch_tool은 저장한 도구만 찾는다.
await service.openReceived("0123456789abcdef");
assert.deepEqual(calls, ["launch_result"]);

// 앞 읽기가 끝나기 전에는 다음 읽기를 보내지 않는다. 겹치면 화면의 번호가 죽는다.
calls.length = 0;
const first = service.listReceived(3);
const second = service.listReceived(3);
await tick();
assert.equal(calls.length, 1);
waiting.shift()?.();
await first;
await tick();
assert.equal(calls.length, 2);
waiting.shift()?.();
await second;

// 수정한 파일도 같은 차례를 따른다.
calls.length = 0;
const third = service.listReceived(3);
const edited = service.listEdited(30);
await tick();
assert.deepEqual(calls, ["list_received_files"]);
waiting.shift()?.();
await third;
await tick();
assert.deepEqual(calls, ["list_received_files", "list_edited_files"]);
waiting.shift()?.();
await edited;

console.log("received: ok");
