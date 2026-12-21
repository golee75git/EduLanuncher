"use strict";

const rows = {
  fine: { open: false, known: false, n: 0, who: "" },
  neis: { open: false, known: false, n: 0, who: "" },
  data: { open: false, known: false, n: 0, who: "" },
  move: { open: false, known: false, n: 0, who: "" }
};

// 서비스 워커는 쉬었다가 다시 뜬다. 마지막 값은 브라우저를 닫을 때까지 남긴다.
var ready = chrome.storage.session
  .get("rows")
  .then(function (saved) {
    if (!saved || !saved.rows) return;
    for (var side in rows) {
      if (saved.rows[side]) rows[side] = saved.rows[side];
    }
  })
  .catch(function () {});

function keep() {
  chrome.storage.session.set({ rows: rows }).catch(function () {});
}

function whoOf(sender) {
  const tab = sender && sender.tab ? sender.tab.id : 0;
  const frame = sender && typeof sender.frameId === "number" ? sender.frameId : 0;
  return String(tab) + ":" + String(frame);
}

function post(side) {
  fetch(chrome.runtime.getURL("count-gate.txt"))
    .then(function (res) {
      return res.text();
    })
    .then(function (text) {
      const row = rows[side];
      const body = JSON.stringify({
        side: side,
        ready: row.open,
        n: row.open ? row.n : 0,
        gate: text.trim()
      });
      return fetch("http://127.0.0.1:49221/desk-line", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: body
      });
    })
    .catch(function () {});
}

var READ_ALARM = "desk-reread";
var READ_URLS = [
  "https://*.eduptl.kr/*",
  "https://*.neis.go.kr/*",
  "https://*.klef.go.kr/*",
  "https://klef.gwe.go.kr/*"
];

function rereadOpenTabs() {
  chrome.tabs.query({ url: READ_URLS }, function (tabs) {
    if (!tabs) return;
    for (var i = 0; i < tabs.length; i += 1) {
      var tabId = tabs[i].id;
      if (typeof tabId !== "number") continue;
      chrome.scripting.executeScript({
        target: { tabId: tabId, allFrames: true },
        func: function () {
          var read = globalThis.__deskLineRead;
          if (typeof read === "function") read();
        }
      }).catch(function () {});
    }
  });
}

chrome.alarms.onAlarm.addListener(function (alarm) {
  if (!alarm || alarm.name !== READ_ALARM) return;
  rereadOpenTabs();
});

chrome.alarms.create(READ_ALARM, { delayInMinutes: 1, periodInMinutes: 1 });

function take(message, who) {
  const row = rows[message.side];
  if (message.hit === true) {
    const n = message.n;
    if (!Number.isInteger(n) || n < 0 || n > 99999) return;
    // 바뀐 숫자와 새로 연 화면만 새 값이다. 업무포털에 남은 옛 숫자를
    // 다시 읽은 것은 에듀파인·나이스에서 온 값을 덮지 않는다.
    if (message.changed === true || !row.known) {
      row.known = true;
      row.n = n;
      row.who = who;
    }
    row.open = true;
    keep();
    post(message.side);
    return;
  }
  if (row.who && row.who !== who) return;
  row.open = false;
  row.who = "";
  keep();
  post(message.side);
}

// 건수 칸에서 메뉴까지 여는 요청. 눌러야 할 글자는 런처가 정해 돌려주고, 여기서는 받아 전하기만 한다.
function askGo(side, done, note) {
  return fetch(chrome.runtime.getURL("count-gate.txt"))
    .then(function (res) {
      return res.text();
    })
    .then(function (text) {
      return fetch("http://127.0.0.1:49221/desk-go", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(note ? { side: side, note: note, gate: text.trim() } : { side: side, done: done === true, gate: text.trim() })
      });
    })
    .then(function (res) {
      if (res.status !== 200) return "";
      return res.json().then(function (body) {
        return body && typeof body.text === "string" ? body.text : "";
      });
    })
    .catch(function () {
      return "";
    });
}

var GO_NOTES = ["ask", "pressed", "covered", "missing", "stale"];

chrome.runtime.onMessage.addListener(function (message, sender, sendResponse) {
  // 화면이 알리는 진행 상황. 정해 둔 코드만 런처에 전한다.
  if (message && message.kind === "desk-go-note") {
    if (message.side === "neis" && GO_NOTES.indexOf(message.code) >= 0) {
      askGo(message.side, false, message.code);
    }
    return false;
  }
  if (message && message.kind === "desk-go") {
    if (message.side !== "neis") {
      sendResponse({ text: "" });
      return false;
    }
    askGo(message.side, message.done === true).then(function (text) {
      sendResponse({ text: text });
    });
    return true;
  }
  if (!message || message.kind !== "desk") return;
  if (message.side !== "fine" && message.side !== "neis" && message.side !== "data" && message.side !== "move") return;
  const who = whoOf(sender);
  ready = ready.then(function () {
    take(message, who);
  });
});
