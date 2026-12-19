import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { commitMemo, memoActs } from "../components/MemoPad";
import { HOME_GROUP_PREVIEW } from "../data/toolGroups";
import type { HomeAction } from "../pages/HomePage";
import { showPanel } from "./windowService";
import { useDeskStore, type DeskLines } from "../stores/deskStore";
import { useMemoStore } from "../stores/memoStore";
import { useNoticeStore } from "../stores/noticeStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useTodoStore } from "../stores/todoStore";
import { useToolStore } from "../stores/toolStore";
import type { MemoNote } from "../types/memo";
import type { NoticeItem } from "../types/notice";
import {
  asHomeFloats,
  asHomeJumps,
  HOME_BLOCK_LABEL,
  type AppSettings,
  type HomeBlockId,
  type HomeFloat,
} from "../types/settings";
import type { TodoItem } from "../types/todo";
import type { ToolItem, ToolType } from "../types/tool";

/** 쪽지 하나가 홈과 똑같이 그리는 데 필요한 자료. */
export interface BandData {
  settings: AppSettings;
  tools: ToolItem[];
  notices: NoticeItem[];
  todos: TodoItem[];
  memo: { text: string; notes: MemoNote[] };
  desk: DeskLines | null;
}

export interface BandBoard {
  title: string;
  width: number;
  data: BandData;
}

/** 쪽지에서 누른 것. 패널은 여기 적힌 것만 한다. */
export type BandActKind =
  | { kind: "launch"; id: string }
  | { kind: "favorite"; id: string }
  | { kind: "edit"; id?: string; createType?: ToolType }
  | { kind: "remove"; id: string }
  | { kind: "group"; groupType: ToolType }
  | { kind: "page"; page: "pc-urls" | "shortcuts" | "computer-tools" | "topics" | "work-handover" | "notices" | "notice-add" }
  | { kind: "notice"; id: string }
  | { kind: "todo-add"; title: string; due: string }
  | { kind: "todo-toggle"; id: string }
  | { kind: "settings"; patch: Partial<AppSettings> }
  | { kind: "memo"; act: "commit"; text: string }
  | { kind: "memo"; act: "add" | "expand" | "hide" }
  | { kind: "memo"; act: "open" | "remove"; id: string };

function floatsNow(): HomeFloat[] {
  return asHomeFloats(useSettingsStore.getState().settings.homeFloats);
}

function saveFloats(homeFloats: HomeFloat[]): void {
  void useSettingsStore.getState().update({ homeFloats });
}

export function returnBlock(id: HomeBlockId): void {
  saveFloats(floatsNow().filter((item) => item.id !== id));
}

/** 끌던 칸을 패널 밖에서 놓았으면 쪽지로 띄우고 true를 돌려준다. */
export async function floatBlockIfOutside(id: HomeBlockId): Promise<boolean> {
  let point: [number, number] | null;
  try {
    point = await invoke<[number, number] | null>("band_drop_point");
  } catch {
    return false;
  }
  if (!point) {
    return false;
  }
  const [x, y] = point;
  saveFloats([...floatsNow().filter((item) => item.id !== id), { id, x, y }]);
  return true;
}

/** 지금 설정에서 쪽지로 보일 수 있는 칸인지 본다. 감춘 칸은 창을 두지 않는다. */
function shownNow(id: HomeBlockId): boolean {
  const { settings } = useSettingsStore.getState();
  if (id === "memo") return !settings.memoHomeHidden;
  if (id === "icons" || id === "todo") return !settings.homeBlocksHidden.includes(id);
  if (id === "sign") return settings.showDeskCounts && !settings.homeBlocksHidden.includes(id);
  return !settings.homeBandsHidden.includes(id);
}

function boardFor(id: HomeBlockId): BandBoard {
  const { settings } = useSettingsStore.getState();
  const tools =
    id === "url" || id === "app" || id === "file" || id === "folder"
      ? useToolStore
          .getState()
          .tools.filter((tool) => tool.type === id && tool.favorite && tool.enabled !== false)
          .slice(0, HOME_GROUP_PREVIEW)
      : [];
  const memo = useMemoStore.getState();
  return {
    title: HOME_BLOCK_LABEL[id],
    width: Math.min(window.innerWidth || settings.panelWidth, 600),
    data: {
      // 창 자리만 바뀐 것은 다시 그릴 까닭이 없어 자리 목록은 담지 않는다.
      settings: { ...settings, homeFloats: [] },
      tools,
      notices: id === "notice" ? useNoticeStore.getState().notices : [],
      todos: id === "todo" ? useTodoStore.getState().todos : [],
      memo: id === "memo" ? { text: memo.text, notes: memo.notes } : { text: "", notes: [] },
      desk: id === "sign" ? useDeskStore.getState() : null,
    },
  };
}

export interface BandHandlers {
  /** 도구 실행. 패널이 숨어 있어도 그대로 한다. */
  launch: (tool: ToolItem) => void;
  /** 패널 화면이 필요한 동작. 패널을 띄운 뒤에 부른다. */
  show: (action: HomeAction) => void;
}

const PAGES = ["pc-urls", "shortcuts", "computer-tools", "topics", "work-handover", "notices"] as const;
const GROUP_TYPES: ToolType[] = ["url", "app", "file", "folder", "internal"];

