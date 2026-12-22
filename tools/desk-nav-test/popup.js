"use strict";

const VERSION = "0.2.0";
const KEYS = ["결재", "문서", "함", "미결", "협조", "진행", "내부승인", "요청", "접수", "기안", "메뉴"];

const outBox = document.getElementById("out");
const stateBox = document.getElementById("state");
const pressButton = document.getElementById("press");
let found = null;

function show(data) {
  outBox.value = JSON.stringify(data, null, 2);
}

function say(text) {
  stateBox.textContent = text;
}

async function activeTab() {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab || tab.id === undefined) {
    throw new Error("열려 있는 탭을 찾지 못했습니다.");
  }
  return tab;
}

function addressOf(tab) {
  try {
    const url = new URL(tab.url || "");
    return url.origin + url.pathname;
  } catch {
    return "";
  }
}

/* 아래 두 함수는 화면 안(각 프레임)에서 실행되므로 바깥 값을 쓰지 않는다. */

function readInFrame(keys) {
  const cap = 80;
  const scan = 5000;
  const result = { frame: location.origin + location.pathname, title: document.title.slice(0, 40), top: window === window.top, seen: 0, items: [] };
  const shown = (el) => {
    const box = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    return box.width > 0 && box.height > 0 && style.visibility !== "hidden" && style.display !== "none";
  };
  const pathOf = (el) => {
    const parts = [];
    for (let node = el; node && parts.length < 3 && node.nodeType === 1; node = node.parentElement) {
      let part = node.tagName.toLowerCase();
      if (node.id) part += "#" + node.id.slice(0, 20);
      else if (typeof node.className === "string" && node.className.trim()) part += "." + node.className.trim().split(/\s+/)[0].slice(0, 20);
      parts.unshift(part);
    }
    return parts.join(">");
  };
  const taken = new Set();
  let index = 0;
  for (const el of document.querySelectorAll("*")) {
    if (++index > scan || result.items.length >= cap) break;
    const text = (el.innerText || "").trim().replace(/\s+/g, " ");
    if (!text || text.length > 30 || !keys.some((key) => text.includes(key))) continue;
    // 안에 같은 조건의 메뉴가 따로 있으면 묶음이므로 건너뛰고, 가장 안쪽 메뉴만 남긴다.
    const inner = (child) => {
      const value = (child.innerText || "").trim().replace(/\s+/g, " ");
      return value && value.length <= 30 && keys.some((key) => value.includes(key));
    };
    if ([...el.children].some(inner)) continue;
    if (!shown(el)) continue;
    result.seen += 1;
    const path = pathOf(el);
    const mark = path + "|" + text;
    if (taken.has(mark)) continue;
    taken.add(mark);
    const clickable = el.matches("a,button,[role=menuitem],[role=tab],[onclick]") || getComputedStyle(el).cursor === "pointer";
    const box = el.getBoundingClientRect();
    result.items.push({
      text,
      path,
      clickable,
      cls: typeof el.className === "string" ? el.className.trim().split(/\s+/).slice(0, 3).join(" ") : "",
      rect: [Math.round(box.left), Math.round(box.top), Math.round(box.width), Math.round(box.height)],
    });
  }
  return result;
}

function findInFrame(want) {
  const clean = (value) => (value || "").trim().replace(/\s+/g, " ");
  const strip = (value) => clean(value).replace(/\s*[|(]*\s*\d+\s*\)?\s*[|]*\s*$/, "");
  const target = clean(want);
  const hits = [];
  let index = 0;
  for (const el of document.querySelectorAll("*")) {
    if (++index > 5000 || hits.length >= 8) break;
    const text = clean(el.innerText);
    if (!text || text.length > 40) continue;
    const exact = text === target || strip(text) === strip(target);
    if (!exact && !text.includes(target)) continue;
    // 같은 글자를 가진 안쪽 요소가 따로 있으면 그쪽만 남긴다.
    if ([...el.children].some((child) => clean(child.innerText).includes(target))) continue;
    const box = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    if (box.width <= 0 || box.height <= 0 || style.visibility === "hidden" || style.display === "none") continue;
    hits.push({
      text,
      exact,
      tag: el.tagName.toLowerCase(),
      cls: typeof el.className === "string" ? el.className.trim().split(/\s+/).slice(0, 3).join(" ") : "",
      rect: [Math.round(box.left), Math.round(box.top), Math.round(box.width), Math.round(box.height)],
    });
  }
  hits.sort((a, b) => Number(b.exact) - Number(a.exact));
  return { frame: location.origin + location.pathname, count: hits.length, hits };
}

