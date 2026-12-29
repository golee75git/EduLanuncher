import assert from "node:assert/strict";
import {
  asReferenceSites,
  autoWindowUrl,
  outboundUrl,
  queryHeld,
  referenceName,
} from "../src/services/referenceSiteRules.ts";

const host = "example.go.kr";

const base = { id: "a", name: "가", host };
assert.equal(
  outboundUrl({ ...base, kind: "site", template: "https://example.go.kr/s?q={q}" }, "여비 $& 정산"),
  "https://example.go.kr/s?q=%EC%97%AC%EB%B9%84%20%24%26%20%EC%A0%95%EC%82%B0",
);
assert.equal(
  outboundUrl({ ...base, kind: "google" }, "여비"),
  "https://www.google.com/search?q=site%3Aexample.go.kr%20%EC%97%AC%EB%B9%84",
);

const boxSite = { ...base, kind: "site" as const, template: "https://example.go.kr/s?q={q}" };
assert.equal(autoWindowUrl([{ ...base, kind: "google" }, boxSite], "ab"), "https://example.go.kr/s?q=ab");
assert.equal(autoWindowUrl([{ ...base, kind: "google" }], "ab"), null);
assert.equal(autoWindowUrl([boxSite], "010-1234-5678"), null);
assert.deepEqual(asReferenceSites([{ ...base, kind: "app", tool: "search_x" }]), [
  { ...base, kind: "app", tool: "search_x", path: "/mcp" },
]);

assert.equal(referenceName("  교행노트  ", "ghnote.net"), "교행노트");
assert.equal(referenceName("https://gaihub.net/programs", "gaihub.net"), "gaihub.net");
assert.equal(referenceName(undefined, "www.law.go.kr"), "law.go.kr");
assert.equal(referenceName("가".repeat(50), host).length, 30);

assert.equal(queryHeld("여비 정산"), false);
assert.equal(queryHeld("홍길동 hong@example.com"), true);
assert.equal(queryHeld("010-1234-5678"), true);

assert.deepEqual(asReferenceSites("깨짐"), []);
assert.deepEqual(
  asReferenceSites([
    null,
    { id: "a", name: "가", host, kind: "google" },
    { id: "a", name: "중복", host, kind: "google" },
    { id: "b", name: "도구 없음", host, kind: "app" },
    { id: "c", name: "남의 주소", host, kind: "site", template: "https://evil.com/?q={q}" },
    { id: "d", name: "", host, kind: "google" },
    { id: "e", name: "주소 이상", host: "a b", kind: "google" },
  ]),
  [{ id: "a", name: "가", host, kind: "google" }],
);
assert.equal(
  asReferenceSites(Array.from({ length: 15 }, (_, i) => ({ id: `${i}`, name: "n", host, kind: "google" }))).length,
  10,
);

console.log("참고 사이트 규칙 확인 완료");
