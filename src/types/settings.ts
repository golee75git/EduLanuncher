import type { ReferenceSite } from "./referenceSite";
export type LauncherPosition = "bottom-right" | "center";
export type ScanAlertPlace = "near" | "corner";
export type PanelSkin = "paper" | "bright" | "dusk" | "prior" | "teal" | "teal-dark" | "folder-tab" | "grid-note" | "timetable" | "window" | "chalk";
export type ListColumns = 1 | 2;
export type GridColumns = 1 | 2 | 3;

export const PANEL_SIZE = {
  defaultWidth: 520,
  defaultHeight: 720,
  minWidth: 400,
  minHeight: 550,
  maxWidth: 720,
  maxHeight: 900,
} as const;

/** 이 너비 이상이면 홈·모두(2열 설정) 목록을 3열로 둔다. */
export const LIST_THREE_COL_MIN_WIDTH = 560;

export const MEMO_SIZE = {
  defaultWidth: 440,
  defaultHeight: 650,
  minWidth: 280,
  minHeight: 400,
  maxWidth: 720,
  maxHeight: 900,
} as const;

export interface AppSettings {
  /** 홈 검색에서 먼저 찾는 참고 사이트 */
  referenceSites: ReferenceSite[];
  autoStart: boolean;
  showWindowOnLaunch: boolean;
  checkUpdatesOnLaunch: boolean;
  fetchKnowledgeOnLaunch: boolean;
  launcherPosition: LauncherPosition;
  globalShortcut: string;
  favoriteCount: number;
  recentCount: number;
  showCompletedTodos: boolean;
  /** 홈 메모 아래에 K-에듀파인·나이스 결재 건수를 둔다. 기본은 꺼짐. */
  showDeskCounts: boolean;
  /** 런처에서 파일을 열면 개인정보 의심 내용을 점검해 알린다. 기본은 꺼짐. */
  scanOnOpen: boolean;
  /** 개인정보 확인 알림창 위치. near는 파일 창 가까이, corner는 화면 오른쪽 아래. 기본은 near. */
  scanAlertPlace: ScanAlertPlace;
  /** 결재 건수가 늘면 작업표시줄 단추를 깜빡인다. 기본은 켜짐. */
  deskCountFlash: boolean;
  /** 나이스 건수 칸을 누르면 미결/협조함 메뉴까지 연다. 업무 화면을 대신 누르는 기능이라 기본은 꺼짐. */
  deskMenuGo: boolean;
  hideEmptySearchGroups: boolean;
  /** 10분 동안 런처를 쓰지 않으면 AI콩이 자동 안내를 한다. 기본은 켜짐. */
  idleGuide: boolean;
  /** 쉬는 AI콩을 끌어다 둔 자리. 옮긴 적이 없으면 null. */
  kongSpot: KongSpot | null;
  onboarded: boolean;
  panelSkin: PanelSkin;
  listColumns: ListColumns;
  panelWidth: number;
  panelHeight: number;
  memoWidth: number;
  memoHeight: number;
  /** 홈 메모 칸을 감춘다. 글은 남고, 기본은 보임. */
  memoHomeHidden: boolean;
  /** 탐색기 왼쪽에 런처 폴더를 둔다. 기본은 사용. */
  explorerTree: boolean;
  shortcutOrder: string[];
  computerToolOrder: string[];
  /** 검색 아래 바로가기. 비어 있으면 기본 다섯 칸. */
  homeJumps: HomeJumpId[];
  /** 검색 아래 바로가기를 접어 가로 점만 남긴다. */
  homeJumpsHidden: boolean;
  /** 홈의 공지·사이트·프로그램·파일·폴더 순서. */
  homeBands: HomeBandId[];
  /** 홈에서 감춘 영역. 순서는 homeBands에 남긴다. */
  homeBandsHidden: HomeBandId[];
  /** 바탕화면에 쪽지로 띄운 영역과 그 자리(화면 픽셀). */
  homeFloats: HomeFloat[];
  /** 홈에서 감춘 바로가기 아이콘·일정·결재. */
  homeBlocksHidden: HomeExtraId[];
  /** 화면 글꼴. 비어 있으면 이 PC의 Windows 기본 글꼴. */
  uiFont: string;
}

