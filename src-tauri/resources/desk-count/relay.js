"use strict";

const rows = {
  fine: { open: false, n: 0, who: "" },
  neis: { open: false, n: 0, who: "" },
  data: { open: false, n: 0, who: "" },
  move: { open: false, n: 0, who: "" }
};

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

chrome.runtime.onMessage.addListener(function (message, sender) {
  if (!message || message.kind !== "desk") return;
  if (message.side !== "fine" && message.side !== "neis" && message.side !== "data" && message.side !== "move") return;
  const row = rows[message.side];
  const who = whoOf(sender);
  if (message.hit === true) {
    const n = message.n;
    if (!Number.isInteger(n) || n < 0 || n > 99999) return;
    row.open = true;
    row.n = n;
    row.who = who;
    post(message.side);
    return;
  }
  if (row.who && row.who !== who) return;
  row.open = false;
  row.n = 0;
  row.who = "";
  post(message.side);
});
