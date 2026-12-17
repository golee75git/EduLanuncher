/** 공식 누리집만. 일정 읽기·쓰기·로그인 연동 없음. */

export const NAVER_CALENDAR_HOME = "https://calendar.naver.com/";

const YMD = /^(\d{4})-(\d{2})-(\d{2})$/;

/** 이 PC에서 고른 날의 구글 하루 화면. 일정 글은 읽지 않는다. */
export function googleCalendarDayUrl(ymd: string): string | null {
  const match = YMD.exec(ymd);
  if (!match) {
    return null;
  }
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (month < 1 || month > 12 || day < 1 || day > 31) {
    return null;
  }
  return `https://calendar.google.com/calendar/r/day/${year}/${month}/${day}`;
}
