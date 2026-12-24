import { Store } from "@tauri-apps/plugin-store";
import { parseMemoNotes, type LocalMemo } from "../types/memo";
import { EMPTY_NOTICES, type StoredNotices } from "../types/notice";
import {
  asKongSpot,
  DEFAULT_SETTINGS,
  asListColumns,
  asMemoHeight,
  asMemoWidth,
  asPanelHeight,
  asPanelSkin,
  asPanelWidth,
  asHomeJumps,
  asHomeJumpsHidden,
  asMemoHomeHidden,
  asExplorerTree,
  asHomeBands,
  asHomeBandsHidden,
  asHomeBlocksHidden,
  asHomeFloats,
  asUiFont,
  asIdList,
  type AppSettings,
} from "../types/settings";
import type { KeptQuery } from "./keptSearch";
import type { RecentTopicItem } from "../types/recentTopic";
import type { TodoItem } from "../types/todo";
import type { ToolItem } from "../types/tool";

interface JsonStore {
  get<T>(key: string): Promise<T | undefined>;
  set(key: string, value: unknown): Promise<void>;
  save(): Promise<void>;
}

let toolsStore: JsonStore | null = null;
let todosStore: JsonStore | null = null;
let settingsStore: JsonStore | null = null;
let memoStore: JsonStore | null = null;
let noticesStore: JsonStore | null = null;
let recentTopicsStore: JsonStore | null = null;
let keptSearchStore: JsonStore | null = null;
let timersStore: JsonStore | null = null;

function runningInTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function browserStore(path: string): JsonStore {
  const storageKey = `edulauncher-preview:${path}`;
  let data: Record<string, unknown> = {};
  try {
    const raw = localStorage.getItem(storageKey);
    if (raw) {
      const parsed: unknown = JSON.parse(raw);
      if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) {
        data = parsed as Record<string, unknown>;
      }
    }
  } catch {
    data = {};
  }
  return {
    async get<T>(key: string) {
      return data[key] as T | undefined;
    },
    async set(key: string, value: unknown) {
      data[key] = value;
    },
    async save() {
      try {
        localStorage.setItem(storageKey, JSON.stringify(data));
      } catch {
        // 저장 공간이 없으면 이번 탭의 메모리만 유지한다.
      }
    },
  };
}

async function getStore(path: string): Promise<JsonStore> {
  if (!runningInTauri()) {
    return browserStore(path);
  }
  return Store.load(path);
}

export async function initStorage(): Promise<void> {
  toolsStore = await getStore("tools.json");
  todosStore = await getStore("todos.json");
  settingsStore = await getStore("settings.json");
  memoStore = await getStore("memo.json");
  noticesStore = await getStore("notices.json");
  recentTopicsStore = await getStore("recent-topics.json");
  keptSearchStore = await getStore("kept-search.json");
  timersStore = await getStore("timers.json");
}

export async function loadTimers(): Promise<unknown> {
  if (!timersStore) {
    await initStorage();
  }
  return timersStore?.get<unknown>("value");
}

export async function saveTimers(value: unknown): Promise<void> {
  if (!timersStore) {
    await initStorage();
  }
  await timersStore?.set("value", value);
  await timersStore?.save();
}

export async function loadTools(): Promise<ToolItem[]> {
  if (!toolsStore) {
    await initStorage();
  }
  const items = await toolsStore?.get<ToolItem[]>("items");
  return items ?? [];
}

export async function saveTools(tools: ToolItem[]): Promise<void> {
  if (!toolsStore) {
    await initStorage();
  }
  await toolsStore?.set("items", tools);
  await toolsStore?.save();
}

export async function loadTodos(): Promise<TodoItem[]> {
  if (!todosStore) {
    await initStorage();
  }
  const items = await todosStore?.get<TodoItem[]>("items");
  return items ?? [];
}

export async function saveTodos(todos: TodoItem[]): Promise<void> {
  if (!todosStore) {
    await initStorage();
  }
  await todosStore?.set("items", todos);
  await todosStore?.save();
}

