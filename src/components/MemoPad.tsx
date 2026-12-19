import { invoke } from "@tauri-apps/api/core";
import { MoreHorizontal } from "lucide-react";
import { useState } from "react";
import { MemoField } from "./MemoField";
import { MemoPanel } from "./home/MemoPanel";
import { useMemoStore } from "../stores/memoStore";
import { useSettingsStore } from "../stores/settingsStore";
import { dismissMemoNote, openMemoNote, openMemoWindow } from "../services/windowService";
import { EXTRA_MEMO_LIMIT, memoNotePreview, memoWindowTitle, type MemoNote } from "../types/memo";
import { isPriorSkin } from "../types/settings";

function pushDraft(text: string) {
  void invoke("set_memo_draft", { text, source: "main" }).catch(() => {
    // 브라우저 미리보기에는 이 명령이 없다.
  });
}

function MemoEditor({ prior = false }: { prior?: boolean }) {
  const text = useMemoStore((state) => state.text);
  const setText = useMemoStore((state) => state.setText);

  return (
    <MemoField
      value={text}
      rows={2}
      onEdit={setText}
      onCommit={(next) => memoActs.commit(next)}
      className={
        prior
          ? "h-14 w-full resize-none rounded-xl border border-line bg-card px-2.5 py-1.5 text-sm text-desk shadow-card outline-none transition-shadow duration-150 placeholder:text-quiet/70 focus:border-ink focus:ring-2 focus:ring-ink-soft"
          : "h-[72px] w-full resize-none rounded-xl border border-line/80 bg-card px-3 py-2 text-[12px] text-desk outline-none transition-shadow duration-150 placeholder:text-quiet/70 focus:border-ink focus:ring-2 focus:ring-ink-soft"
      }
    />
  );
}

function openSaved(note: MemoNote, index: number, large = false) {
  void openMemoNote(note, index, large).catch(() => {
    // 브라우저 미리보기에는 이 명령이 없다.
  });
}

async function addAndOpen() {
  const note = useMemoStore.getState().addNote();
  if (!note) {
    return;
  }
  await useMemoStore.getState().persist();
  const index = useMemoStore.getState().notes.findIndex((item) => item.id === note.id);
  await openMemoNote(note, Math.max(0, index));
}

async function removeSaved(id: string) {
  useMemoStore.getState().removeNote(id);
  await useMemoStore.getState().persist();
  await dismissMemoNote(id);
}

export function commitMemo(text: string) {
  useMemoStore.getState().setText(text);
  pushDraft(text);
  void useMemoStore.getState().persist();
}

/**
 * 메모 칸이 하는 일. 바탕화면에 띄운 쪽지는 직접 저장하지 않고 패널에 맡기도록 바꿔 끼운다.
 */
interface MemoActs {
  commit: (text: string) => void;
  add: () => void;
  open: (id: string) => void;
  remove: (id: string) => void;
  expand: () => void;
  hide: () => void;
}

export const memoActs: MemoActs = {
  commit: commitMemo,
  add: () => void addAndOpen(),
  open: (id: string) => {
    const notes = useMemoStore.getState().notes;
    const index = notes.findIndex((item) => item.id === id);
    if (index >= 0) {
      openSaved(notes[index], index);
    }
  },
  remove: (id: string) => void removeSaved(id),
  expand: () => void openMemoWindow(),
  hide: () => void useSettingsStore.getState().update({ memoHomeHidden: true }),
};

function HideMemoButton({ compact = false }: { compact?: boolean }) {
  return (
    <button
      type="button"
      className={
        compact
          ? "rounded-full px-2 py-0.5 text-[11px] font-medium text-quiet transition-colors duration-150 hover:bg-ink-soft"
          : "inline-flex h-8 items-center rounded-lg px-2 text-[11px] font-medium text-quiet transition-colors duration-150 hover:bg-ink-soft focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
      }
      onClick={() => memoActs.hide()}
    >
      감추기
    </button>
  );
}

