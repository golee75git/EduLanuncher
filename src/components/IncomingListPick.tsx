import { useMemo, useState } from "react";
import type { LauncherPack } from "../data/educationPack";
import { applyLauncherBackup, type LauncherBackup } from "../services/backupService";
import { describePackApply } from "../services/launcherPackService";
import { isLockedScanTool, useAdminToolStore } from "../stores/adminToolStore";
import { useToolStore } from "../stores/toolStore";
import type { ToolItem, ToolType } from "../types/tool";

type PickRow = { tool: ToolItem; note: string };

function kindLabel(type: ToolType): string {
  if (type === "app") return "프로그램";
  if (type === "file") return "파일";
  if (type === "folder") return "폴더";
  if (type === "url") return "사이트";
  return "앱 안";
}

function localKind(type: ToolType): boolean {
  return type === "app" || type === "file" || type === "folder";
}

function toolRows(pack: LauncherPack, existing: ToolItem[], adminOn: boolean): PickRow[] {
  const rows: PickRow[] = [];
  for (const tool of pack.tools) {
    if (!adminOn && isLockedScanTool(tool.id, tool.target)) {
      continue;
    }
    const have = existing.find((item) => item.id === tool.id);
    if (!have) {
      rows.push({ tool, note: "새로 넣음" });
      continue;
    }
    if (!have.target.trim() && tool.target.trim()) {
      rows.push({ tool, note: "빈 주소만 채움" });
    }
  }
  return rows;
}

function backupRows(backup: LauncherBackup, adminOn: boolean): { rows: PickRow[]; held: number } {
  const rows: PickRow[] = [];
  let held = 0;
  for (const tool of backup.tools) {
    if (!adminOn && isLockedScanTool(tool.id, tool.target)) {
      held += 1;
      continue;
    }
    rows.push({ tool, note: kindLabel(tool.type) });
  }
  return { rows, held };
}

interface IncomingListPickProps {
  pack?: LauncherPack;
  backup?: LauncherBackup;
  onClose: () => void;
  onDone: (message: string) => void;
}

export function IncomingListPick({ pack, backup, onClose, onDone }: IncomingListPickProps) {
  const existing = useToolStore((state) => state.tools);
  const adminOn = useAdminToolStore((state) => state.enabled);
  const listed = useMemo(() => {
    if (pack) {
      return { rows: toolRows(pack, existing, adminOn), held: 0 };
    }
    if (backup) {
      return backupRows(backup, adminOn);
    }
    return { rows: [], held: 0 };
  }, [pack, backup, existing, adminOn]);
  const [picked, setPicked] = useState<Record<string, boolean>>(() =>
    Object.fromEntries(listed.rows.map((row) => [row.tool.id, true])),
  );
  const [step, setStep] = useState<"list" | "local">("list");
  const [busy, setBusy] = useState(false);
  const chosen = listed.rows.filter((row) => picked[row.tool.id]);
  const localCount = chosen.filter((row) => localKind(row.tool.type)).length;
  const canApply = backup ? true : chosen.length > 0;

  async function commit() {
    setBusy(true);
    try {
      if (pack) {
        const result = await useToolStore.getState().applyLauncherPack({
          ...pack,
          tools: chosen.map((row) => row.tool),
        });
        const parts = [describePackApply(result.added, result.updated)];
        if (result.skipped > 0) {
          parts.push(`관리자 도구가 꺼져 있어 ${result.skipped}개 항목을 건너뛰었습니다.`);
        }
        onDone(parts.join(" "));
        return;
      }
      if (backup) {
        onDone(await applyLauncherBackup(backup, chosen.map((row) => row.tool.id)));
      }
    } finally {
      setBusy(false);
    }
  }

  const title = backup ? "백업에서 고르기" : "바로가기 Pack에서 고르기";
  return (
    <div className="absolute inset-0 z-40 flex items-center justify-center bg-desk/40 p-4 backdrop-blur-sm">
      <div className="card-surface flex max-h-[90%] w-full max-w-sm flex-col p-4 shadow-pop">
        <h3 className="text-base font-semibold text-desk">{title}</h3>
        {step === "local" ? (
          <p className="mt-2 text-sm leading-6 text-quiet">
            고른 항목에 프로그램·파일·폴더 {localCount}개가 있습니다. 이 PC의 경로가 다를 수 있습니다. 이 항목을
            넣을까요?
          </p>
        ) : (
          <p className="mt-2 text-sm leading-6 text-quiet">
            {backup
              ? `고른 바로가기만 남습니다. 할 일 ${backup.todos.length}건, 메모, 공지 ${backup.notices.notices.length}건, 표시 설정은 이 백업으로 바뀝니다.`
              : `${pack?.name ?? "바로가기 Pack"}. 새 바로가기와 빈 주소만 고릅니다. 이미 주소가 있는 항목은 바꾸지 않습니다.`}
            {listed.held > 0 ? ` 관리자 도구가 꺼져 있어 ${listed.held}개 항목은 그대로 둡니다.` : ""}
          </p>
        )}
        {step === "list" ? (
          <ul className="mt-3 min-h-0 flex-1 space-y-1 overflow-y-auto">
            {listed.rows.length === 0 ? (
              <li className="text-sm text-quiet">넣을 새 바로가기가 없습니다.</li>
            ) : (
              listed.rows.map((row) => (
                <li key={row.tool.id} className="flex items-start gap-2 rounded-lg px-1 py-1">
                  <input
                    type="checkbox"
                    className="mt-1 h-4 w-4"
                    checked={Boolean(picked[row.tool.id])}
                    onChange={(event) =>
                      setPicked((current) => ({ ...current, [row.tool.id]: event.target.checked }))
                    }
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm text-desk">{row.tool.name}</span>
                    <span className="block truncate text-[11px] text-quiet">
                      {kindLabel(row.tool.type)} · {row.note}
                      {row.tool.target ? ` · ${row.tool.target}` : ""}
                    </span>
                  </span>
                </li>
              ))
            )}
          </ul>
        ) : (
          <div className="mt-3 min-h-0 flex-1" />
        )}
        <div className="mt-4 flex flex-wrap justify-end gap-2">
          <button
            type="button"
            className="rounded-lg border border-line px-3 py-2 text-sm text-desk transition-colors duration-150 hover:bg-paper"
            onClick={() => {
              if (step === "local") {
                setStep("list");
                return;
              }
              onClose();
            }}
          >
            {step === "local" ? "뒤로" : "닫기"}
          </button>
          {step === "list" ? (
            <button
              type="button"
              className="rounded-lg bg-ink px-3 py-2 text-sm text-white transition-colors duration-150 hover:bg-ink-strong disabled:opacity-60"
              disabled={busy || !canApply}
              onClick={() => {
                if (localCount > 0) {
                  setStep("local");
                  return;
                }
                void commit();
              }}
            >
              넣기
            </button>
          ) : (
            <button
              type="button"
              className="rounded-lg bg-ink px-3 py-2 text-sm text-white transition-colors duration-150 hover:bg-ink-strong disabled:opacity-60"
              disabled={busy}
              onClick={() => {
                void commit();
              }}
            >
              넣기
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
