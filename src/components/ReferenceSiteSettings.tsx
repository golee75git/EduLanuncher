import { useEffect, useState } from "react";
import { loadOrgPolicy } from "../services/orgPolicy";
import {
  REFERENCE_NAME_LIMIT,
  REFERENCE_PROBE_WORD,
  REFERENCE_SITE_LIMIT,
  templateFromResult,
} from "../services/referenceSiteRules";
import { probeReferenceSite } from "../services/referenceSiteService";
import { useSettingsStore } from "../stores/settingsStore";
import type { ReferenceSite } from "../types/referenceSite";

const KIND_LABEL: Record<ReferenceSite["kind"], string> = {
  app: "런처에 표시",
  site: "브라우저 · 사이트 검색",
  google: "브라우저 · 구글 검색",
};

const FIELD = "w-full rounded-lg border border-line bg-card px-2.5 py-1.5 text-[13px] text-desk";
const SMALL = "shrink-0 rounded-md border border-line px-2 py-0.5 text-[12px] text-desk disabled:opacity-40";

export function ReferenceSiteSettings() {
  const sites = useSettingsStore((state) => state.settings.referenceSites);
  const update = useSettingsStore((state) => state.update);
  const [blocked, setBlocked] = useState(false);
  const [name, setName] = useState("");
  const [address, setAddress] = useState("");
  const [resultAddress, setResultAddress] = useState("");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState("");

  useEffect(() => {
    void loadOrgPolicy().then((policy) => setBlocked(policy.disableReferenceSites));
  }, []);

  if (blocked) {
    return <p className="text-[12px] text-quiet">조직 정책으로 참고 사이트 검색을 쓸 수 없습니다.</p>;
  }

  const save = (next: ReferenceSite[]) => void update({ referenceSites: next });

  const move = (index: number, step: number) => {
    const next = [...sites];
    [next[index], next[index + step]] = [next[index + step], next[index]];
    save(next);
  };

  const add = async () => {
    const title = name.trim().slice(0, REFERENCE_NAME_LIMIT);
    if (!title || !address.trim()) {
      setNote("이름과 주소를 넣어 주세요.");
      return;
    }
    setBusy(true);
    setNote("사이트를 확인하는 중입니다.");
    try {
      const { host, tool } = await probeReferenceSite(address.trim());
      const base = { id: crypto.randomUUID(), name: title, host };
      let site: ReferenceSite;
      if (tool) {
        site = { ...base, kind: "app", tool };
      } else if (resultAddress.trim()) {
        const template = templateFromResult(resultAddress, host);
        if (!template) {
          setNote(
            `결과 주소에서 '${REFERENCE_PROBE_WORD}'를 찾지 못했습니다. 그 칸을 비우면 구글 검색으로 등록합니다.`,
          );
          return;
        }
        site = { ...base, kind: "site", template };
      } else {
        site = { ...base, kind: "google" };
      }
      save([...useSettingsStore.getState().settings.referenceSites, site]);
      setName("");
      setAddress("");
      setResultAddress("");
      setNote(`등록했습니다. ${KIND_LABEL[site.kind]}`);
    } catch (error) {
      setNote(typeof error === "string" ? error : "확인하지 못했습니다.");
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-2">
      <p className="text-[12px] text-quiet">
        홈 검색에서 「참고 사이트에서 찾기」를 누르거나 Ctrl+Enter를 치면 여기 등록한 곳에서 먼저 찾습니다.
      </p>
      {sites.map((site, index) => (
        <div key={site.id} className="flex items-center gap-1.5">
          <span className="min-w-0 flex-1">
            <span className="block truncate text-[13px] text-desk">{site.name}</span>
            <span className="block truncate text-[11px] text-quiet">
              {site.host} · {KIND_LABEL[site.kind]}
            </span>
          </span>
          <button type="button" className={SMALL} disabled={index === 0} onClick={() => move(index, -1)} aria-label={`${site.name} 위로`}>
            ▲
          </button>
          <button type="button" className={SMALL} disabled={index === sites.length - 1} onClick={() => move(index, 1)} aria-label={`${site.name} 아래로`}>
            ▼
          </button>
          <button type="button" className={SMALL} onClick={() => save(sites.filter((item) => item.id !== site.id))}>
            삭제
          </button>
        </div>
      ))}
      {sites.length >= REFERENCE_SITE_LIMIT ? (
        <p className="text-[12px] text-quiet">{REFERENCE_SITE_LIMIT}개까지 등록할 수 있습니다.</p>
      ) : (
        <>
          <input className={FIELD} value={name} onChange={(event) => setName(event.target.value)} placeholder="이름" aria-label="참고 사이트 이름" />
          <input className={FIELD} value={address} onChange={(event) => setAddress(event.target.value)} placeholder="주소 (https://…)" aria-label="참고 사이트 주소" />
          <input
            className={FIELD}
            value={resultAddress}
            onChange={(event) => setResultAddress(event.target.value)}
            placeholder={`(선택) 그 사이트에서 '${REFERENCE_PROBE_WORD}'를 검색한 결과 주소`}
            aria-label="검색 결과 주소"
          />
          <p className="text-[11px] text-quiet">
            확인할 때 그 사이트에 접속합니다. 찾기를 실행하면 검색어가 그 사이트(또는 구글)로 전송됩니다.
          </p>
          <button type="button" className={SMALL} disabled={busy} onClick={() => void add()}>
            확인 후 등록
          </button>
        </>
      )}
      {note ? <p role="status" className="text-[12px] text-desk">{note}</p> : null}
    </div>
  );
}