export type HomeJumpId = "url" | "app" | "folder" | "shortcuts" | "computer" | "work";

export const HOME_JUMPS: HomeJumpId[] = ["url", "app", "folder", "shortcuts", "computer", "work"];

export const DEFAULT_HOME_JUMPS: HomeJumpId[] = ["url", "app", "folder", "shortcuts", "computer"];

export function asHomeJumps(value: unknown): HomeJumpId[] {
  if (!Array.isArray(value)) {
    return [...DEFAULT_HOME_JUMPS];
  }
  const out: HomeJumpId[] = [];
  for (const item of value) {
    if (typeof item !== "string" || !HOME_JUMPS.includes(item as HomeJumpId) || out.includes(item as HomeJumpId)) {
      continue;
    }
    out.push(item as HomeJumpId);
  }
  return out.length > 0 ? out : [...DEFAULT_HOME_JUMPS];
}

export function asHomeJumpsHidden(value: unknown): boolean {
  return value === true;
}

export function asMemoHomeHidden(value: unknown): boolean {
  return value === true;
}

export function asExplorerTree(value: unknown): boolean {
  return value !== false;
}

export type HomeBandId = "notice" | "url" | "app" | "file" | "folder";

export const HOME_BANDS: HomeBandId[] = ["notice", "url", "app", "file", "folder"];

export const HOME_BAND_LABEL: Record<HomeBandId, string> = {
  notice: "공지",
  url: "사이트",
  app: "프로그램",
  file: "파일",
  folder: "폴더",
};

export function asHomeBands(value: unknown): HomeBandId[] {
  const seen = new Set<HomeBandId>();
  const out: HomeBandId[] = [];
  if (Array.isArray(value)) {
    for (const item of value) {
      if (typeof item !== "string" || !HOME_BANDS.includes(item as HomeBandId) || seen.has(item as HomeBandId)) {
        continue;
      }
      const id = item as HomeBandId;
      seen.add(id);
      out.push(id);
    }
  }
  for (const id of HOME_BANDS) {
    if (!seen.has(id)) {
      out.push(id);
    }
  }
  return out;
}

export function asHomeBandsHidden(value: unknown): HomeBandId[] {
  if (!Array.isArray(value)) {
    return [];
  }
  const out: HomeBandId[] = [];
  for (const item of value) {
    if (typeof item !== "string" || !HOME_BANDS.includes(item as HomeBandId) || out.includes(item as HomeBandId)) {
      continue;
    }
    out.push(item as HomeBandId);
    if (out.length >= HOME_BANDS.length) {
      break;
    }
  }
  return out;
}

export function moveVisibleBand(order: HomeBandId[], hidden: HomeBandId[], id: HomeBandId, delta: -1 | 1): HomeBandId[] {
  const hiddenSet = new Set(hidden);
  const visible = order.filter((item) => !hiddenSet.has(item));
  const from = visible.indexOf(id);
  const to = from + delta;
  if (from < 0 || to < 0 || to >= visible.length) {
    return order;
  }
  const other = visible[to];
  const next = [...order];
  const left = next.indexOf(id);
  const right = next.indexOf(other);
  if (left < 0 || right < 0) {
    return order;
  }
  next[left] = other;
  next[right] = id;
  return next;
}

/** 감추고 바탕화면에 띄울 수 있는 홈의 모든 칸. 순서 바꾸기는 HomeBandId만 한다. */
export type HomeBlockId = HomeBandId | "icons" | "todo" | "sign" | "memo";

export const HOME_BLOCK_LABEL: Record<HomeBlockId, string> = {
  notice: "공지",
  url: "사이트",
  app: "프로그램",
  file: "파일",
  folder: "폴더",
  icons: "바로가기 아이콘",
  todo: "일정",
  sign: "결재",
  memo: "메모",
};

