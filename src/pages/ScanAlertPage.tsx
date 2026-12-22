import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ShieldAlert, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { loadSettings } from "../services/storageService";
import "../scan-alert.css";

type AlertRow = { label: string; count: number };
type AlertData = {
  tone: "high" | "possible";
  grade: string;
  rows: AlertRow[];
  more: number;
  partial: boolean;
  seq: number;
};

/**
 * 파일을 열었을 때 개인정보로 보이는 내용이 있으면 화면 오른쪽 아래에 잠깐 뜨는 알림 창.
 * 파일 이름과 원문은 받지 않고, 종류와 건수만 그린다. 일정 시간이 지나면 저절로 사라지고,
 * 마우스를 올리면 멈춘다.
 */
export function ScanAlertPage() {
  const [data, setData] = useState<AlertData | null>(null);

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
            <div className="sa-head">
              <span className="sa-badge" aria-hidden="true">
                <ShieldAlert />
              </span>
              <div className="sa-title">
                <strong>개인정보 확인</strong>
                <span className="sa-grade">위험도 {data.grade}</span>
              </div>
              <button type="button" className="sa-close" aria-label="알림 닫기" onClick={hide}>
                <X aria-hidden="true" />
              </button>
            </div>
            <p className="sa-text">
              방금 연 파일에 개인정보로 보이는 내용이 있을 수 있습니다. 보내거나 올리기 전에 확인해 주세요.
              {data.partial ? " 문서 일부만 검사되었습니다." : ""}
            </p>
            {data.rows.length > 0 ? (
              <ul className="sa-rows">
                {data.rows.map((row) => (
                  <li key={row.label}>
                    {row.label}
                    <b>{row.count}</b>
                  </li>
                ))}
                {data.more > 0 ? <li className="sa-more">외 {data.more}종</li> : null}
              </ul>
            ) : null}
            <span className="sa-bar" onAnimationEnd={hide} />
          </div>
        </div>
      ) : null}
    </>
  );
}
