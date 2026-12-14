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

  globalThis.__deskLineRead = send;
  try {
    chrome.runtime.onMessage.addListener(function (message) {
      if (!message || message.kind !== "desk-again") return;
      send();
    });
  } catch (_) {}

  send();
  window.setTimeout(send, 2000);
  window.setTimeout(send, 6000);
  window.setTimeout(send, 15000);
  window.setInterval(send, 30000);
})();
