// 결재 건수 확장: 업무포털의 옛 숫자가 에듀파인·나이스의 새 숫자를 덮지 않는지 본다.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const script = (name: string) =>
  readFileSync(fileURLToPath(new URL(`../src-tauri/resources/desk-count/${name}`, import.meta.url)), "utf8");
const settle = () => new Promise((done) => setTimeout(done, 5));

type Sent = { side: string; ready: boolean; n: number };

/** 브라우저의 확장 뒤쪽. saved 는 서비스 워커가 다시 떠도 남는 저장소다. */
function relay(saved: Record<string, unknown>) {
  let onMessage: (message: unknown, sender: unknown, respond: (value: unknown) => void) => unknown = () => {};
  const sent: Sent[] = [];
  const goPosts: Array<Record<string, unknown>> = [];
  const chrome = {
    runtime: { getURL: (name: string) => name, onMessage: { addListener: (f: typeof onMessage) => (onMessage = f) } },
    alarms: { create() {}, onAlarm: { addListener() {} } },
    tabs: { query() {} },
    scripting: {},
    storage: {
      session: {
        get: async (key: string) => (key in saved ? { [key]: structuredClone(saved[key]) } : {}),
        set: async (items: Record<string, unknown>) => void Object.assign(saved, structuredClone(items)),
      },
    },
  };
  const fetch = async (url: string, init?: { body: string }) => {
    if (init && url.endsWith("/desk-go")) {
      goPosts.push(JSON.parse(init.body));
      return { status: 200, json: async () => ({ text: "미결/협조함" }), text: async () => "" };
    }
    if (init) sent.push(JSON.parse(init.body));
    return { status: 204, text: async () => "0".repeat(32) };
  };
  new Function("chrome", "fetch", script("relay.js"))(chrome, fetch);
  return {
    sent,
    goPosts,
    async say(tab: number, message: unknown) {
      onMessage(message, { tab: { id: tab }, frameId: 0 }, () => {});
      await settle();
    },
    /** 화면이 메뉴 열기를 묻는 일. 응답으로 온 글자를 돌려준다. */
    async ask(message: unknown) {
      let answer: unknown;
      onMessage(message, { tab: { id: 9 }, frameId: 0 }, (value) => (answer = value));
      await settle();
      await settle();
      return answer;
    },
  };
}

/** 업무 화면 하나. load 는 새로 열기(F5)이고 read 는 30초마다의 다시 읽기다. */
function screen(host: string, text: string) {
  const out: unknown[] = [];
  const body = { innerText: text, textContent: text };
  const globals: Record<string, unknown> = {};
  new Function("globalThis", "location", "document", "window", "chrome", script("page.js"))(
    globals,
    { hostname: host },
    { body, visibilityState: "visible" },
    { setTimeout() {}, setInterval() {} },
    { runtime: { sendMessage: (m: unknown) => out.push(m), onMessage: { addListener() {} } } },
  );
  return {
    show(next: string) {
      body.innerText = body.textContent = next;
    },
    /** 쌓인 메시지를 뒤쪽에 전한다. */
    async deliver(to: ReturnType<typeof relay>, tab: number) {
      for (const message of out.splice(0)) await to.say(tab, message);
    },
    read: () => (globals.__deskLineRead as () => void)(),
  };
}

const last = (r: ReturnType<typeof relay>, side: string) => {
  const row = r.sent.filter((item) => item.side === side).at(-1);
  return row ? (row.ready ? row.n : "닫힘") : "없음";
};

for (const [name, host, label, side] of [
  ["에듀파인 결재", "klef.gwe.go.kr", "결재(긴급)", "fine"],
  ["에듀파인 문서진행", "klef.gwe.go.kr", "문서진행", "move"],
  ["나이스 미결", "gwe.neis.go.kr", "미결/협조함", "neis"],
]) {
  const saved = {};
  let back = relay(saved);
  const portal = screen("gwe.eduptl.kr", `${label} 1`);
  await portal.deliver(back, 1);
  assert.equal(last(back, side), 1, `${name}: 업무포털 1건`);

  const system = screen(host, `${label} 1`);
  await system.deliver(back, 2);
  system.show(`${label} 0`);
  system.read();
  await system.deliver(back, 2);
  assert.equal(last(back, side), 0, `${name}: 처리하면 0건`);

  portal.read();
  await portal.deliver(back, 1);
  assert.equal(last(back, side), 0, `${name}: 업무포털의 옛 1이 덮으면 안 됩니다`);

  back = relay(saved); // 서비스 워커가 쉬었다가 다시 뜬다
  portal.read();
  await portal.deliver(back, 1);
  assert.equal(last(back, side), 0, `${name}: 다시 떠도 0건`);

  system.show("문서 본문");
  system.read();
  await system.deliver(back, 2);
  assert.equal(last(back, side), "닫힘", `${name}: 값을 낸 화면에서 문구가 사라짐`);
  portal.read();
  await portal.deliver(back, 1);
  assert.equal(last(back, side), 0, `${name}: 다시 보일 때도 마지막 값`);

  portal.show(`${label} 2`);
  portal.read();
  await portal.deliver(back, 1);
  assert.equal(last(back, side), 2, `${name}: 업무포털 숫자가 바뀌면 반영`);

  system.show(`${label} 0`);
  system.read();
  await system.deliver(back, 2);
  const reloaded = screen("gwe.eduptl.kr", `${label} 2`);
  await reloaded.deliver(back, 1);
  assert.equal(last(back, side), 2, `${name}: 새로 고치면 같은 숫자여도 반영`);
}

// 건수 칸에서 메뉴까지 열기: 눌러도 되는 쪽만 런처에 묻고, 글자는 런처가 준 것만 쓴다.
{
  const back = relay({});
  assert.deepEqual(await back.ask({ kind: "desk-go", side: "move" }), { text: "" }, "문서진행은 묻지 않고 빈 응답");
  assert.deepEqual(await back.ask({ kind: "desk-go", side: "fine" }), { text: "" }, "결재는 메뉴를 누르지 않음");
  assert.equal(back.goPosts.length, 0, "허용되지 않은 쪽은 런처에 묻지 않음");
  assert.deepEqual(await back.ask({ kind: "desk-go", side: "neis" }), { text: "미결/협조함" }, "나이스는 런처가 준 글자");
  assert.equal(back.goPosts.length, 1);
  assert.equal(back.goPosts[0].side, "neis");
  assert.equal(back.goPosts[0].done, false);
  assert.equal(back.goPosts[0].gate, "0".repeat(32), "확인 값을 함께 보냄");
  await back.ask({ kind: "desk-go", side: "neis", done: true });
  assert.equal(back.goPosts.at(-1)?.done, true, "누른 뒤에는 끝났다고 알림");
}

console.log("check:desk ok");
