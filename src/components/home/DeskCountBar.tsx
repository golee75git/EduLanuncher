import { invoke } from "@tauri-apps/api/core";
import { CircleCheck } from "lucide-react";
import { useRef, useState } from "react";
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

export function DeskCountBar() {
  const on = useSettingsStore((state) => state.settings.showDeskCounts);
  const menuGo = useSettingsStore((state) => state.settings.deskMenuGo);
  const { fine, move, neis, data } = useDeskStore((state) => state.rows);
  const reloadNote = useDeskStore((state) => state.reloadNote);
  const [openNote, setOpenNote] = useState("");
  const opening = useRef(false);

  function openSite(url: string, side?: "neis") {
    if (opening.current || !allowedSite(url)) return;
    opening.current = true;
    setOpenNote("");
    // 켜 둔 경우에만, 사이트가 열린 뒤 그 화면에서 정해 둔 메뉴를 한 번 눌러 달라고 맡긴다.
    if (side && menuGo) {
      void invoke("request_desk_go", { side }).catch(() => undefined);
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
