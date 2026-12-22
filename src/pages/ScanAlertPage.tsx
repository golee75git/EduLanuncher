import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { EyeOff, FileText, ShieldAlert, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { loadSettings } from "../services/storageService";
import "../scan-alert.css";

type AlertRow = { label: string; code: string; count: number };
type DetailItem = { index: number; masked: string; place: string; context?: string | null };
type DetailData = { selectable: boolean; items: DetailItem[]; more: number };
type SelectResult = { ok: boolean; note: string };
type CopyResult = { ok: boolean; note: string; can_reveal: boolean };
type AlertData = {
  tone: "high" | "possible";
  grade: string;
  rows: AlertRow[];
  more: number;
  partial: boolean;
  seq: number;
  hidden: number;
  hidden_sheets: string[];
  copyable: boolean;
  file: string;
  tracking: boolean;
};

/** 개인정보 자리를 뜻하는 블록 글자(█)를 검은 칸으로 그린다. 나머지 글자는 그대로 둔다. */
function BlockedText({ text }: { text: string }) {
  return (
    <>
      {text.split(/(█+)/).map((part, index) =>
        part.startsWith("█") ? (
          <i key={index} className="sa-block" aria-label="가려진 개인정보">
            {"\u00a0".repeat(Math.min(part.length, 10))}
          </i>
        ) : (
          <span key={index}>{part}</span>
        ),
      )}
    </>
  );
}

/**
 * 파일을 열었을 때 개인정보로 보이는 내용이 있으면 화면 오른쪽 아래에 잠깐 뜨는 알림 창.
 * 파일 이름(경로 없이)과 개인정보 종류·건수만 받아 그린다. 열린 파일이 확인되면 그 파일을 닫을 때
 * 창이 같이 닫히고, 확인되지 않으면 일정 시간 뒤 저절로 사라진다(마우스를 올리면 멈춘다).
 */
export function ScanAlertPage() {
  const [data, setData] = useState<AlertData | null>(null);
  const [openCode, setOpenCode] = useState<string | null>(null);
  const [detail, setDetail] = useState<DetailData | null>(null);
  const [loading, setLoading] = useState(false);
  const [selectNote, setSelectNote] = useState<SelectResult | null>(null);
  const [copyState, setCopyState] = useState<CopyResult | null>(null);
  const [copying, setCopying] = useState(false);

  // 새 알림이 오면 열어 둔 목록은 닫는다. 창 크기는 새 알림을 띄울 때 백엔드가 되돌린다.
  useEffect(() => {
    setOpenCode(null);
    setDetail(null);
    setLoading(false);
    setSelectNote(null);
    setCopyState(null);
    setCopying(false);
  }, [data?.seq]);

  const makeCopy = useCallback(async () => {
    setCopying(true);
    const result = await invoke<CopyResult | null>("scan_alert_copy").catch(() => null);
    setCopyState(result ?? { ok: false, note: "가린 사본을 만들지 못했습니다.", can_reveal: false });
    setCopying(false);
  }, []);

  // 칸 선택 결과 안내는 잠깐만 보인다.
  useEffect(() => {
    if (!selectNote) {
      return;
    }
    const timer = window.setTimeout(() => setSelectNote(null), 5000);
    return () => window.clearTimeout(timer);
  }, [selectNote]);

  const selectCells = useCallback(async (code: string, indexes: number[]) => {
    const result = await invoke<SelectResult | null>("scan_alert_select", { code, indexes }).catch(() => null);
    setSelectNote(result ?? { ok: false, note: "칸을 선택하지 못했습니다." });
  }, []);

  const toggle = useCallback(
    async (code: string) => {
      if (openCode === code) {
        setOpenCode(null);
        setDetail(null);
        setSelectNote(null);
        await invoke("scan_alert_resize", { open: false }).catch(() => undefined);
        return;
      }
      setLoading(true);
      const found = await invoke<DetailData | null>("scan_alert_detail", { code }).catch(() => null);
      if (openCode === null) {
        await invoke("scan_alert_resize", { open: true }).catch(() => undefined);
      }
      setSelectNote(null);
      setOpenCode(code);
      setDetail(found ?? { selectable: false, items: [], more: 0 });
      setLoading(false);
    },
    [openCode],
  );

  const hide = useCallback(() => {
    void invoke("scan_alert_hide").catch(() => undefined);
  }, []);

  useEffect(() => {
    let cancelled = false;
    const pull = () => {
      void invoke<AlertData | null>("scan_alert_peek")
        .then((next) => {
          if (!cancelled && next) {
            setData(next);
          }
        })
        .catch(() => undefined);
    };
    pull();
    const stop = listen("scan-alert-update", pull);
    void (async () => {
      try {
        const settings = await loadSettings();
        if (cancelled) {
          return;
        }
        if (settings.uiFont) {
          document.documentElement.style.setProperty("--font-sans", `"${settings.uiFont}", system-ui, sans-serif`);
        }
      } catch {
        // 설정을 못 읽으면 기본 글꼴로 둔다.
      }
    })();
    return () => {
      cancelled = true;
      void stop.then((off) => off());
    };
  }, []);

  return (
    <>
      {/* 첫 그림부터 투명이어야 창 둘레에 네모가 비치지 않는다. */}
      <style>{"html,body,#root{background:transparent!important;overflow:hidden}"}</style>
      {data ? (
        // seq가 바뀌면 새로 그려서 들어오는 움직임과 남은 시간 막대가 처음부터 다시 간다.
        <div className="sa-wrap" key={data.seq}>
          <div className={`sa-card sa-${data.tone}`} role="alert">
            <div className="sa-head" data-tauri-drag-region>
              <span className="sa-badge" aria-hidden="true" data-tauri-drag-region>
                <ShieldAlert />
              </span>
              <div className="sa-title" data-tauri-drag-region>
                <strong>개인정보 확인</strong>
                <span className="sa-grade">위험도 {data.grade}</span>
              </div>
              <button type="button" className="sa-close" aria-label="알림 닫기" onClick={hide}>
                <X aria-hidden="true" />
              </button>
            </div>
            {copyState ? (
              <p className={`sa-file sa-copy-note${copyState.ok ? "" : " sa-copy-fail"}`} title={copyState.note}>
                <span>{copyState.note}</span>
                {copyState.can_reveal ? (
                  <button type="button" className="sa-copy-btn" onClick={() => void invoke("scan_alert_reveal_copy").catch(() => undefined)}>
                    폴더에서 보기
                  </button>
                ) : null}
              </p>
            ) : data.file ? (
              <p className="sa-file" title={data.file}>
                <FileText aria-hidden="true" />
                <span>{data.file}</span>
                {data.copyable ? (
                  <button type="button" className="sa-copy-btn" disabled={copying} onClick={() => void makeCopy()} title="원본 옆에 개인정보를 검은 칸으로 가린 새 파일을 만듭니다. 원본은 바뀌지 않습니다.">
                    {copying ? "만드는 중…" : "가린 사본 만들기"}
                  </button>
                ) : null}
              </p>
            ) : null}
            <p className="sa-text">
              방금 연 파일에 개인정보로 보이는 내용이 있을 수 있습니다. 보내거나 올리기 전에 확인해 주세요.
              {data.partial ? " 문서 일부만 검사되었습니다." : ""}
            </p>
            {data.hidden > 0 ? (
              <p className="sa-hidden">
                <EyeOff aria-hidden="true" />
                <span>
                  숨겨진 시트·행·열·메모에서 {data.hidden}건 발견
                  {data.hidden_sheets.length > 0 ? (
                    <em>숨겨진 시트: {data.hidden_sheets.join(", ")}</em>
                  ) : null}
                </span>
              </p>
            ) : null}
            {data.rows.length > 0 ? (
              <ul className="sa-rows">
                {data.rows.map((row) => (
                  <li key={row.label}>
                    <button
                      type="button"
                      className={`sa-chip${openCode === row.code ? " sa-chip-on" : ""}`}
                      aria-expanded={openCode === row.code}
                      disabled={loading || row.code === "face"}
                      onClick={() => void toggle(row.code)}
                      title={row.code === "face" ? undefined : "눌러서 찾은 내용 보기"}
                    >
                      {row.label}
                      <b>{row.count}</b>
                    </button>
                  </li>
                ))}
                {data.more > 0 ? <li className="sa-more">외 {data.more}종</li> : null}
              </ul>
            ) : null}
            {openCode !== null && detail ? (
              <div className="sa-detail">
                <div className="sa-detail-top">
                  <p className="sa-detail-head">찾은 내용 · 일부를 가려서 보여 줍니다</p>
                  {detail.selectable && detail.items.length > 1 ? (
                    <button
                      type="button"
                      className="sa-pick-all"
                      onClick={() => void selectCells(openCode, detail.items.map((item) => item.index))}
                    >
                      엑셀에서 모두 선택
                    </button>
                  ) : null}
                </div>
                {detail.items.length > 0 ? (
                  <ul>
                    {detail.items.map((item) => (
                      <li key={`${item.index}-${item.place}`} className={item.context ? "sa-has-ctx" : undefined}>
                        {detail.selectable ? (
                          <button
                            type="button"
                            className="sa-pick"
                            title="엑셀에서 이 칸 선택"
                            onClick={() => void selectCells(openCode, [item.index])}
                          >
                            <code>{item.masked}</code>
                            <span>{item.place}</span>
                          </button>
                        ) : (
                          <>
                            <code>{item.masked}</code>
                            <span>{item.place}</span>
                            {item.context ? (
                              <p className="sa-ctx" title="개인정보 자리는 검은 칸으로 가렸습니다">
                                <BlockedText text={item.context} />
                              </p>
                            ) : null}
                          </>
                        )}
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="sa-detail-empty">파일이 바뀌어 내용을 다시 찾지 못했습니다.</p>
                )}
                {detail.more > 0 ? <p className="sa-detail-more">외 {detail.more}건</p> : null}
                {selectNote ? <p className={`sa-select-note${selectNote.ok ? "" : " sa-select-fail"}`}>{selectNote.note}</p> : null}
              </div>
            ) : null}
            {data.tracking || openCode !== null ? null : <span className="sa-bar" onAnimationEnd={hide} />}
          </div>
        </div>
      ) : null}
    </>
  );
}
