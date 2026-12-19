import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { DeskCountBar } from "../components/home/DeskCountBar";
import { HomeJumpRow } from "../components/home/HomeJumpRow";
import { ToolGroupBlock } from "../components/home/ToolGroupBlock";
import { memoActs, MemoPad } from "../components/MemoPad";
import { NoticeList } from "../components/NoticeList";
import { TodoList } from "../components/TodoList";
import { toolGroupLabel } from "../data/toolGroups";
import type { BandActKind, BandBoard, BandData } from "../services/bandNoteService";
import { useDeskStore } from "../stores/deskStore";
import { useMemoStore } from "../stores/memoStore";
import { useNoticeStore } from "../stores/noticeStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useTodoStore } from "../stores/todoStore";
import { useToolStore } from "../stores/toolStore";
import { isPriorSkin, type AppSettings } from "../types/settings";
import type { HomeAction } from "./HomePage";

function send(act: BandActKind): void {
  void invoke("band_act", { act }).catch(() => undefined);
}

async function sendLater(act: BandActKind): Promise<void> {
  send(act);
}

/** 쪽지는 저장하지 않는다. 화면 부품이 부르는 저장 동작을 패널에 맡기도록 바꿔 끼운다. */
function delegateToPanel(): void {
  useSettingsStore.setState({ update: (patch: Partial<AppSettings>) => sendLater({ kind: "settings", patch }) });
  useTodoStore.setState({
    addTodo: (title: string, due: string) => sendLater({ kind: "todo-add", title, due }),
    toggleTodo: (id: string) => sendLater({ kind: "todo-toggle", id }),
  });
  memoActs.commit = (text) => {
    useMemoStore.getState().setText(text);
    send({ kind: "memo", act: "commit", text });
  };
  memoActs.add = () => send({ kind: "memo", act: "add" });
  memoActs.expand = () => send({ kind: "memo", act: "expand" });
  memoActs.hide = () => send({ kind: "memo", act: "hide" });
  memoActs.open = (id) => send({ kind: "memo", act: "open", id });
  memoActs.remove = (id) => send({ kind: "memo", act: "remove", id });
}

function fill(data: BandData): void {
  useSettingsStore.setState({ settings: data.settings, loaded: true });
  useToolStore.setState({ tools: data.tools });
  useNoticeStore.setState({ notices: data.notices });
  useTodoStore.setState({ todos: data.todos, loaded: true });
  useMemoStore.setState({ text: data.memo.text, notes: data.memo.notes });
  if (data.desk) {
    useDeskStore.setState({ rows: data.desk.rows, reloadNote: data.desk.reloadNote });
  }
  const root = document.documentElement;
  const skin = data.settings.panelSkin;
  root.dataset.skin = skin === "prior" ? "paper" : skin;
  if (data.settings.uiFont) {
    root.style.setProperty("--font-sans", `"${data.settings.uiFont}", system-ui, sans-serif`);
  } else {
    root.style.removeProperty("--font-sans");
  }
}

function toAct(action: HomeAction): BandActKind | null {
  if (action.type === "launch") return { kind: "launch", id: action.tool.id };
  if (action.type === "edit") return { kind: "edit", id: action.tool?.id, createType: action.createType };
  if (action.type === "remove") return { kind: "remove", id: action.tool.id };
  if (action.type === "group") return { kind: "group", groupType: action.groupType };
  if (
    action.type === "pc-urls" ||
    action.type === "shortcuts" ||
    action.type === "computer-tools" ||
    action.type === "topics" ||
    action.type === "work-handover"
  ) {
    return { kind: "page", page: action.type };
  }
  return null;
}

