(function () {
  "use strict";
  if (globalThis.__deskLinePage) return;
  globalThis.__deskLinePage = true;

  function sideOf(host) {
    if (host === "eduptl.kr" || host.endsWith(".eduptl.kr")) return "neis";
    if (host === "klef.go.kr" || host.endsWith(".klef.go.kr") || host === "klef.gwe.go.kr") return "fine";
    return "";
  }

  const side = sideOf(location.hostname.toLowerCase());
  if (!side) return;
  const mark = side === "neis" ? "미결/협조함" : "결재(긴급)";

  function readLine() {
    const text = document.body ? document.body.innerText : "";
    const at = text.indexOf(mark);
    if (at < 0) return { ready: false, n: 0 };
    const tail = text.slice(at + mark.length, at + mark.length + 16);
    const found = /^\s{0,8}(\d{1,5})/.exec(tail);
    if (!found) return { ready: false, n: 0 };
    return { ready: true, n: Number(found[1]) };
  }

  function send() {
    const line = readLine();
    try {
      chrome.runtime.sendMessage({
        kind: "desk",
        side: side,
        ready: line.ready,
        n: line.n,
        top: window.top === window
      });
    } catch (_) {}
  }

  send();
  window.setInterval(send, 90000);
})();
