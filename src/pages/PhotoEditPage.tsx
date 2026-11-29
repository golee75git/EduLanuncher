import { ArrowLeft, Redo2, Undo2 } from "lucide-react";
import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { PreviewFrameRim } from "../components/PreviewFrameRim";
import { holdPrivacyDrop } from "../services/privacyDropGate";
import {
  armPreviewFrame,
  cornerZoom,
  edgeZoom,
  endPreviewFrame,
  growLauncherForPhoto,
  type PreviewCorner,
} from "../services/previewFrame";
import { loadPrivacyShot, writePrivacyFile, type PrivacyShot } from "../services/privacyMaskService";
import {
  clampLongEdge,
  clampTargetKb,
  cropFromDrag,
  editFileName,
  emptyEdit,
  makeEdited,
  nextTurns,
  paintCropShade,
  paintTurned,
  resultSize,
  turnedSize,
  type EditState,
  type OutFormat,
  type SizeMode,
} from "../services/photoEditService";
import type { GrantedFile } from "../services/dropSiteService";
import { pickOpenFiles, pickSaveFile } from "../services/savePick";

interface PhotoEditPageProps {
  title: string;
  onBack: () => void;
  startFile?: GrantedFile;
}

const PREVIEW_W = 480;
const PREVIEW_H = 280;

