import assert from "node:assert/strict";
import {
  asReferenceSites,
  outboundUrl,
  queryHeld,
  templateFromResult,
} from "../src/services/referenceSiteRules.ts";

const host = "example.go.kr";

assert.equal(
  templateFromResult("https://example.go.kr/s?q=%ED%95%99%EA%B5%90&p=1", host),
  "https://example.go.kr/s?q={q}&p=1",
);
assert.equal(
  templateFromResult("https://example.go.kr/s?q=%ed%95%99%ea%b5%90", host),
  "https://example.go.kr/s?q={q}",
);
assert.equal(templateFromResult("https://example.go.kr/s/학교", host), "https://example.go.kr/s/{q}");
assert.equal(
  templateFromResult("https://example.go.kr/s?q=%C7%D0%B1%B3", host),
  null,
  "EUC-KR 사이트는 검색어를 그 방식으로 만들 수 없어 구글 검색으로 둔다",
);
assert.equal(templateFromResult("https://other.example.com/s?q=학교", host), null);
assert.equal(templateFromResult("https://example.go.kr.evil.com/s?q=학교", host), null);
assert.equal(templateFromResult("https://example.go.kr/s?q=abc", host), null);

const base = { id: "a", name: "가", host };
assert.equal(
  outboundUrl({ ...base, kind: "site", template: "https://example.go.kr/s?q={q}" }, "여비 $& 정산"),
  "https://example.go.kr/s?q=%EC%97%AC%EB%B9%84%20%24%26%20%EC%A0%95%EC%82%B0",
);
assert.equal(
  outboundUrl({ ...base, kind: "google" }, "여비"),
  "https://www.google.com/search?q=site%3Aexample.go.kr%20%EC%97%AC%EB%B9%84",
);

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
