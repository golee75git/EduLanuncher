/** 붙여 넣은 값을 한 줄에 하나씩 바꾼다. 화면이나 저장소에 기대지 않는다. */

export type FixMode = "phone" | "biz" | "custom" | "date" | "comma" | "pad" | "strip" | "money" | "mask";

export interface FixOptions {
  mode: FixMode;
  /** custom: # 자리에 글자를 차례로 넣는다. */
  pattern?: string;
  /** pad: 맞출 자리 수 */
  width?: number;
}

export interface FixResult {
  text: string;
  done: number;
  /** 바꾸지 못해 그대로 둔 줄 번호(1부터) */
  failed: number[];
}

export const MAX_FIX_LINES = 10_000;
const MAX_LINE = 200;

function bareDigits(value: string): string | null {
  const bare = value.replace(/[\s\-./()]/g, "");
  return /^\d+$/.test(bare) ? bare : null;
}

function phone(value: string): string | null {
  const bare = bareDigits(value);
  if (!bare) {
    return null;
  }
  if (/^1\d{7}$/.test(bare) && /^1[5-9]/.test(bare)) {
    return `${bare.slice(0, 4)}-${bare.slice(4)}`;
  }
  if (bare[0] !== "0") {
    return null;
  }
  const head = bare.startsWith("02") ? 2 : bare.startsWith("050") ? 4 : 3;
  const rest = bare.length - head;
  if (rest !== 7 && rest !== 8) {
    return null;
  }
  return `${bare.slice(0, head)}-${bare.slice(head, -4)}-${bare.slice(-4)}`;
}

function custom(value: string, pattern: string): string | null {
  const slots = pattern.split("#").length - 1;
  const chars = Array.from(value.replace(/[\s\-.]/g, ""));
  if (slots === 0 || chars.length !== slots) {
    return null;
  }
  let next = 0;
  return pattern.replace(/#/g, () => chars[next++]);
}

function date(value: string): string | null {
  const match =
    /^(\d{4})(\d{2})(\d{2})$/.exec(value) ?? /^(\d{4})\s*[-./]\s*(\d{1,2})\s*[-./]\s*(\d{1,2})\.?$/.exec(value);
  if (!match) {
    return null;
  }
  const [year, month, day] = [Number(match[1]), Number(match[2]), Number(match[3])];
  const real = new Date(Date.UTC(year, month - 1, day));
  if (real.getUTCFullYear() !== year || real.getUTCMonth() !== month - 1 || real.getUTCDate() !== day) {
    return null;
  }
  return `${year}. ${month}. ${day}.`;
}

function group(digits: string): string {
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
}

function comma(value: string): string | null {
  const match = /^([+-]?)(\d{1,3}(?:,\d{3})+|\d+)(\.\d+)?$/.exec(value);
  if (!match) {
    return null;
  }
  const whole = match[2].replace(/,/g, "");
  // 007 같은 번호는 금액이 아니므로 손대지 않는다.
  if (whole.length > 1 && whole[0] === "0") {
    return null;
  }
  return `${match[1]}${group(whole)}${match[3] ?? ""}`;
}

const NUMBER_NAMES = ["", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"];
const SMALL_UNITS = ["", "십", "백", "천"];
const BIG_UNITS = ["", "만", "억", "조"];

/** 금액을 고치지 못하게 십·백·천·만·억 앞의 '일'을 빼지 않고 적는다. */
function koreanAmount(digits: string): string {
  if (digits === "0") {
    return "영";
  }
  let out = "";
  for (let big = BIG_UNITS.length - 1; big >= 0; big -= 1) {
    const end = digits.length - big * 4;
    if (end <= 0) {
      continue;
    }
    const part = digits.slice(Math.max(0, end - 4), end);
    let words = "";
    for (let i = 0; i < part.length; i += 1) {
      const n = Number(part[i]);
      if (n !== 0) {
        words += NUMBER_NAMES[n] + SMALL_UNITS[part.length - 1 - i];
      }
    }
    if (!words) {
      continue;
    }
    out += words + BIG_UNITS[big];
  }
  return out;
}

function money(value: string): string | null {
  const match = /^(?:금|￦|₩)?\s*(\d{1,3}(?:,\d{3})+|\d+)\s*원?$/.exec(value);
  if (!match) {
    return null;
  }
  const digits = match[1].replace(/,/g, "").replace(/^0+(?=\d)/, "");
  if (digits.length > 16) {
    return null;
  }
  return `금${group(digits)}원(금${koreanAmount(digits)}원)`;
}

/** 일부를 가린다. 모양을 알 수 없으면 null. */
function mask(value: string): string | null {
  const name = /^[가-힣]{2,5}$/.exec(value);
  if (name) {
    return value.length === 2 ? `${value[0]}○` : `${value[0]}${"○".repeat(value.length - 2)}${value.slice(-1)}`;
  }
  const resident = /^(\d{6})\s*-?\s*([1-8])\d{6}$/.exec(value);
  if (resident) {
    return `${resident[1]}-${resident[2]}******`;
  }
  if (date(value)) {
    return null;
  }
  const dialed = phone(value);
  if (dialed) {
    const parts = dialed.split("-");
    return parts.length === 3 ? `${parts[0]}-${"*".repeat(parts[1].length)}-${parts[2]}` : null;
  }
  // 계좌번호처럼 이미 나뉜 번호는 처음과 끝 덩어리만 남긴다.
  if (/^\d+(-\d+){2,}$/.test(value)) {
    const parts = value.split("-");
    return parts.map((part, i) => (i === 0 || i === parts.length - 1 ? part : "*".repeat(part.length))).join("-");
  }
  return /^\d{8,}$/.test(value) ? `${value.slice(0, 3)}${"*".repeat(value.length - 6)}${value.slice(-3)}` : null;
}

function fixOne(value: string, options: FixOptions): string | null {
  switch (options.mode) {
    case "phone":
      return phone(value);
    case "biz": {
      const bare = bareDigits(value);
      return bare?.length === 10 ? `${bare.slice(0, 3)}-${bare.slice(3, 5)}-${bare.slice(5)}` : null;
    }
    case "custom":
      return custom(value, options.pattern ?? "");
    case "date":
      return date(value);
    case "comma":
      return comma(value);
    case "pad":
      return /^\d+$/.test(value) ? value.padStart(Math.min(options.width ?? 0, 30), "0") : null;
    case "strip":
      return value.replace(/[^\p{L}\p{N}]/gu, "") || null;
    case "money":
      return money(value);
    case "mask":
      return mask(value);
  }
}

export function fixLines(input: string, options: FixOptions): FixResult {
  const lines = input.replace(/\r\n?/g, "\n").split("\n").slice(0, MAX_FIX_LINES);
  // 엑셀에서 복사하면 끝에 빈 줄이 붙는다. 중간의 빈 줄은 줄 위치를 맞추려고 남긴다.
  while (lines.length > 0 && !lines[lines.length - 1].trim()) {
    lines.pop();
  }
  let done = 0;
  const failed: number[] = [];
  const out = lines.map((line, index) => {
    const value = line.trim();
    if (!value) {
      return "";
    }
    // 탭이 있으면 엑셀의 여러 열이므로 바꾸지 않는다.
    const fixed = value.length > MAX_LINE || value.includes("\t") ? null : fixOne(value, options);
    if (fixed === null) {
      failed.push(index + 1);
      return line;
    }
    done += 1;
    return fixed;
  });
  return { text: out.join("\n"), done, failed };
}
