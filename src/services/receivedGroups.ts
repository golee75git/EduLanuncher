export type DayGroup = "오늘" | "어제" | "이번 주" | "이전";

const DAY = 24 * 60 * 60 * 1000;

function startOfDay(ms: number): number {
  const date = new Date(ms);
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/** 주는 월요일에 시작한다. 시계보다 앞선 시각은 오늘로 본다. */
export function dayGroup(arrivedMs: number, nowMs: number): DayGroup {
  const today = startOfDay(nowMs);
  if (arrivedMs >= today) {
    return "오늘";
  }
  if (arrivedMs >= startOfDay(today - 1)) {
    return "어제";
  }
  const sinceMonday = (new Date(today).getDay() + 6) % 7;
  return arrivedMs >= startOfDay(today - sinceMonday * DAY) ? "이번 주" : "이전";
}

export function timeLabel(arrivedMs: number, nowMs: number): string {
  if (nowMs - arrivedMs < 60_000 && nowMs >= arrivedMs) {
    return "방금";
  }
  const date = new Date(arrivedMs);
  const group = dayGroup(arrivedMs, nowMs);
  if (group === "오늘" || group === "어제") {
    const two = (value: number) => String(value).padStart(2, "0");
    return `${two(date.getHours())}:${two(date.getMinutes())}`;
  }
  return `${date.getMonth() + 1}.${date.getDate()}`;
}

/** 검색어가 받은 파일을 찾는 말인지. 띄어쓰기는 무시한다. */
export function wantsReceived(query: string): boolean {
  const text = query.replace(/\s+/g, "");
  return text.startsWith("받은") || text.startsWith("다운");
}
