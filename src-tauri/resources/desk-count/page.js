(function () {
  "use strict";
  if (globalThis.__deskLinePage) return;
  globalThis.__deskLinePage = true;

  const host = location.hostname.toLowerCase();
  const portal = host === "eduptl.kr" || host.endsWith(".eduptl.kr");
  const neisHost = portal || host === "neis.go.kr" || host.endsWith(".neis.go.kr");
  const fineHost = host === "klef.go.kr" || host.endsWith(".klef.go.kr") || host === "klef.gwe.go.kr";
  const jobs = [];
  if (neisHost) jobs.push({ side: "neis", mark: "미결/협조함" });
  if (portal) jobs.push({ side: "data", mark: "내부승인(요청)" });
  if (fineHost || portal) {
    jobs.push({ side: "fine", mark: "결재(긴급)" });
    jobs.push({ side: "move", mark: "문서진행" });
  }
  if (!jobs.length) return;

  function readMark(text, mark) {
    const at = text.indexOf(mark);
    if (at < 0) return { hit: false, n: 0 };
    let i = at + mark.length;
    const end = Math.min(text.length, i + 40);
    while (i < end) {
      const code = text.charCodeAt(i);
      if (code > 32 && code !== 160) break;
      i += 1;
    }
    let n = 0;
    let digits = 0;
    while (i < end && digits < 5) {
      const code = text.charCodeAt(i);
      if (code < 48 || code > 57) break;
      n = n * 10 + (code - 48);
      digits += 1;
      i += 1;
    }
    if (!digits) return { hit: false, n: 0 };
    return { hit: true, n: n };
  }

  function pageText() {
    const body = document.body;
    if (!body) return "";
    if (document.visibilityState === "hidden") return body.textContent || "";
    return body.innerText || "";
  }

  // 이 화면에서 마지막으로 읽은 숫자. 화면을 새로 열면 비어 있다.
  const last = {};

  function send() {
    const text = pageText();
    const hidden = document.visibilityState === "hidden";
    for (let i = 0; i < jobs.length; i += 1) {
      const job = jobs[i];
      const line = readMark(text, job.mark);
      if (hidden && !line.hit) continue;
      try {
        const changed = line.hit && last[job.side] !== line.n;
        chrome.runtime.sendMessage({ kind: "desk", side: job.side, hit: line.hit, n: line.n, changed: changed });
        if (line.hit) last[job.side] = line.n;
      } catch (_) {}
    }
  }

  // 건수 칸에서 메뉴까지 열기. 런처가 맡긴 요청이 있을 때만, 정해 준 메뉴 글자 하나를 한 번 누른다.
  const goSides = [];
  if (neisHost) goSides.push("neis");
  let goPressed = false;

  function clean(value) {
    return (value || "").trim().replace(/\s+/g, " ");
  }

  function shownBox(el) {
    const box = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    if (box.width <= 0 || box.height <= 0 || style.visibility === "hidden" || style.display === "none") return null;
    return box;
  }

  // 건수가 붙은 글자(미결/협조함 3, 미결/협조함(3))도 같은 메뉴로 본다.
  function plain(value) {
    return clean(value).replace(/\s*[|(]*\s*\d+\s*\)?\s*[|]*\s*$/, "");
  }

  // 글자가 같은 메뉴(없으면 그 글자를 담은 짧은 메뉴) 중, 눈에 보이고 팝업 같은 것에 덮이지 않은 것을 찾는다.
  function findMenu(text) {
    let near = null;
    let index = 0;
    const all = document.querySelectorAll("*");
    for (let i = 0; i < all.length; i += 1) {
      const el = all[i];
      index += 1;
      if (index > 5000) break;
      const own = clean(el.innerText);
      if (!own || own.length > 40) continue;
      const exact = own === text || plain(own) === text;
      if (!exact && own.indexOf(text) < 0) continue;
      let inner = false;
      for (let c = 0; c < el.children.length; c += 1) {
        if (clean(el.children[c].innerText).indexOf(text) >= 0) inner = true;
      }
      if (inner) continue;
      const box = shownBox(el);
      if (!box) continue;
      const x = Math.round(box.left + box.width / 2);
      const y = Math.round(box.top + box.height / 2);
      const spot = document.elementFromPoint(x, y);
      if (!spot || !(spot === el || el.contains(spot) || spot.contains(el))) continue;
      const found = { x: x, y: y, spot: spot };
      if (exact) return found;
      if (!near) near = found;
    }
    return near;
  }

  function pressAt(found) {
    const base = { bubbles: true, cancelable: true, composed: true, view: window, clientX: found.x, clientY: found.y, button: 0 };
    const steps = [["pointerover", PointerEvent], ["pointerdown", PointerEvent], ["mousedown", MouseEvent], ["pointerup", PointerEvent], ["mouseup", MouseEvent], ["click", MouseEvent]];
    for (let i = 0; i < steps.length; i += 1) {
      const type = steps[i][0];
      const Kind = steps[i][1];
      const opts = Object.assign({}, base, { buttons: type.endsWith("up") || type === "click" ? 0 : 1, pointerId: 1, isPrimary: true });
      found.spot.dispatchEvent(new Kind(type, opts));
    }
  }

  function askGo(side, done) {
    return new Promise(function (resolve) {
      try {
        chrome.runtime.sendMessage({ kind: "desk-go", side: side, done: done === true }, function (res) {
          void chrome.runtime.lastError;
          resolve(res && typeof res.text === "string" ? res.text : "");
        });
      } catch (_) {
        resolve("");
      }
    });
  }

  function goOnce(side) {
    askGo(side, false).then(function (text) {
      if (!text) return;
      const started = Date.now();
      const timer = window.setInterval(function () {
        if (goPressed || Date.now() - started > 15000) {
          window.clearInterval(timer);
          return;
        }
        const found = findMenu(text);
        if (!found) return;
        goPressed = true;
        window.clearInterval(timer);
        // 다른 프레임이 먼저 눌렀거나 요청이 끝났으면 누르지 않는다.
        askGo(side, false).then(function (again) {
          if (again !== text) return;
          pressAt(found);
          askGo(side, true);
        });
      }, 600);
    });
  }

  globalThis.__deskLineRead = send;
  try {
    chrome.runtime.onMessage.addListener(function (message) {
      if (!message || message.kind !== "desk-again") return;
      send();
    });
  } catch (_) {}

  for (let i = 0; i < goSides.length; i += 1) goOnce(goSides[i]);
  send();
  window.setTimeout(send, 2000);
  window.setTimeout(send, 6000);
  window.setTimeout(send, 15000);
  window.setInterval(send, 30000);
})();
