import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { CircleCheck } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { launchQuickUrl } from "../../services/launcherService";
import { useDeskStore, type DeskRow } from "../../stores/deskStore";
import { useSettingsStore } from "../../stores/settingsStore";

const fineSite = "https://klef.gwe.go.kr/keris_ui/main.do";
// 결재대기 목록. 로그인한 같은 브라우저에서 이 주소로 바로 열리는 것을 확인했다.
const fineWait = "https://klef.gwe.go.kr/bms/cz/cb/viw/retrieveSanctnWaitDocList.do";
const neisSite = "https://gwe.neis.go.kr";
const dataSite = "https://gwe.edmgr.kr";

function allowedSite(url: string): boolean {
  return url === fineSite || url === fineWait || url === neisSite || url === dataSite;
}

function label(row: DeskRow): string {
  return row.ready ? `${row.n}건` : "로그인 안됨";
}

function named(title: string, row: DeskRow): string {
  return row.ready ? `${title} ${row.n}건` : `${title} 로그인 안됨`;
}

function countChip(text: string, ready: boolean, url: string, openSite: (url: string, side?: "neis") => void, side?: "neis") {
  const tone = ready ? "bg-ink-soft" : "bg-zone-alert";
  return (
    <button type="button" className={`cursor-pointer rounded px-1 underline ${tone}`} onClick={() => openSite(url, side)}>
      {text}
    </button>
  );
}

/** 확장이 알려 온 상황을 모아 사용자에게 한 줄로 알려 준다. 코드는 확장과 약속한 다섯 가지뿐이다. */
function goMessage(codes: Set<string>): string {
  if (codes.has("pressed")) return "나이스에서 미결/협조함 메뉴를 눌렀습니다.";
  if (codes.has("covered")) return "미결/협조함 메뉴가 팝업 등에 가려져 누르지 못했습니다. 팝업을 닫고 다시 눌러 보세요.";
  if (codes.has("missing")) return "나이스 화면에서 미결/협조함 메뉴를 15초 안에 찾지 못했습니다.";
  if (codes.has("stale")) return "다른 나이스 화면이 먼저 눌렀거나 요청이 끝나 누르지 않았습니다.";
  if (codes.has("ask")) return "나이스 화면이 요청은 받았지만 결과를 알리지 않았습니다.";
  return "나이스 화면의 확장이 응답하지 않았습니다. 확장을 다시 로드하고(버전 1.1.0 이상) 설정에서 이 기능이 켜져 있는지 확인하세요.";
}

export function DeskCountBar() {
  const on = useSettingsStore((state) => state.settings.showDeskCounts);
  const menuGo = useSettingsStore((state) => state.settings.deskMenuGo);
  const { fine, move, neis, data } = useDeskStore((state) => state.rows);
  const reloadNote = useDeskStore((state) => state.reloadNote);
  const [openNote, setOpenNote] = useState("");
  const opening = useRef(false);
  const goCodes = useRef<Set<string>>(new Set());
  const goTimer = useRef<number | undefined>(undefined);

  function finishGo() {
    window.clearTimeout(goTimer.current);
    goTimer.current = undefined;
    setOpenNote(goMessage(goCodes.current));
  }

  useEffect(() => {
    let stop: (() => void) | undefined;
    let gone = false;
    void listen<{ side: string; code: string }>("desk-go-note", (event) => {
      if (goTimer.current === undefined) return;
      goCodes.current.add(event.payload.code);
      if (event.payload.code === "pressed") {
        finishGo();
      } else if (event.payload.code === "ask") {
        setOpenNote("나이스 화면에서 미결/협조함 메뉴를 찾는 중입니다…");
      }
    }).then((unlisten) => {
      if (gone) unlisten();
      else stop = unlisten;
    });
    return () => {
      gone = true;
      stop?.();
      window.clearTimeout(goTimer.current);
    };
  }, []);

  function openSite(url: string, side?: "neis") {
    if (opening.current || !allowedSite(url)) return;
    opening.current = true;
    setOpenNote("");
    // 켜 둔 경우에만, 사이트가 열린 뒤 그 화면에서 정해 둔 메뉴를 한 번 눌러 달라고 맡긴다.
    if (side && menuGo) {
      void invoke("request_desk_go", { side }).catch(() => undefined);
      // 확장이 알려 오는 상황을 모은다. 20초 안에 하나도 없으면 확장이 응답하지 않은 것으로 본다.
      goCodes.current = new Set();
      window.clearTimeout(goTimer.current);
      goTimer.current = window.setTimeout(finishGo, 20000);
    }
    void launchQuickUrl(url)
      .catch(() => setOpenNote("사이트를 열지 못했습니다."))
      .finally(() => {
        opening.current = false;
      });
  }

  if (!on) return null;
  return (
    <div className="skin-zone mx-auto mb-1 w-full max-w-[600px] shrink-0 rounded-md border border-line bg-card px-7 py-1.5 text-[11px] leading-5 text-desk" data-zone="sign">
      <div className="sz-head sz-only">
        <h2 className="sz-name">
          <CircleCheck className="sz-icon" aria-hidden="true" />
          결재
        </h2>
      </div>
      <div className="sz-body">
      <p>
        K-에듀파인: {countChip(named("결재", fine), fine.ready, fine.ready ? fineWait : fineSite, openSite)},{" "}
        {countChip(named("진행", move), move.ready, fineSite, openSite)} · 나이스:{" "}
        {countChip(label(neis), neis.ready, neisSite, openSite, "neis")} · 교육행정데이터통합관리:{" "}
        {countChip(label(data), data.ready, dataSite, openSite)}
      </p>
      {reloadNote ? (
        <p>
          확장 파일을 설치본으로 다시 두었습니다. 주소창에 edge://extensions 를 입력하고 업무 건수 줄의 다시 로드를 누른 뒤
          업무 화면을 새로고침하세요.
        </p>
      ) : null}
      {openNote ? <p>{openNote}</p> : null}
      </div>
    </div>
  );
}