function AddMemoButton({ compact = false }: { compact?: boolean }) {
  const count = useMemoStore((state) => state.notes.length);
  const full = count >= EXTRA_MEMO_LIMIT;
  return (
    <button
      type="button"
      className={
        compact
          ? "rounded-full px-2 py-0.5 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft disabled:opacity-40"
          : "inline-flex h-8 items-center rounded-lg px-2 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink disabled:opacity-40"
      }
      disabled={full}
      title={full ? "메모는 4개까지입니다" : "메모 창 추가"}
      onClick={() => memoActs.add()}
    >
      + 추가
    </button>
  );
}

function ExtraMemoList() {
  const notes = useMemoStore((state) => state.notes);
  const [open, setOpen] = useState(false);
  if (notes.length === 0) {
    return null;
  }
  return (
    <div className={`mt-1.5 flex gap-1 ${open ? "items-start" : "items-center"}`}>
      {open ? (
        <ul className="flex min-w-0 flex-1 flex-col gap-0.5">
          {notes.map((note, index) => (
            <li key={note.id} className="flex items-center gap-1">
              <button
                type="button"
                className="min-w-0 flex-1 truncate rounded-lg px-2 py-0.5 text-left text-[12px] text-desk hover:bg-ink-soft"
                onClick={() => memoActs.open(note.id)}
              >
                {memoWindowTitle(index)}
                <span className="text-quiet"> · {memoNotePreview(note.text)}</span>
              </button>
              <button
                type="button"
                className="rounded-lg px-2 py-0.5 text-[12px] text-quiet hover:bg-ink-soft"
                title="빼기"
                onClick={() => memoActs.remove(note.id)}
              >
                -
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <ul className="flex min-w-0 flex-1 items-center justify-start gap-1">
          {notes.map((note, index) => (
            <li key={note.id} className="min-w-0 shrink">
              <button
                type="button"
                className="max-w-full truncate rounded-lg px-1 py-0.5 text-left text-[12px] text-desk hover:bg-ink-soft"
                onClick={() => memoActs.open(note.id)}
              >
                {memoWindowTitle(index)}
              </button>
            </li>
          ))}
        </ul>
      )}
      <button
        type="button"
        className="icon-btn shrink-0"
        aria-label={open ? "접기" : "펼치기"}
        title={open ? "접기" : "펼치기"}
        onClick={() => setOpen((value) => !value)}
      >
        <MoreHorizontal className="h-4 w-4" aria-hidden="true" />
      </button>
    </div>
  );
}

export function MemoPad() {
  const prior = useSettingsStore((state) => isPriorSkin(state.settings.panelSkin));
  const hidden = useSettingsStore((state) => state.settings.memoHomeHidden);
  if (hidden) {
    return (
      <div
        className={
          prior
            ? "shrink-0 border-t border-line/70 bg-paper px-3 py-2"
            : "mx-auto w-full max-w-[600px] shrink-0 border-t border-line/70 bg-paper px-7 py-2"
        }
      >
        <button
          type="button"
          className="rounded-full px-2 py-0.5 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft"
          onClick={() => void useSettingsStore.getState().update({ memoHomeHidden: false })}
        >
          메모 보이기
        </button>
      </div>
    );
  }
  if (prior) {
    return (
      <section className="shrink-0 border-t border-line/70 bg-paper px-3 py-2">
        <div className="mb-1.5 flex items-center gap-1">
          <h2 className="desk-label mb-0 min-w-0 flex-1">메모</h2>
          <AddMemoButton compact />
          <button
            type="button"
            className="rounded-full px-2 py-0.5 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft"
            onClick={() => memoActs.expand()}
          >
            크게
          </button>
          <HideMemoButton compact />
        </div>
        <MemoEditor prior />
        <ExtraMemoList />
      </section>
    );
  }
  return (
    <MemoPanel
      onExpand={() => memoActs.expand()}
      extra={<AddMemoButton />}
      tail={<HideMemoButton />}
    >
      <MemoEditor />
      <ExtraMemoList />
    </MemoPanel>
  );
}