function runAct(act: BandActKind, handlers: BandHandlers): void {
  const toolOf = (id: unknown) => useToolStore.getState().tools.find((item) => item.id === id);
  const inPanel = (action: HomeAction) => {
    // 패널을 띄우면 홈의 검색칸으로 가는 신호가 함께 온다. 그 뒤에 화면을 연다.
    void showPanel().then(() => {
      window.setTimeout(() => handlers.show(action), 80);
    });
  };
  if (act.kind === "launch") {
    const tool = toolOf(act.id);
    if (tool) handlers.launch(tool);
  } else if (act.kind === "favorite") {
    if (toolOf(act.id)) void useToolStore.getState().toggleFavorite(act.id);
  } else if (act.kind === "edit") {
    const createType = act.createType && GROUP_TYPES.includes(act.createType) ? act.createType : undefined;
    inPanel({ type: "edit", tool: act.id ? toolOf(act.id) : undefined, createType });
  } else if (act.kind === "remove") {
    const tool = toolOf(act.id);
    if (tool) inPanel({ type: "remove", tool });
  } else if (act.kind === "group") {
    if (GROUP_TYPES.includes(act.groupType)) inPanel({ type: "group", groupType: act.groupType });
  } else if (act.kind === "page") {
    if (act.page === "notice-add") {
      inPanel({ type: "notice-item" });
    } else if (PAGES.includes(act.page)) {
      inPanel({ type: act.page } as HomeAction);
    }
  } else if (act.kind === "notice") {
    const item = useNoticeStore.getState().notices.find((row) => row.id === act.id);
    if (item) inPanel({ type: "notice-item", item });
  } else if (act.kind === "todo-add") {
    void useTodoStore.getState().addTodo(String(act.title).slice(0, 200), String(act.due));
  } else if (act.kind === "todo-toggle") {
    void useTodoStore.getState().toggleTodo(act.id);
  } else if (act.kind === "settings") {
    // 쪽지가 바꿀 수 있는 설정만 고른다.
    const patch = act.patch ?? {};
    const keep: Partial<AppSettings> = {};
    if (typeof patch.showCompletedTodos === "boolean") keep.showCompletedTodos = patch.showCompletedTodos;
    if (Array.isArray(patch.homeJumps)) keep.homeJumps = asHomeJumps(patch.homeJumps);
    if (typeof patch.homeJumpsHidden === "boolean") keep.homeJumpsHidden = patch.homeJumpsHidden;
    void useSettingsStore.getState().update(keep);
  } else if (act.kind === "memo") {
    if (act.act === "commit") commitMemo(String(act.text));
    else if (act.act === "add") memoActs.add();
    else if (act.act === "expand") memoActs.expand();
    else if (act.act === "hide") {
      memoActs.hide();
      returnBlock("memo");
    } else if (act.act === "open") memoActs.open(act.id);
    else if (act.act === "remove") memoActs.remove(act.id);
  }
}

/** 패널 창에서 한 번만 쓴다. 저장된 쪽지를 열고 내용을 맞추며, 쪽지에서 누른 것을 처리한다. */
export function useBandNotes(active: boolean, handlers: BandHandlers): void {
  const settings = useSettingsStore((state) => state.settings);
  const tools = useToolStore((state) => state.tools);
  const notices = useNoticeStore((state) => state.notices);
  const todos = useTodoStore((state) => state.todos);
  const memoText = useMemoStore((state) => state.text);
  const memoNotes = useMemoStore((state) => state.notes);
  const desk = useDeskStore();
  const opened = useRef(new Map<HomeBlockId, string>());
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  const handlerRef = useRef(handlers);
  handlerRef.current = handlers;
  const [listening, setListening] = useState(false);

  useEffect(() => {
    if (!active) {
      return;
    }
    let cancelled = false;
    const unlisteners: Array<() => void> = [];
    const wire = async () => {
      try {
        const panel = getCurrentWindow();
        const stops = await Promise.all([
          panel.listen<{ band: HomeBlockId }>("band-return", (event) => returnBlock(event.payload.band)),
          panel.listen<{ band: HomeBlockId; x: number; y: number }>("band-placed", (event) => {
            const { band, x, y } = event.payload;
            saveFloats(floatsNow().map((item) => (item.id === band ? { ...item, x, y } : item)));
          }),
          panel.listen<{ act: BandActKind }>("band-act", (event) => {
            if (event.payload.act) runAct(event.payload.act, handlerRef.current);
          }),
        ]);
        if (cancelled) {
          stops.forEach((stop) => stop());
          return;
        }
        unlisteners.push(...stops);
        setListening(true);
      } catch {
        // 브라우저 미리보기에는 창 이벤트가 없다.
      }
    };
    void wire();
    return () => {
      cancelled = true;
      unlisteners.forEach((stop) => stop());
      setListening(false);
    };
  }, [active]);

  useEffect(() => {
    if (!listening) {
      return;
    }
    // 연달아 바뀌어도 열기와 닫기가 뒤섞이지 않게 차례로 보낸다.
    queue.current = queue.current.then(async () => {
      const floats = floatsNow().filter((item) => shownNow(item.id));
      for (const id of [...opened.current.keys()]) {
        if (!floats.some((item) => item.id === id)) {
          opened.current.delete(id);
          await invoke("band_close", { band: id }).catch(() => undefined);
        }
      }
      for (const float of floats) {
        const board = boardFor(float.id);
        const sent = JSON.stringify(board);
        const before = opened.current.get(float.id);
        if (before === sent) {
          continue;
        }
        try {
          if (before === undefined) {
            await invoke("band_open", { band: float.id, board, x: float.x, y: float.y });
          } else {
            await invoke("band_publish", { band: float.id, board });
          }
          opened.current.set(float.id, sent);
        } catch {
          // 창을 만들지 못하면 패널의 집에가기로 되돌릴 수 있다.
        }
      }
    });
  }, [listening, settings, tools, notices, todos, memoText, memoNotes, desk]);
}
