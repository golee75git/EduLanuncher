import { ArrowLeft } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { DocPlaces } from "../components/DocPlaces";
import { DocEmpty, DocHitCard } from "../components/DocResults";
import { SearchBar } from "../components/SearchBar";
import { useDocIndex } from "../components/useDocIndex";
import { latinLookup } from "../services/keyLine";
import { openListed, openListedFolder } from "../services/launcherService";
import { clearSearchGrants } from "../services/windowService";
import { queryDocuments, type DocHit } from "../services/documentSearchService";

interface DocSearchPageProps {
  initialQuery?: string;
  /** 참이면 '찾을 곳'부터 연다. */
  initialSetup?: boolean;
  onBack: () => void;
}

export function DocSearchPage({ initialQuery = "", initialSetup = false, onBack }: DocSearchPageProps) {
  const [query, setQuery] = useState(initialQuery);
  const [setup, setSetup] = useState(initialSetup);
  const [hits, setHits] = useState<DocHit[]>([]);
  const [hint, setHint] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [openNote, setOpenNote] = useState("");
  const batch = useRef("");
  const index = useDocIndex(true);

  useEffect(() => {
    return () => {
      if (batch.current) {
        void clearSearchGrants("doc", batch.current);
      }
    };
  }, []);

  useEffect(() => {
    const needle = latinLookup(query);
    if (!needle) {
      setHits([]);
      setHint("");
      setError("");
      if (batch.current) {
        void clearSearchGrants("doc", batch.current);
        batch.current = "";
      }
      return;
    }
    let cancelled = false;
    setBusy(true);
    const timer = window.setTimeout(() => {
      void (async () => {
        try {
          const found = await queryDocuments(needle, 40);
          if (!cancelled) {
            batch.current = found.batch;
            setHits(found.hits);
            setHint(found.hint);
            setError("");
          }
        } catch (findError) {
          if (!cancelled) {
            setHits([]);
            setHint("");
            setError(findError instanceof Error ? findError.message : "찾지 못했습니다.");
          }
        } finally {
          if (!cancelled) {
            setBusy(false);
          }
        }
      })();
    }, 300);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [query, index.revision]);

  const open = (work: Promise<unknown>) => {
    void work.catch((openError) => {
      setOpenNote(openError instanceof Error ? openError.message : "실행할 수 없습니다.");
    });
  };
  const places = hits.reduce((sum, hit) => sum + hit.count, 0);

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button
          type="button"
          className="icon-btn"
          onClick={() => (setup && query.trim() ? setSetup(false) : onBack())}
          aria-label="뒤로"
        >
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{setup ? "찾을 곳" : "내 문서"}</h1>
        {setup ? null : (
          <button type="button" className="btn-secondary h-8 w-auto px-3 text-xs" onClick={() => setSetup(true)}>
            찾을 곳
          </button>
        )}
      </header>
      {setup ? null : <SearchBar value={query} onChange={setQuery} placeholder="문서 속 문장 찾기" />}
      <div className="min-h-0 flex-1 space-y-2 overflow-y-auto p-3">
        {setup ? (
          <DocPlaces
            index={index}
            onDone={() => {
              index.start();
              setSetup(false);
            }}
          />
        ) : (
          <>
            {openNote ? <p className="text-sm text-quiet">{openNote}</p> : null}
            {index.running ? (
              <p className="text-xs leading-5 text-quiet">색인하는 중입니다. 끝나면 다시 찾습니다.</p>
            ) : null}
            {!query.trim() ? (
              <p className="text-sm text-quiet">본문은 세 글자 이상으로 검색할 수 있습니다.</p>
            ) : busy && hits.length === 0 ? (
              <p className="text-sm text-quiet">문서 속을 찾는 중…</p>
            ) : error ? (
              <p className="text-sm text-quiet">{error}</p>
            ) : hits.length === 0 ? (
              <DocEmpty index={index} hint={hint} onSetup={() => setSetup(true)} />
            ) : (
              <>
                <p className="text-xs leading-5 text-quiet">
                  파일 {hits.length}개{places > 0 ? `에서 ${places}곳` : ""} · 파일 이름을 누르면 열립니다. 띄어쓰기와
                  줄바꿈은 무시하고 찾았습니다.
                </p>
                {hint ? <p className="text-xs leading-5 text-quiet">{hint}</p> : null}
                {hits.map((hit) => (
                  <DocHitCard
                    key={hit.launchId || hit.name}
                    hit={hit}
                    query={query}
                    snippets={2}
                    onOpen={() => open(openListed(hit.launchId))}
                    onFolder={() => open(openListedFolder(hit.folderId))}
                  />
                ))}
              </>
            )}
          </>
        )}
      </div>
    </div>
  );
}