export function PhotoEditPage({ title, onBack, startFile }: PhotoEditPageProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const frameRef = useRef<HTMLDivElement>(null);
  const edgeDrag = useRef<{ y: number; zoom: number; height: number } | null>(null);
  const cornerDrag = useRef<{
    x: number;
    y: number;
    zoom: number;
    width: number;
    height: number;
    corner: PreviewCorner;
    lane: number;
  } | null>(null);
  const shotRef = useRef<PrivacyShot | null>(null);
  const openRef = useRef<(file: GrantedFile) => void>(() => {});
  const dragRef = useRef<{ x: number; y: number } | null>(null);
  const [shot, setShot] = useState<PrivacyShot | null>(null);
  const [zoom, setZoom] = useState(1);
  const [edit, setEdit] = useState<EditState>(emptyEdit("jpeg"));
  const [sourceName, setSourceName] = useState("");
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const [pastCount, setPastCount] = useState(0);
  const [futureCount, setFutureCount] = useState(0);
  const editRef = useRef<EditState>(edit);
  const pastRef = useRef<FrameLook[]>([]);
  const futureRef = useRef<FrameLook[]>([]);
  const dragLook = useRef<FrameLook | null>(null);
  const undoRef = useRef<() => void>(() => {});
  const redoRef = useRef<() => void>(() => {});

  shotRef.current = shot;
  editRef.current = edit;

  useEffect(() => holdPrivacyDrop((file) => openRef.current(file)), []);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable)) {
        return;
      }
      const key = event.key.toLowerCase();
      if (!(event.ctrlKey || event.metaKey)) {
        return;
      }
      if (key === "z" && !event.shiftKey) {
        event.preventDefault();
        undoRef.current();
      } else if (key === "y" || (key === "z" && event.shiftKey)) {
        event.preventDefault();
        redoRef.current();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    if (startFile) {
      openRef.current(startFile);
    }
  }, [startFile]);

  useEffect(() => {
    return () => endPreviewFrame();
  }, []);

  useEffect(() => {
    return () => {
      const current = shotRef.current;
      if (current) {
        URL.revokeObjectURL(current.url);
      }
    };
  }, []);

  const previewH = PREVIEW_H;
  const turned = shot ? turnedSize(shot.width, shot.height, edit.turns) : null;
  const fitted = turned ? fitBox(turned.width, turned.height, PREVIEW_W, previewH) : null;

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || !shot || !fitted) {
      return;
    }
    const ratio = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.max(1, Math.round(fitted.width * ratio));
    canvas.height = Math.max(1, Math.round(fitted.height * ratio));
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      return;
    }
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    paintTurned(ctx, shot.image, edit.turns, canvas.width, canvas.height);
    paintCropShade(ctx, canvas.width, canvas.height, edit.crop);
  }, [shot, edit.turns, edit.crop, fitted?.width, fitted?.height]);

  const openPicture = async (file: GrantedFile) => {
    setBusy(true);
    setMessage("");
    try {
      const next = await loadPrivacyShot(file.id);
      const previous = shotRef.current;
      if (previous && previous.url !== next.url) {
        URL.revokeObjectURL(previous.url);
      }
      shotRef.current = next;
      setShot(next);
      setSourceName(file.name);
      const fresh = emptyEdit(next.mime === "image/png" ? "png" : "jpeg");
      editRef.current = fresh;
      setEdit(fresh);
      pastRef.current = [];
      futureRef.current = [];
      setPastCount(0);
      setFutureCount(0);
      setZoom(1);
      endPreviewFrame();
    } catch (error) {
      setMessage(asMessage(error, "사진을 열지 못했습니다."));
    } finally {
      setBusy(false);
    }
  };
  openRef.current = (file) => {
    void openPicture(file);
  };

  const pickPicture = async () => {
    try {
      const files = await pickOpenFiles("picture");
      const file = files[0];
      if (file) {
        await openPicture(file);
      }
    } catch (error) {
      setMessage(asMessage(error, "사진을 열지 못했습니다."));
    }
  };

  const unitPoint = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    return {
      x: Math.min(1, Math.max(0, (event.clientX - rect.left) / (rect.width || 1))),
      y: Math.min(1, Math.max(0, (event.clientY - rect.top) / (rect.height || 1))),
    };
  };

  const rememberFrame = (before: FrameLook) => {
    pastRef.current = [...pastRef.current, before].slice(-40);
    futureRef.current = [];
    setPastCount(pastRef.current.length);
    setFutureCount(0);
  };

  const applyFrame = (look: FrameLook) => {
    const next = putFrame(editRef.current, look);
    editRef.current = next;
    setEdit(next);
  };

  const undoEdit = () => {
    const previous = pastRef.current[pastRef.current.length - 1];
    if (!previous) {
      return;
    }
    pastRef.current = pastRef.current.slice(0, -1);
    futureRef.current = [...futureRef.current, takeFrame(editRef.current)];
    setPastCount(pastRef.current.length);
    setFutureCount(futureRef.current.length);
    applyFrame(previous);
  };

  const redoEdit = () => {
    const nextLook = futureRef.current[futureRef.current.length - 1];
    if (!nextLook) {
      return;
    }
    futureRef.current = futureRef.current.slice(0, -1);
    pastRef.current = [...pastRef.current, takeFrame(editRef.current)].slice(-40);
    setPastCount(pastRef.current.length);
    setFutureCount(futureRef.current.length);
    applyFrame(nextLook);
  };
  undoRef.current = undoEdit;
  redoRef.current = redoEdit;

  const onPointerDown = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    if (!shot) {
      return;
    }
    dragLook.current = takeFrame(editRef.current);
    dragRef.current = unitPoint(event);
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const start = dragRef.current;
    if (!start) {
      return;
    }
    const now = unitPoint(event);
    setEdit((prev) => {
      const next = { ...prev, crop: cropFromDrag(start.x, start.y, now.x, now.y) };
      editRef.current = next;
      return next;
    });
  };

  const onPointerUp = () => {
    const started = dragLook.current;
    dragLook.current = null;
    dragRef.current = null;
    if (!started) {
      return;
    }
    const now = takeFrame(editRef.current);
    if (sameFrame(started, now)) {
      return;
    }
    rememberFrame(started);
  };

  const turn = (step: 1 | -1) => {
    // 돌리면 자를 칸의 기준이 달라지므로 자르기는 풀어 둔다.
    const prev = editRef.current;
    const next = { ...prev, turns: nextTurns(prev.turns, step), crop: null };
    const before = takeFrame(prev);
    if (sameFrame(before, takeFrame(next))) {
      return;
    }
    rememberFrame(before);
    editRef.current = next;
    setEdit(next);
  };

  const clearCrop = () => {
    const prev = editRef.current;
    if (!prev.crop) {
      return;
    }
    rememberFrame(takeFrame(prev));
    const next = { ...prev, crop: null };
    editRef.current = next;
    setEdit(next);
  };

  const setMode = (sizeMode: SizeMode) => {
    setEdit((prev) => {
      const next = { ...prev, sizeMode, format: sizeMode === "kb" ? "jpeg" : prev.format } as EditState;
      editRef.current = next;
      return next;
    });
  };

  const setFormat = (format: OutFormat) => {
    setEdit((prev) => {
      const next = { ...prev, format, sizeMode: format === "png" && prev.sizeMode === "kb" ? "keep" : prev.sizeMode } as EditState;
      editRef.current = next;
      return next;
    });
  };

  const save = async () => {
    const current = shotRef.current;
    if (!current) {
      setMessage("사진을 먼저 넣으세요.");
      return;
    }
    setBusy(true);
    setMessage("");
    try {
      const picked = await pickSaveFile("picture", editFileName(sourceName, edit.format), edit.format);
      if (!picked) {
        return;
      }
      const result = await makeEdited(current, edit);
      await writePrivacyFile(current.readId, picked.id, result.blob);
      setMessage(
        `새 파일로 저장했습니다. ${result.width}×${result.height}, ${formatKb(result.blob.size)}. 원본 사진은 그대로입니다.${
          result.note ? ` ${result.note}` : ""
        }`,
      );
    } catch (error) {
      setMessage(asMessage(error, "저장하지 못했습니다."));
    } finally {
      setBusy(false);
    }
  };

  const onEdgeDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    const canvas = canvasRef.current;
    if (!canvas || !shotRef.current) {
      return;
    }
    const rect = canvas.getBoundingClientRect();
    edgeDrag.current = { y: event.clientY, zoom, height: rect.height };
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onEdgeMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = edgeDrag.current;
    if (!drag) {
      return;
    }
    setZoom(edgeZoom(drag.zoom, drag.height, drag.y, event.clientY));
  };

  const onEdgeUp = () => {
    edgeDrag.current = null;
  };

  const onCornerDown = (corner: PreviewCorner, event: ReactPointerEvent<HTMLDivElement>) => {
    const canvas = canvasRef.current;
    const frame = frameRef.current;
    if (!canvas || !frame || !shotRef.current) {
      return;
    }
    const rect = canvas.getBoundingClientRect();
    cornerDrag.current = {
      x: event.clientX,
      y: event.clientY,
      zoom,
      width: rect.width,
      height: rect.height,
      corner,
      lane: frame.clientWidth,
    };
    armPreviewFrame(frame);
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onCornerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = cornerDrag.current;
    const frame = frameRef.current;
    if (!drag || !frame) {
      return;
    }
    const nextZoom = cornerZoom(drag.zoom, drag.width, drag.height, drag.corner, drag.x, drag.y, event.clientX, event.clientY);
    setZoom(nextZoom);
    const scale = nextZoom / Math.max(0.25, drag.zoom);
    growLauncherForPhoto(drag.width * scale, drag.height * scale, drag.lane);
  };

  const onCornerUp = () => {
    cornerDrag.current = null;
  };

  const after = shot ? resultSize(shot, edit) : null;

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button type="button" className="icon-btn" onClick={onBack} aria-label="뒤로">
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{title || "사진 다듬기"}</h1>
      </header>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
          <p className="text-xs leading-5 text-quiet">
            사진을 돌리고, 필요한 부분만 자르고, 크기나 용량을 맞춥니다. 원본은 바꾸지 않고 새 파일로 저장합니다. 새
            파일에는 위치·카메라 정보가 들어가지 않습니다.
          </p>
        <button type="button" className="btn-primary" onClick={() => void pickPicture()} disabled={busy}>
          사진 선택
        </button>
        {shot && fitted ? (
          <PreviewFrameRim
            frameRef={frameRef}
            onEdgeDown={onEdgeDown}
            onEdgeMove={onEdgeMove}
            onEdgeUp={onEdgeUp}
            onCornerDown={onCornerDown}
            onCornerMove={onCornerMove}
            onCornerUp={onCornerUp}
          >
            <canvas
              ref={canvasRef}
              className="mx-auto block max-w-none cursor-crosshair touch-none"
              style={{ width: fitted.width * zoom, height: fitted.height * zoom }}
              aria-label="사진 미리보기. 끌어서 남길 부분을 고릅니다."
              onPointerDown={onPointerDown}
              onPointerMove={onPointerMove}
              onPointerUp={onPointerUp}
              onPointerCancel={onPointerUp}
            />
          </PreviewFrameRim>
        ) : (
          <div className="flex min-h-36 flex-col items-center justify-center gap-2 rounded-lg border border-dashed border-line bg-card px-4 py-6 text-center">
            <p className="text-sm text-desk">사진을 여기에 끌어 놓으세요</p>
            <p className="text-xs text-quiet">PNG, JPEG</p>
          </div>
        )}
        <div className="grid shrink-0 grid-cols-2 gap-2">
          <button type="button" className="btn-secondary flex h-9 items-center justify-center gap-1 px-1 text-xs" onClick={undoEdit} disabled={pastCount === 0 || busy}>
            <Undo2 className="h-4 w-4" aria-hidden="true" />
            실행 취소
          </button>
          <button type="button" className="btn-secondary flex h-9 items-center justify-center gap-1 px-1 text-xs" onClick={redoEdit} disabled={futureCount === 0 || busy}>
            <Redo2 className="h-4 w-4" aria-hidden="true" />
            다시 실행
          </button>
        </div>
        <div className="contents">
        <div className="grid grid-cols-3 gap-2">
          <button type="button" className="btn-secondary h-9 px-1 text-xs" onClick={() => turn(-1)} disabled={!shot || busy}>
            왼쪽으로 돌리기
          </button>
          <button type="button" className="btn-secondary h-9 px-1 text-xs" onClick={() => turn(1)} disabled={!shot || busy}>
            오른쪽으로 돌리기
          </button>
          <button
            type="button"
            className="btn-secondary h-9 px-1 text-xs"
            onClick={clearCrop}
            disabled={!shot || busy || !edit.crop}
          >
            자르기 풀기
          </button>
        </div>
        <p className="text-xs text-quiet">미리보기를 끌어서 남길 부분을 고르세요. 고르지 않으면 전체를 씁니다.</p>
        <div className="space-y-1 text-sm text-desk">
          <p>크기</p>
          <label className="flex items-center gap-2">
            <input type="radio" name="edit-size" checked={edit.sizeMode === "keep"} onChange={() => setMode("keep")} />
            그대로
          </label>
          <label className="flex items-center gap-2">
            <input type="radio" name="edit-size" checked={edit.sizeMode === "long"} onChange={() => setMode("long")} />
            긴 변을 정해서 줄이기
          </label>
          {edit.sizeMode === "long" ? (
            <label className="flex items-center gap-2 pl-6 text-xs">
              긴 변
              <input
                className="field-input h-8 w-24"
                type="number"
                min={16}
                max={8000}
                value={edit.longEdge}
                onChange={(event) =>
                  setEdit((prev) => {
                    const next = { ...prev, longEdge: clampLongEdge(Number(event.target.value)) };
                    editRef.current = next;
                    return next;
                  })
                }
              />
              픽셀 (키우지는 않습니다)
            </label>
          ) : null}
          <label className="flex items-center gap-2">
            <input type="radio" name="edit-size" checked={edit.sizeMode === "kb"} onChange={() => setMode("kb")} />
            목표 용량에 맞추기 (JPEG)
          </label>
          {edit.sizeMode === "kb" ? (
            <label className="flex items-center gap-2 pl-6 text-xs">
              최대
              <input
                className="field-input h-8 w-24"
                type="number"
                min={20}
                max={20000}
                value={edit.targetKb}
                onChange={(event) =>
                  setEdit((prev) => {
                    const next = { ...prev, targetKb: clampTargetKb(Number(event.target.value)) };
                    editRef.current = next;
                    return next;
                  })
                }
              />
              KB
            </label>
          ) : null}
        </div>
        <div className="space-y-1 text-sm text-desk">
          <p>저장 형식</p>
          <div className="grid grid-cols-2 gap-2">
            <button
              type="button"
              className={edit.format === "jpeg" ? "btn-primary h-9 text-xs" : "btn-secondary h-9 text-xs"}
              aria-pressed={edit.format === "jpeg"}
              onClick={() => setFormat("jpeg")}
            >
              JPEG (용량 작음)
            </button>
            <button
              type="button"
              className={edit.format === "png" ? "btn-primary h-9 text-xs" : "btn-secondary h-9 text-xs"}
              aria-pressed={edit.format === "png"}
              onClick={() => setFormat("png")}
              disabled={edit.sizeMode === "kb"}
            >
              PNG (원본 화질)
            </button>
          </div>
        </div>
        {shot && after ? (
          <p className="text-xs text-quiet">
            {shot.width}×{shot.height} → {after.width}×{after.height}
            {edit.sizeMode === "kb" ? " (용량에 맞추며 더 줄 수 있음)" : ""}
          </p>
        ) : null}
        <button type="button" className="btn-primary" onClick={() => void save()} disabled={busy || !shot}>
          {busy ? "처리 중..." : "새 파일로 저장"}
        </button>
        {message ? <p className="text-sm leading-6 text-desk">{message}</p> : null}
        </div>
      </div>
    </div>
  );
}

