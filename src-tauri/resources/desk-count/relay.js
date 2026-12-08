"use strict";

const lines = {
  fine: { ready: false, n: 0, top: false },
  neis: { ready: false, n: 0, top: false }
};

function post(side) {
  const row = lines[side];
  const body = JSON.stringify({ side: side, ready: row.ready, n: row.n });
  fetch("http://127.0.0.1:49221/desk-line", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: body
  }).catch(function () {});
}

chrome.runtime.onMessage.addListener(function (message) {
  if (!message || message.kind !== "desk") return;
  if (message.side !== "fine" && message.side !== "neis") return;
  const n = message.n;
  if (message.ready === true) {
    if (!Number.isInteger(n) || n < 0 || n > 99999) return;
    lines[message.side] = { ready: true, n: n, top: message.top === true };
    post(message.side);
    return;
  }
  if (message.top !== true) return;
  lines[message.side] = { ready: false, n: 0, top: true };
  post(message.side);
});