function pressInFrame(want, order) {
  const clean = (value) => (value || "").trim().replace(/\s+/g, " ");
  const strip = (value) => clean(value).replace(/\s*[|(]*\s*\d+\s*\)?\s*[|]*\s*$/, "");
  const target = clean(want);
  const picks = [];
  let index = 0;
  for (const el of document.querySelectorAll("*")) {
    if (++index > 5000) break;
    const text = clean(el.innerText);
    if (!text || text.length > 40) continue;
    const exact = text === target || strip(text) === strip(target);
    if (!exact && !text.includes(target)) continue;
    if ([...el.children].some((child) => clean(child.innerText).includes(target))) continue;
    const box = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    if (box.width <= 0 || box.height <= 0 || style.visibility === "hidden" || style.display === "none") continue;
    picks.push({ el, exact, box, text });
  }
  picks.sort((a, b) => Number(b.exact) - Number(a.exact));
  const pick = picks[Math.max(0, Math.min(picks.length - 1, order | 0))];
  if (!pick) return { pressed: false, frame: location.origin + location.pathname };
  const x = Math.round(pick.box.left + pick.box.width / 2);
  const y = Math.round(pick.box.top + pick.box.height / 2);
  // 실제 클릭처럼 그 자리에서 맨 위에 있는 요소에 좌표가 든 동작을 보낸다.
  const spot = document.elementFromPoint(x, y) || pick.el;
  const base = { bubbles: true, cancelable: true, composed: true, view: window, clientX: x, clientY: y, button: 0, buttons: 1 };
  const steps = [
    ["pointerover", PointerEvent], ["pointerdown", PointerEvent], ["mousedown", MouseEvent],
    ["pointerup", PointerEvent], ["mouseup", MouseEvent], ["click", MouseEvent],
  ];
  for (const [type, Kind] of steps) {
    spot.dispatchEvent(new Kind(type, { ...base, buttons: type.endsWith("up") || type === "click" ? 0 : 1, pointerId: 1, isPrimary: true }));
  }
  return {
    pressed: true,
    frame: location.origin + location.pathname,
    text: pick.text,
    exact: pick.exact,
    sentTo: spot.tagName.toLowerCase() + (typeof spot.className === "string" && spot.className ? "." + spot.className.trim().split(/\s+/)[0] : ""),
    at: [x, y],
  };
}

document.getElementById("read").addEventListener("click", async () => {
  say("읽는 중...");
  found = null;
  pressButton.disabled = true;
  try {
    const tab = await activeTab();
    const frames = await chrome.scripting.executeScript({ target: { tabId: tab.id, allFrames: true }, func: readInFrame, args: [KEYS] });
    show({
      kind: "구조 읽기",
      version: VERSION,
      time: new Date().toISOString(),
      tabAddress: addressOf(tab),
      frames: frames.map((entry) => ({ frameId: entry.frameId, ...entry.result })).filter((entry) => entry.items && entry.items.length),
      frameCount: frames.length,
    });
    say("끝났습니다. 결과를 복사해 전달하세요.");
  } catch (error) {
    show({ kind: "구조 읽기", error: String(error && error.message ? error.message : error) });
    say("읽지 못했습니다.");
  }
});

document.getElementById("find").addEventListener("click", async () => {
  const want = document.getElementById("want").value.trim();
  found = null;
  pressButton.disabled = true;
  if (!want) {
    say("눌러 볼 메뉴 글자를 적으세요.");
    return;
  }
  say("찾는 중...");
  try {
    const tab = await activeTab();
    const frames = await chrome.scripting.executeScript({ target: { tabId: tab.id, allFrames: true }, func: findInFrame, args: [want] });
    const hits = frames.map((entry) => ({ frameId: entry.frameId, ...entry.result })).filter((entry) => entry.count > 0);
    show({ kind: "찾기", version: VERSION, want, tabAddress: addressOf(tab), matches: hits });
    if (hits.length) {
      found = { tabId: tab.id, frameId: hits[0].frameId, want };
      pressButton.disabled = false;
      say("찾았습니다. 첫 번째 것을 눌러 볼 수 있습니다.");
    } else {
      say("보이는 메뉴에서 찾지 못했습니다.");
    }
  } catch (error) {
    show({ kind: "찾기", error: String(error && error.message ? error.message : error) });
    say("찾지 못했습니다.");
  }
});

pressButton.addEventListener("click", async () => {
  if (!found) return;
  const { tabId, frameId, want } = found;
  pressButton.disabled = true;
  say("누르는 중...");
  try {
    const before = addressOf(await chrome.tabs.get(tabId));
    const [outcome] = await chrome.scripting.executeScript({ target: { tabId, frameIds: [frameId] }, func: pressInFrame, args: [want, 0] });
    await new Promise((resolve) => setTimeout(resolve, 1500));
    const after = addressOf(await chrome.tabs.get(tabId));
    show({ kind: "누르기", version: VERSION, want, result: outcome.result, tabAddressBefore: before, tabAddressAfter: after, addressChanged: before !== after });
    say("눌렀습니다. 화면이 바뀌었는지 보고, 구조 읽기를 다시 해 보세요.");
  } catch (error) {
    show({ kind: "누르기", error: String(error && error.message ? error.message : error) });
    say("누르지 못했습니다.");
  } finally {
    found = null;
  }
});

document.getElementById("copy").addEventListener("click", async () => {
  try {
    await navigator.clipboard.writeText(outBox.value);
    say("복사했습니다.");
  } catch {
    outBox.select();
    say("복사하지 못했습니다. 글자를 직접 선택해 복사하세요.");
  }
});