/** 메모 감추기는 memoHomeHidden이 맡으므로 여기에는 담지 않는다. */
export type HomeExtraId = "icons" | "todo" | "sign";

export function asHomeBlocksHidden(value: unknown): HomeExtraId[] {
  if (!Array.isArray(value)) {
    return [];
  }
  return (["icons", "todo", "sign"] as const).filter((id) => value.includes(id));
}

export interface HomeFloat {
  id: HomeBlockId;
  x: number;
  y: number;
}

export function asHomeFloats(value: unknown): HomeFloat[] {
  if (!Array.isArray(value)) {
    return [];
  }
  const out: HomeFloat[] = [];
  for (const item of value) {
    const row = (item ?? {}) as Partial<HomeFloat>;
    const id = row.id as HomeBlockId;
    if (!Object.prototype.hasOwnProperty.call(HOME_BLOCK_LABEL, id) || out.some((saved) => saved.id === id)) {
      continue;
    }
    if (!Number.isFinite(row.x) || !Number.isFinite(row.y)) {
      continue;
    }
    out.push({ id, x: Math.round(row.x as number), y: Math.round(row.y as number) });
  }
  return out;
}

/** 끌어 옮긴 영역을 대상 영역의 자리에 넣는다. */
export function placeHomeBand(order: HomeBandId[], id: HomeBandId, targetId: HomeBandId): HomeBandId[] {
  const from = order.indexOf(id);
  const to = order.indexOf(targetId);
  if (from < 0 || to < 0 || from === to) {
    return order;
  }
  const next = [...order];
  next.splice(from, 1);
  next.splice(to, 0, id);
  return next;
}

export function asUiFont(value: unknown): string {
  if (typeof value !== "string") {
    return "";
  }
  const name = value.trim();
  if (!name || [...name].length > 31) {
    return "";
  }
  if ([...name].some((ch) => ch.charCodeAt(0) < 32 || "\\\"/:*?<>|;{}".includes(ch))) {
    return "";
  }
  return name;
}

export const PANEL_SKIN_OPTIONS: Array<{ id: PanelSkin; label: string; hint: string }> = [
  { id: "paper", label: "서류", hint: "차가운 회색 바탕" },
  { id: "bright", label: "밝은 화면", hint: "따뜻한 서류색 바탕" },
  { id: "dusk", label: "어두운 화면", hint: "낮은 조명 바탕" },
  { id: "prior", label: "카드형 홈 배치", hint: "" },
  { id: "teal", label: "청록 모던", hint: "밝은 회색 바탕과 청록" },
  { id: "teal-dark", label: "청록 모던 (어둡게)", hint: "" },
  { id: "folder-tab", label: "서류철", hint: "묶음마다 색 인덱스 탭" },
  { id: "grid-note", label: "모눈종이", hint: "모눈 바탕과 형광펜 제목" },
  { id: "timetable", label: "시간표", hint: "왼쪽 색 칸에 묶음 이름" },
  { id: "window", label: "창가", hint: "빛이 드는 바탕과 둥근 칸" },
  { id: "chalk", label: "칠판", hint: "짙은 청록의 어두운 화면" },
];

export function asPanelSkin(value: unknown): PanelSkin {
  const known = PANEL_SKIN_OPTIONS.find((item) => item.id === value);
  return known ? known.id : "paper";
}

/** 영역 구분을 새로 그린 스킨 5종. 이 스킨에서만 영역 제목 줄의 단추 자리가 바뀐다. */
export function isZoneSkin(value: unknown): boolean {
  const skin = asPanelSkin(value);
  return skin === "folder-tab" || skin === "grid-note" || skin === "timetable" || skin === "window" || skin === "chalk";
}

/** 이전 홈 배치. 색은 서류 기본값이다. */
export function isPriorSkin(value: unknown): boolean {
  return asPanelSkin(value) === "prior";
}

export function asListColumns(value: unknown): ListColumns {
  return value === 2 || value === "2" ? 2 : 1;
}

