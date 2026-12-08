(function () {
  "use strict";
  if (globalThis.__deskLinePage) return;
  globalThis.__deskLinePage = true;

  function sideOf(host) {
    if (host === "eduptl.kr" || host.endsWith(".eduptl.kr") || host === "neis.go.kr" || host.endsWith(".neis.go.kr")) return "neis";
    if (host === "klef.go.kr" || host.endsWith(".klef.go.kr") || host === "klef.gwe.go.kr") return "fine";
    return "";
  }

  const side = sideOf(location.hostname.toLowerCase());
  if (!side) return;
  const mark = side === "neis" ? "미결/협조함" : "결재(긴급)";

  function readLine() {
    const text = document.body ? document.body.innerText : "";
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

  function send() {
    const line = readLine();
    try {
      chrome.runtime.sendMessage({ kind: "desk", side: side, hit: line.hit, n: line.n });
    } catch (_) {}
  }

  send();
  window.setTimeout(send, 2000);
  window.setTimeout(send, 6000);
  window.setTimeout(send, 15000);
  window.setInterval(send, 30000);
})();
