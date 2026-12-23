// 글자 다듬기 변환 규칙 확인. 값은 모두 지어낸 것이다.
import assert from "node:assert/strict";
import { fixLines, type FixOptions } from "../src/services/textFixService.ts";
import { editText, type EditOptions } from "../src/services/textEditService.ts";

function one(input: string, options: FixOptions): string {
  const result = fixLines(input, options);
  return result.failed.length > 0 ? "실패" : result.text;
}

const phone: FixOptions = { mode: "phone" };
assert.equal(one("01012345678", phone), "010-1234-5678");
assert.equal(one("010 1234 5678", phone), "010-1234-5678");
assert.equal(one("0212345678", phone), "02-1234-5678");
assert.equal(one("021234567", phone), "02-123-4567");
assert.equal(one("0331234567", phone), "033-123-4567");
assert.equal(one("15881234", phone), "1588-1234");
assert.equal(one("1012345678", phone), "실패"); // 엑셀에서 앞의 0이 빠진 값
assert.equal(one("12345", phone), "실패");

assert.equal(one("1234567890", { mode: "biz" }), "123-45-67890");
assert.equal(one("123456789", { mode: "biz" }), "실패");

const custom: FixOptions = { mode: "custom", pattern: "###-##-####" };
assert.equal(one("123456789", custom), "123-45-6789");
assert.equal(one("12345678", custom), "실패");
assert.equal(one("AB1234", { mode: "custom", pattern: "##-####호" }), "AB-1234호");
assert.equal(one("1234", { mode: "custom", pattern: "---" }), "실패");

const date: FixOptions = { mode: "date" };
assert.equal(one("20261223", date), "2026. 12. 23.");
assert.equal(one("2026-1-5", date), "2026. 1. 5.");
assert.equal(one("2026. 12. 23.", date), "2026. 12. 23.");
assert.equal(one("20260231", date), "실패");

const comma: FixOptions = { mode: "comma" };
assert.equal(one("1234567", comma), "1,234,567");
assert.equal(one("-1234.5", comma), "-1,234.5");
assert.equal(one("1,234,567", comma), "1,234,567");
assert.equal(one("12345678901234567890", comma), "12,345,678,901,234,567,890");
assert.equal(one("007", comma), "실패");

assert.equal(one("7", { mode: "pad", width: 3 }), "007");
assert.equal(one("1234", { mode: "pad", width: 3 }), "1234");
assert.equal(one("7번", { mode: "pad", width: 3 }), "실패");

assert.equal(one("010-1234-5678", { mode: "strip" }), "01012345678");
assert.equal(one("(033) 123.4567", { mode: "strip" }), "0331234567");

const money: FixOptions = { mode: "money" };
assert.equal(one("113560", money), "금113,560원(금일십일만삼천오백육십원)");
assert.equal(one("금113,560원", money), "금113,560원(금일십일만삼천오백육십원)");
assert.equal(one("10000", money), "금10,000원(금일만원)");
assert.equal(one("100000000", money), "금100,000,000원(금일억원)");
assert.equal(one("1000000001", money), "금1,000,000,001원(금일십억일원)");
assert.equal(one("0", money), "금0원(금영원)");
assert.equal(one("-100", money), "실패");
assert.equal(one("100.5", money), "실패");
assert.equal(one("12345678901234567", money), "실패");

const mask: FixOptions = { mode: "mask" };
assert.equal(one("01012345678", mask), "010-****-5678");
assert.equal(one("033-123-4567", mask), "033-***-4567");
assert.equal(one("000101-3123456", mask), "000101-3******");
assert.equal(one("0001013123456", mask), "000101-3******");
assert.equal(one("홍길", mask), "홍○");
assert.equal(one("홍길동", mask), "홍○동");
assert.equal(one("남궁길동", mask), "남○○동");
assert.equal(one("123-45-678901", mask), "123-**-678901");
assert.equal(one("12345678901234", mask), "123********234");
assert.equal(one("2026-12-23", mask), "실패");
assert.equal(one("홍길동 010-1234-5678", mask), "실패");
assert.equal(one("1234", mask), "실패");

