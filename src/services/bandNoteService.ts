import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { HOME_GROUP_PREVIEW } from "../data/toolGroups";
import { isNoticeActive, sortNotices } from "./noticePackService";
import { launchQuickUrl } from "./launcherService";
import { showPanel } from "./windowService";
import { useNoticeStore } from "../stores/noticeStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useToolStore } from "../stores/toolStore";
import { NOTICE_HOME_LIMIT, type NoticeItem } from "../types/notice";
import { asHomeFloats, HOME_BAND_LABEL, type HomeBandId, type HomeFloat } from "../types/settings";
import type { ToolItem } from "../types/tool";

export interface BandBoard {
  title: string;
  skin: string;
  font: string;
  folded: boolean;
  rows: { id: string; label: string }[];
}

function homeNotices(): NoticeItem[] {
  const all = useNoticeStore.getState().notices.filter((item) => isNoticeActive(item));
  return sortNotices(all).slice(0, NOTICE_HOME_LIMIT);
}

function homeTools(band: HomeBandId): ToolItem[] {
  return useToolStore
    .getState()
    .tools.filter((tool) => tool.type === band && tool.favorite && tool.enabled !== false)
    .slice(0, HOME_GROUP_PREVIEW);
}

function boardFor(float: HomeFloat): BandBoard {
  const { settings } = useSettingsStore.getState();
  const rows =
    float.id === "notice"
      ? homeNotices().map((item) => ({ id: item.id, label: item.title }))
      : homeTools(float.id).map((tool) => ({ id: tool.id, label: tool.name }));
  return {
    title: HOME_BAND_LABEL[float.id],
    skin: settings.panelSkin,
    font: settings.uiFont,
    folded: float.folded,
    rows,
  };
}

function floatsNow(): HomeFloat[] {
  return asHomeFloats(useSettingsStore.getState().settings.homeFloats);
}

function saveFloats(homeFloats: HomeFloat[]): void {
  void useSettingsStore.getState().update({ homeFloats });
}

export function returnBand(band: HomeBandId): void {
  saveFloats(floatsNow().filter((item) => item.id !== band));
}

/** 끌던 영역을 패널 밖에서 놓았으면 쪽지로 띄우고 true를 돌려준다. */
export async function floatBandIfOutside(band: HomeBandId): Promise<boolean> {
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
  saveFloats([...floatsNow().filter((item) => item.id !== band), { id: band, x, y, folded: false }]);
  return true;
}

interface BandNoteHandlers {
  launch: (tool: ToolItem) => void;
  openNotice: (item: NoticeItem) => void;
}

/** 패널 창에서 한 번만 쓴다. 저장된 쪽지를 열고 내용을 맞추며, 쪽지에서 누른 것을 처리한다. */
export function useBandNotes(active: boolean, handlers: BandNoteHandlers): void {
  const floats = useSettingsStore((state) => state.settings.homeFloats);
  const skin = useSettingsStore((state) => state.settings.panelSkin);
  const font = useSettingsStore((state) => state.settings.uiFont);
  const tools = useToolStore((state) => state.tools);
  const notices = useNoticeStore((state) => state.notices);
  const opened = useRef(new Map<HomeBandId, string>());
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
          panel.listen<{ band: HomeBandId }>("band-return", (event) => returnBand(event.payload.band)),
          panel.listen<{ band: HomeBandId; x: number; y: number }>("band-placed", (event) => {
            const { band, x, y } = event.payload;
            saveFloats(floatsNow().map((item) => (item.id === band ? { ...item, x, y } : item)));
          }),
          panel.listen<{ band: HomeBandId; folded: boolean }>("band-folded", (event) => {
            const { band, folded } = event.payload;
            saveFloats(floatsNow().map((item) => (item.id === band ? { ...item, folded } : item)));
          }),
          panel.listen<{ band: HomeBandId; row: string }>("band-pick", (event) => {
            const { band, row } = event.payload;
            if (band !== "notice") {
              const tool = homeTools(band).find((item) => item.id === row);
              if (tool) {
                handlerRef.current.launch(tool);
              }
              return;
            }
            const notice = homeNotices().find((item) => item.id === row);
            if (notice?.url) {
              void launchQuickUrl(notice.url);
            } else if (notice) {
              // 패널을 띄우면 홈의 검색칸으로 가는 신호가 함께 온다. 그 뒤에 공지를 연다.
              void showPanel().then(() => {
                window.setTimeout(() => handlerRef.current.openNotice(notice), 80);
              });
            }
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
      const wanted = floatsNow();
      for (const band of [...opened.current.keys()]) {
        if (!wanted.some((item) => item.id === band)) {
          opened.current.delete(band);
          await invoke("band_close", { band }).catch(() => undefined);
        }
      }
      for (const float of wanted) {
        const board = boardFor(float);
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
          // 창을 만들지 못하면 패널의 돌려놓기로 되돌릴 수 있다.
        }
      }
    });
  }, [listening, floats, skin, font, tools, notices]);
}