function Block({ id }: { id: string }) {
  const tools = useToolStore((state) => state.tools);
  const settings = useSettingsStore((state) => state.settings);
  const update = useSettingsStore((state) => state.update);
  if (id === "notice") {
    return (
      <NoticeList
        variant={isPriorSkin(settings.panelSkin) ? "rows" : "card"}
        onAll={() => send({ kind: "page", page: "notices" })}
        onAdd={() => send({ kind: "page", page: "notice-add" })}
        onOpen={(item) => send({ kind: "notice", id: item.id })}
      />
    );
  }
  if (id === "url" || id === "app" || id === "file" || id === "folder") {
    return (
      <section className="skin-zone" data-zone="tools">
        <ToolGroupBlock
          group={{ type: id, label: toolGroupLabel(id), shown: tools }}
          onAction={(action) => {
            const act = toAct(action);
            if (act) send(act);
          }}
          onFavorite={(tool) => send({ kind: "favorite", id: tool.id })}
        />
      </section>
    );
  }
  if (id === "icons") {
    return (
      <HomeJumpRow
        ids={settings.homeJumps}
        hidden={settings.homeJumpsHidden}
        onChange={(homeJumps) => void update({ homeJumps })}
        onHidden={(homeJumpsHidden) => void update({ homeJumpsHidden })}
        onShortcuts={() => send({ kind: "page", page: "shortcuts" })}
        onComputerTools={() => send({ kind: "page", page: "computer-tools" })}
        onGroup={(groupType) => send({ kind: "group", groupType })}
      />
    );
  }
  if (id === "todo") return <TodoList />;
  if (id === "sign") return <DeskCountBar />;
  return <MemoPad />;
}

/** 바탕화면에 띄운 홈의 한 칸. 홈에 보이는 부품을 그대로 그린다. */
export function BandNotePage() {
  const id = getCurrentWindow().label.slice("band-".length);
  const [width, setWidth] = useState(0);
  const scroller = useRef<HTMLDivElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const grab = useRef<{ x: number; y: number; sx: number; sy: number; moved: boolean } | null>(null);
  const busy = useRef(false);

  useEffect(() => {
    delegateToPanel();
    let cancelled = false;
    let stop: (() => void) | undefined;
    const take = (board: BandBoard) => {
      if (!board.data) return;
      fill(board.data);
      setWidth(board.width);
    };
    const wire = async () => {
      const unlisten = await getCurrentWindow().listen<BandBoard>("band-board", (event) => take(event.payload));
      if (cancelled) {
        unlisten();
        return;
      }
      stop = unlisten;
      const first = await invoke<BandBoard>("band_board");
      if (!cancelled) take(first);
    };
    void wire().catch(() => undefined);
    return () => {
      cancelled = true;
      stop?.();
    };
  }, []);

  // 그려진 내용의 높이에 창을 맞춘다. 펼친 메뉴가 넘치면 그만큼 늘인다.
  useEffect(() => {
    const box = scroller.current;
    const inner = content.current;
    if (!box || !inner || !width) return;
    let last = 0;
    const measure = () => {
      const over = box.scrollHeight > box.clientHeight + 1;
      const height = Math.ceil(over ? box.scrollHeight : inner.offsetHeight) + box.offsetTop;
      if (Math.abs(height - last) < 2) return;
      last = height;
      void invoke("band_fit", { width, height }).catch(() => undefined);
    };
    const sized = new ResizeObserver(measure);
    sized.observe(inner);
    const changed = new MutationObserver(measure);
    changed.observe(inner, { childList: true, subtree: true });
    measure();
    return () => {
      sized.disconnect();
      changed.disconnect();
    };
  }, [width]);

  const onPointerDown = (event: ReactPointerEvent<HTMLElement>) => {
    const target = event.target as HTMLElement;
    // 위 띠나 칸의 제목 줄을 잡으면 창이 움직인다.
    if (event.button !== 0 || target.closest("button, a, input, textarea, select, label")) return;
    if (!target.closest(".band-bar, .sz-head, .skin-ghead")) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    const scale = window.devicePixelRatio || 1;
    grab.current = {
      x: event.clientX * scale,
      y: event.clientY * scale,
      sx: event.screenX,
      sy: event.screenY,
      moved: false,
    };
  };
  const onPointerMove = (event: ReactPointerEvent<HTMLElement>) => {
    const held = grab.current;
    if (!held) return;
    if (!held.moved && Math.hypot(event.screenX - held.sx, event.screenY - held.sy) < 5) return;
    held.moved = true;
    if (busy.current) return;
    busy.current = true;
    void invoke("band_drag", { dx: held.x, dy: held.y }).finally(() => {
      busy.current = false;
    });
  };
  const onPointerUp = () => {
    const held = grab.current;
    grab.current = null;
    if (held?.moved) {
      void invoke("band_drag", { dx: held.x, dy: held.y }).then(() => invoke("band_release"));
    }
  };

  return (
    <div
      className="band-note"
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
    >
      <div className="band-bar">
        <button type="button" onClick={() => void invoke("band_return")}>
          집에가기
        </button>
      </div>
      <div className="band-body" ref={scroller}>
        <div className="band-content" ref={content}>
          {width ? <Block id={id} /> : null}
        </div>
      </div>
    </div>
  );
}