// 엑셀 한 열을 붙여 넣으면 줄 위치가 그대로여야 한다.
const many = fixLines("01012345678\r\n\r\n없음\r\n", phone);
assert.equal(many.text, "010-1234-5678\n\n없음");
assert.deepEqual(many.failed, [3]);
assert.equal(many.done, 1);
assert.equal(fixLines("1\t2", comma).failed.length, 1);
assert.equal(fixLines("", comma).text, "");

// 텍스트 편집
const edit = (input: string, options: EditOptions) => editText(input, options).text;
assert.equal(edit("가\n\n나", { op: "insert", where: "head", value: "- " }), "- 가\n\n- 나");
assert.equal(edit("가나", { op: "insert", where: "tail", value: "님" }), "가나님");
assert.equal(edit("가나다", { op: "insert", where: "at", value: "-", at: 2 }), "가나-다");
assert.equal(edit("가", { op: "insert", where: "at", value: "-", at: 5 }), "가");
assert.equal(edit("(주)가나 (주)", { op: "delete", what: "text", value: "(주)" }), "가나 ");
assert.equal(edit("abcde", { op: "delete", what: "head", count: 2 }), "cde");
assert.equal(edit("abcde", { op: "delete", what: "tail", count: 2 }), "abc");
assert.equal(edit("ab", { op: "delete", what: "tail", count: 9 }), "");
assert.equal(edit("a.b A.B", { op: "replace", find: "a.b", to: "$1", anyCase: false }), "$1 A.B");
assert.equal(editText("a.b A.B", { op: "replace", find: "a.b", to: "x", anyCase: true }).note, "2곳을 바꿨습니다.");
assert.equal(edit("  가   나  \n\n 다 ", { op: "space", trim: true, squeeze: true, strip: false, blank: true, join: "none" }), "가 나\n다");
assert.equal(edit("가 나\t다", { op: "space", trim: false, squeeze: false, strip: true, blank: false, join: "none" }), "가나다");
assert.equal(edit("학교 예산\n집행 안내\n※ 유의\n\n끝", { op: "space", trim: true, squeeze: false, strip: false, blank: false, join: "space" }), "학교 예산 집행 안내\n※ 유의\n\n끝");
assert.equal(edit("예\n산", { op: "space", trim: true, squeeze: false, strip: false, blank: false, join: "tight" }), "예산");
assert.equal(edit("나\n가\n나 \n\n가", { op: "unique", loose: false }), "나\n가\n");
assert.equal(edit("A b\nab", { op: "unique", loose: true }), "A b");
assert.equal(edit("10반\n2반\n\n1반", { op: "sort", down: false }), "1반\n2반\n10반");
assert.equal(edit("가\n다\n나", { op: "sort", down: true }), "다\n나\n가");
assert.equal(edit("가\n\n나", { op: "number", style: "dot", start: 3 }), "3. 가\n\n4. 나");
assert.equal(edit("가", { op: "number", style: "circle", start: 2 }), "② 가");
assert.equal(edit("가", { op: "number", style: "korean", start: 2 }), "나. 가");
assert.equal(edit("가", { op: "number", style: "circle", start: 30 }), "30. 가");
assert.equal(edit("김 \n\n이\n박", { op: "join", separator: ", " }), "김, 이, 박");
assert.equal(edit("김, 이,,박", { op: "split", separator: "," }), "김\n이\n박");
assert.equal(edit("abc dEF", { op: "case", to: "upper" }), "ABC DEF");
assert.equal(edit("abc DEF", { op: "case", to: "title" }), "Abc Def");
assert.equal(edit("", { op: "sort", down: false }), "");

console.log("글자 다듬기 확인을 통과했습니다.");