export function asPanelWidth(value: unknown): number {
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(parsed)) {
    return PANEL_SIZE.defaultWidth;
  }
  return Math.min(PANEL_SIZE.maxWidth, Math.max(PANEL_SIZE.minWidth, Math.round(parsed)));
}

/** 홈 자주 사용: 좁으면 2열, 넓으면 3열. */
export function homeListColumns(panelWidth: unknown): 2 | 3 {
  return asPanelWidth(panelWidth) >= LIST_THREE_COL_MIN_WIDTH ? 3 : 2;
}

/** 모두 목록: 1열 설정은 유지, 2열 설정은 너비에 따라 2·3열. */
export function allListColumns(panelWidth: unknown, preferred: ListColumns): GridColumns {
  if (preferred === 1) {
    return 1;
  }
  return homeListColumns(panelWidth);
}

export function asPanelHeight(value: unknown): number {
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(parsed)) {
    return PANEL_SIZE.defaultHeight;
  }
  return Math.min(PANEL_SIZE.maxHeight, Math.max(PANEL_SIZE.minHeight, Math.round(parsed)));
}

export function asMemoWidth(value: unknown): number {
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(parsed)) {
    return MEMO_SIZE.defaultWidth;
  }
  return Math.min(MEMO_SIZE.maxWidth, Math.max(MEMO_SIZE.minWidth, Math.round(parsed)));
}

export function asMemoHeight(value: unknown): number {
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(parsed)) {
    return MEMO_SIZE.defaultHeight;
  }
  return Math.min(MEMO_SIZE.maxHeight, Math.max(MEMO_SIZE.minHeight, Math.round(parsed)));
}

export function asIdList(value: unknown): string[] {
  if (!Array.isArray(value)) {
    return [];
  }
  const out: string[] = [];
  for (const item of value) {
    if (typeof item !== "string") {
      continue;
    }
    const id = item.trim().slice(0, 64);
    if (!id || out.includes(id) || out.length >= 40) {
      continue;
    }
    out.push(id);
  }
  return out;
}

export const DEFAULT_SETTINGS: AppSettings = {
  autoStart: true,
  showWindowOnLaunch: true,
  checkUpdatesOnLaunch: true,
  fetchKnowledgeOnLaunch: true,
  launcherPosition: "bottom-right",
  globalShortcut: "Ctrl+Alt+E",
  favoriteCount: 9,
  recentCount: 5,
  showCompletedTodos: false,
  showDeskCounts: false,
  scanOnOpen: false,
  scanAlertPlace: "near",
  deskCountFlash: true,
  deskMenuGo: false,
  hideEmptySearchGroups: false,
  idleGuide: true,
  kongSpot: null,
  onboarded: false,
  panelSkin: "teal",
  listColumns: 1,
  panelWidth: PANEL_SIZE.defaultWidth,
  panelHeight: PANEL_SIZE.defaultHeight,
  memoWidth: MEMO_SIZE.defaultWidth,
  memoHeight: MEMO_SIZE.defaultHeight,
  memoHomeHidden: false,
  explorerTree: true,
  shortcutOrder: [],
  computerToolOrder: [],
  homeJumps: [...DEFAULT_HOME_JUMPS],
  homeJumpsHidden: false,
  homeBands: [...HOME_BANDS],
  homeBandsHidden: [],
  homeFloats: [],
  homeBlocksHidden: [],
  uiFont: "",
  referenceSites: [],
};

/** 화면 오른쪽·아래에서 떨어진 거리(px). */
export interface KongSpot {
  right: number;
  bottom: number;
}

export function asKongSpot(value: unknown): KongSpot | null {
  const spot = value as Partial<KongSpot> | null | undefined;
  const ok = (n: unknown): n is number => typeof n === "number" && Number.isFinite(n) && n >= 0 && n <= 10000;
  return spot && ok(spot.right) && ok(spot.bottom) ? { right: spot.right, bottom: spot.bottom } : null;
}