export async function loadSettings(): Promise<AppSettings> {
  if (!settingsStore) {
    await initStorage();
  }
  const stored = await settingsStore?.get<Partial<AppSettings>>("value");
  const merged = { ...DEFAULT_SETTINGS, ...stored };
  return {
    ...merged,
    panelSkin: asPanelSkin(merged.panelSkin),
    listColumns: asListColumns(merged.listColumns),
    panelWidth: asPanelWidth(merged.panelWidth),
    panelHeight: asPanelHeight(merged.panelHeight),
    memoWidth: asMemoWidth(merged.memoWidth),
    memoHeight: asMemoHeight(merged.memoHeight),
    shortcutOrder: asIdList(merged.shortcutOrder),
    computerToolOrder: asIdList(merged.computerToolOrder),
    homeJumps: asHomeJumps(merged.homeJumps),
    homeJumpsHidden: asHomeJumpsHidden(merged.homeJumpsHidden),
    memoHomeHidden: asMemoHomeHidden(merged.memoHomeHidden),
    explorerTree: asExplorerTree(merged.explorerTree),
    homeBands: asHomeBands(merged.homeBands),
    homeBandsHidden: asHomeBandsHidden(merged.homeBandsHidden),
    homeFloats: asHomeFloats(merged.homeFloats),
    homeBlocksHidden: asHomeBlocksHidden(merged.homeBlocksHidden),
    uiFont: asUiFont(merged.uiFont),
    showDeskCounts: merged.showDeskCounts === true,
    scanOnOpen: merged.scanOnOpen === true,
    scanAlertPlace: merged.scanAlertPlace === "corner" ? "corner" : "near",
    deskCountFlash: merged.deskCountFlash !== false,
    idleGuide: merged.idleGuide !== false,
    kongSpot: asKongSpot(merged.kongSpot),
    deskMenuGo: merged.deskMenuGo === true,
    checkUpdatesOnLaunch: merged.checkUpdatesOnLaunch !== false,
    fetchKnowledgeOnLaunch: merged.fetchKnowledgeOnLaunch !== false,
  };
}

export async function saveSettings(settings: AppSettings): Promise<void> {
  if (!settingsStore) {
    await initStorage();
  }
  await settingsStore?.set("value", settings);
  await settingsStore?.save();
}

export async function loadMemo(): Promise<LocalMemo> {
  if (!memoStore) {
    await initStorage();
  }
  const stored = await memoStore?.get<Record<string, unknown>>("value");
  return {
    text: typeof stored?.text === "string" ? stored.text : "",
    updatedAt: typeof stored?.updatedAt === "string" ? stored.updatedAt : "",
    notes: parseMemoNotes(stored?.notes),
  };
}

export async function saveMemo(memo: LocalMemo): Promise<void> {
  if (!memoStore) {
    await initStorage();
  }
  await memoStore?.set("value", memo);
  await memoStore?.save();
}

export async function loadNotices(): Promise<StoredNotices> {
  if (!noticesStore) {
    await initStorage();
  }
  const stored = await noticesStore?.get<Partial<StoredNotices>>("value");
  return {
    ...EMPTY_NOTICES,
    ...stored,
    notices: stored?.notices ?? [],
  };
}

export async function saveNotices(value: StoredNotices): Promise<void> {
  if (!noticesStore) {
    await initStorage();
  }
  await noticesStore?.set("value", value);
  await noticesStore?.save();
}

export async function loadRecentTopics(): Promise<RecentTopicItem[]> {
  if (!recentTopicsStore) {
    await initStorage();
  }
  const items = await recentTopicsStore?.get<RecentTopicItem[]>("items");
  if (!Array.isArray(items)) {
    return [];
  }
  return items.filter(
    (item) => item && typeof item.id === "string" && typeof item.usedAt === "string" && item.id && item.usedAt,
  );
}

export async function loadKeptSearches(): Promise<KeptQuery[]> {
  if (!keptSearchStore) {
    await initStorage();
  }
  const items = await keptSearchStore?.get<KeptQuery[]>("items");
  if (!Array.isArray(items)) {
    return [];
  }
  return items.filter(
    (item) => item && typeof item.text === "string" && typeof item.at === "number" && item.text && item.at > 0,
  );
}

export async function saveKeptSearches(items: KeptQuery[]): Promise<void> {
  if (!keptSearchStore) {
    await initStorage();
  }
  await keptSearchStore?.set("items", items);
  await keptSearchStore?.save();
}

export async function saveRecentTopics(items: RecentTopicItem[]): Promise<void> {
  if (!recentTopicsStore) {
    await initStorage();
  }
  await recentTopicsStore?.set("items", items);
  await recentTopicsStore?.save();
}
