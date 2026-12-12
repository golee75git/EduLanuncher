import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { listEdited, listReceived, type FileKind, type ReceivedList } from "../services/receivedService";

/** 화면을 열 때와 패널이 다시 보일 때만 읽는다. 새로 읽으면 앞의 임시 번호는 쓸 수 없다. */
export function useReceived(limit: number, kind: FileKind = "received") {
  const [list, setList] = useState<ReceivedList | null>(null);
  const [failed, setFailed] = useState(false);
  const turn = useRef(0);

  const reload = useCallback(async () => {
    const mine = ++turn.current;
    try {
      const next = await (kind === "edited" ? listEdited(limit) : listReceived(limit));
      if (mine === turn.current) {
        setList(next);
        setFailed(false);
      }
    } catch {
      // 브라우저 미리보기에는 이 명령이 없다.
      if (mine === turn.current) {
        setFailed(true);
      }
    }
  }, [limit, kind]);

  useEffect(() => {
    let off: (() => void) | undefined;
    let gone = false;
    void reload();
    void listen("panel-shown", () => void reload())
      .then((stop) => {
        if (gone) {
          stop();
        } else {
          off = stop;
        }
      })
      .catch(() => undefined);
    return () => {
      gone = true;
      turn.current += 1;
      off?.();
    };
  }, [reload]);

  return { list, failed, reload };
}
