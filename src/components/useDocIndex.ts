import { useCallback, useEffect, useState } from "react";
import {
  docSearchOverview,
  docSearchStatus,
  startDocIndex,
  type DocOverview,
  type DocStatus,
} from "../services/documentSearchService";

export function errorText(error: unknown, fallback: string): string {
  if (typeof error === "string") {
    return error;
  }
  return error instanceof Error ? error.message : fallback;
}

/** 찾을 곳과 색인 진행을 함께 본다. `revision` 이 바뀌면 검색을 다시 한다. */
export function useDocIndex(active: boolean) {
  const [overview, setOverview] = useState<DocOverview | null>(null);
  const [status, setStatus] = useState<DocStatus | null>(null);
  const [message, setMessage] = useState("");
  const [revision, setRevision] = useState(0);
  const running = status?.running ?? false;

  const refresh = useCallback(async () => {
    const [nextOverview, nextStatus] = await Promise.all([docSearchOverview(), docSearchStatus()]);
    setOverview(nextOverview);
    setStatus(nextStatus);
  }, []);

  useEffect(() => {
    if (active) {
      void refresh().catch(() => undefined);
    }
  }, [active, refresh]);

  useEffect(() => {
    if (!active || !running) {
      return;
    }
    const timer = window.setInterval(() => {
      void docSearchStatus()
        .then((next) => {
          setStatus(next);
          if (!next.running) {
            setMessage(next.message);
            setRevision((current) => current + 1);
            void refresh().catch(() => undefined);
          }
        })
        .catch(() => undefined);
    }, 500);
    return () => window.clearInterval(timer);
  }, [active, running, refresh]);

  const start = () => {
    setMessage("");
    void startDocIndex()
      .then(async () => {
        await refresh();
        // 아주 빨리 끝난 색인은 위의 확인에 걸리지 않으므로 여기서도 알린다.
        setRevision((current) => current + 1);
      })
      .catch((error: unknown) => setMessage(errorText(error, "색인을 시작하지 못했습니다.")));
  };

  const configured = Boolean(
    overview && (overview.folders.length > 0 || overview.known.some((place) => place.id)),
  );

  return { overview, status, running, configured, message, revision, refresh, start, setMessage };
}

export type DocIndex = ReturnType<typeof useDocIndex>;
