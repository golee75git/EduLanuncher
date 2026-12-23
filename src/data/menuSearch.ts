/** 홈 검색에서 메뉴 이름으로 찾는 목록. 이름과 별칭만 견준다. */
import type { HomeAction } from "../pages/HomePage";
import { scoreText } from "../services/searchService";

export interface MenuEntry {
  id: string;
  name: string;
  also?: string[];
  /** 없으면 텍스트도구 창을 연다. 길잡이(id "guide")는 홈에서 따로 처리한다. */
  action?: HomeAction;
}

const MENUS: MenuEntry[] = [
  { id: "guide", name: "길잡이", also: ["AI콩", "사용법"] },
  { id: "text-tool", name: "텍스트도구", also: ["텍스트 도구"] },
  { id: "url", name: "사이트", action: { type: "group", groupType: "url" } },
  { id: "app", name: "프로그램", action: { type: "group", groupType: "app" } },
  { id: "folder", name: "폴더", action: { type: "group", groupType: "folder" } },
  { id: "work", name: "업무도구", also: ["업무 도구"], action: { type: "group", groupType: "internal" } },
  { id: "shortcuts", name: "단축키", action: { type: "shortcuts" } },
  { id: "computer", name: "컴퓨터도구", also: ["컴퓨터 도구"], action: { type: "computer-tools" } },
  { id: "topics", name: "업무자료", also: ["업무 자료"], action: { type: "topics" } },
  { id: "handbook", name: "편람", action: { type: "handbook" } },
  { id: "favorites", name: "인터넷 즐겨찾기", also: ["즐겨찾기"], action: { type: "pc-urls" } },
  { id: "docs", name: "내 문서", action: { type: "docs" } },
  { id: "notices", name: "알림", also: ["공지"], action: { type: "notices" } },
  { id: "settings", name: "설정", also: ["환경설정"], action: { type: "settings" } },
];

export function matchingMenus(query: string): MenuEntry[] {
  if (query.trim().length < 2) {
    return [];
  }
  return MENUS.map((menu) => ({ menu, score: scoreText(query, menu.name, ...(menu.also ?? [])) }))
    .filter((hit) => hit.score > 0)
    .sort((a, b) => b.score - a.score)
    .map((hit) => hit.menu);
}