type FrameLook = { turns: EditState["turns"]; crop: EditState["crop"] };

function takeFrame(state: EditState): FrameLook {
  return { turns: state.turns, crop: state.crop ? { ...state.crop } : null };
}

function putFrame(state: EditState, look: FrameLook): EditState {
  return { ...state, turns: look.turns, crop: look.crop ? { ...look.crop } : null };
}

function sameFrame(a: FrameLook, b: FrameLook): boolean {
  if (a.turns !== b.turns) {
    return false;
  }
  if (!a.crop || !b.crop) {
    return !a.crop && !b.crop;
  }
  return a.crop.x === b.crop.x && a.crop.y === b.crop.y && a.crop.w === b.crop.w && a.crop.h === b.crop.h;
}

function fitBox(width: number, height: number, maxWidth: number, maxHeight: number): { width: number; height: number } {
  const ratio = Math.min(maxWidth / width, maxHeight / height, 1);
  return {
    width: Math.max(1, Math.round(width * ratio)),
    height: Math.max(1, Math.round(height * ratio)),
  };
}

function formatKb(bytes: number): string {
  if (bytes >= 1024 * 1024) {
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }
  return `${Math.max(1, Math.round(bytes / 1024))} KB`;
}

function asMessage(error: unknown, fallback: string): string {
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }
  if (typeof error === "string" && error.trim()) {
    return error;
  }
  return fallback;
}
