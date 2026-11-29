import type { PrivacyShot } from "./privacyMaskService";

/** 이 PC에 설치된 Windows 글꼴. 글꼴 파일은 앱에 넣지 않는다. OFL 글꼴이 아니다. */
export const CAPTION_FONT = '"Segoe UI Variable", "Segoe UI", "Malgun Gothic", sans-serif';

const LETTER_LIMIT = 200;
const LINE_LIMIT = 8;
export const NOTE_CAP = 12;
const SCALE_MIN = 0.02;
const SCALE_MAX = 0.12;
const HEX = /^#[0-9a-f]{6}$/;

export interface CaptionMark {
  letters: string;
  ink: string;
  plate: string;
  plateOn: boolean;
  x: number;
  y: number;
  scale: number;
}

export interface CaptionBox {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface CaptionSheet {
  notes: CaptionMark[];
  pick: number;
}

export function emptyCaption(): CaptionMark {
  return {
    letters: "",
    ink: "#1f2a2e",
    plate: "#ffffff",
    plateOn: true,
    x: 0.04,
    y: 0.72,
    scale: 0.05,
  };
}

export function emptySheet(): CaptionSheet {
  return { notes: [], pick: -1 };
}

export function copyCaptionSheet(sheet: CaptionSheet): CaptionSheet {
  return { pick: sheet.pick, notes: sheet.notes.map((note) => ({ ...note })) };
}

export function sameCaptionNotes(a: CaptionSheet, b: CaptionSheet): boolean {
  if (a.notes.length !== b.notes.length) {
    return false;
  }
  return a.notes.every((note, index) => {
    const other = b.notes[index];
    return (
      note.letters === other.letters &&
      note.x === other.x &&
      note.y === other.y &&
      note.ink === other.ink &&
      note.plate === other.plate &&
      note.plateOn === other.plateOn &&
      note.scale === other.scale
    );
  });
}

export function hasCaptionText(sheet: CaptionSheet): boolean {
  return sheet.notes.some((note) => clipLetters(note.letters).trim().length > 0);
}

export function patchPicked(sheet: CaptionSheet, patch: Partial<CaptionMark>): CaptionSheet {
  const note = sheet.notes[sheet.pick];
  if (!note) {
    return sheet;
  }
  const notes = sheet.notes.slice();
  notes[sheet.pick] = { ...note, ...patch };
  return { notes, pick: sheet.pick };
}

export function addCaptionNote(sheet: CaptionSheet, x: number, y: number): CaptionSheet | null {
  const notes = sheet.notes.filter((note) => clipLetters(note.letters).trim());
  if (notes.length >= NOTE_CAP) {
    return null;
  }
  const seed = sheet.notes[sheet.pick];
  const note: CaptionMark = seed
    ? { ...emptyCaption(), ink: seed.ink, plate: seed.plate, plateOn: seed.plateOn, scale: seed.scale, letters: "", x: clampUnit(x), y: clampUnit(y) }
    : { ...emptyCaption(), x: clampUnit(x), y: clampUnit(y) };
  notes.push(note);
  return { notes, pick: notes.length - 1 };
}

export function pickCaption(sheet: CaptionSheet, index: number): CaptionSheet {
  const notes: CaptionMark[] = [];
  let pick = 0;
  sheet.notes.forEach((note, noteIndex) => {
    if (noteIndex !== index && !clipLetters(note.letters).trim()) {
      return;
    }
    if (noteIndex === index) {
      pick = notes.length;
    }
    notes.push(note);
  });
  return { notes, pick };
}

export function shiftCaption(sheet: CaptionSheet, index: number, x: number, y: number): CaptionSheet {
  const note = sheet.notes[index];
  if (!note) {
    return sheet;
  }
  const notes = sheet.notes.slice();
  notes[index] = { ...note, x: clampUnit(x), y: clampUnit(y) };
  return { notes, pick: index };
}

export function hitCaption(boxes: CaptionBox[], x: number, y: number): number {
  for (let index = boxes.length - 1; index >= 0; index -= 1) {
    const box = boxes[index];
    if (x >= box.left && x <= box.left + box.width && y >= box.top && y <= box.top + box.height) {
      return index;
    }
  }
  return -1;
}

export function hexColor(value: string, fallback: string): string {
  const text = value.trim().toLowerCase();
  return HEX.test(text) ? text : fallback;
}

export function clipLetters(value: string): string {
  const clean = value.replace(/\r\n/g, "\n").replace(/\r/g, "\n").slice(0, LETTER_LIMIT);
  const lines = clean.split("\n");
  if (lines.length <= LINE_LIMIT) {
    return clean;
  }
  return lines.slice(0, LINE_LIMIT).join("\n");
}

export function clampScale(value: number): number {
  if (!Number.isFinite(value)) {
    return 0.05;
  }
  return Math.min(SCALE_MAX, Math.max(SCALE_MIN, value));
}

export function clampUnit(value: number): number {
  if (!Number.isFinite(value)) {
    return 0;
  }
  return Math.min(1, Math.max(0, value));
}

export function captionFileName(sourceName: string): string {
  const base = sourceName.split(/[/\\]/).pop()?.trim() || "사진";
  const dot = base.lastIndexOf(".");
  const stem = (dot > 0 ? base.slice(0, dot) : base).replace(/[<>:"/\\|?*\u0000-\u001f]/g, "").trim() || "사진";
  return `${stem.slice(0, 80)}_글자.png`;
}

export function captionFontPx(viewWidth: number, scale: number): number {
  const width = Math.max(1, viewWidth);
  return Math.max(8, Math.round(width * clampScale(scale)));
}

export function captionBox(viewWidth: number, viewHeight: number, mark: CaptionMark, lineWidths: number[]): CaptionBox {
  const font = captionFontPx(viewWidth, mark.scale);
  const pad = Math.round(font * 0.35);
  const lineHeight = Math.round(font * 1.35);
  const textWidth = lineWidths.reduce((max, width) => Math.max(max, width), 0);
  const width = Math.max(pad * 2 + 1, textWidth + pad * 2);
  const height = Math.max(lineHeight, lineWidths.length * lineHeight) + pad * 2;
  const maxLeft = Math.max(0, viewWidth - width);
  const maxTop = Math.max(0, viewHeight - height);
  return {
    left: Math.min(Math.max(0, clampUnit(mark.x) * viewWidth), maxLeft),
    top: Math.min(Math.max(0, clampUnit(mark.y) * viewHeight), maxTop),
    width,
    height,
  };
}

function noteLines(mark: CaptionMark): string[] {
  const clipped = clipLetters(mark.letters);
  if (!clipped.trim()) {
    return [];
  }
  return clipped.split("\n").slice(0, LINE_LIMIT);
}

function layNote(ctx: CanvasRenderingContext2D, viewWidth: number, viewHeight: number, mark: CaptionMark): { box: CaptionBox; pad: number; lineHeight: number; lines: string[] } {
  const lines = noteLines(mark);
  const font = captionFontPx(viewWidth, mark.scale);
  ctx.font = `${font}px ${CAPTION_FONT}`;
  ctx.textBaseline = "top";
  ctx.textAlign = "left";
  const widths = lines.length > 0 ? lines.map((line) => ctx.measureText(line).width) : [font * 3];
  return {
    box: captionBox(viewWidth, viewHeight, mark, widths),
    pad: Math.round(font * 0.35),
    lineHeight: Math.round(font * 1.35),
    lines,
  };
}

function drawNote(ctx: CanvasRenderingContext2D, viewWidth: number, viewHeight: number, mark: CaptionMark, showText: boolean): CaptionBox {
  const laid = layNote(ctx, viewWidth, viewHeight, mark);
  if (!showText || laid.lines.length === 0) {
    return laid.box;
  }
  if (mark.plateOn) {
    ctx.fillStyle = hexColor(mark.plate, "#ffffff");
    ctx.fillRect(laid.box.left, laid.box.top, laid.box.width, laid.box.height);
  }
  ctx.save();
  ctx.beginPath();
  ctx.rect(0, 0, viewWidth, viewHeight);
  ctx.clip();
  ctx.fillStyle = hexColor(mark.ink, "#1f2a2e");
  laid.lines.forEach((line, index) => {
    ctx.fillText(line, laid.box.left + laid.pad, laid.box.top + laid.pad + index * laid.lineHeight);
  });
  ctx.restore();
  return laid.box;
}

export function paintNotes(
  ctx: CanvasRenderingContext2D,
  image: CanvasImageSource,
  viewWidth: number,
  viewHeight: number,
  sheet: CaptionSheet,
  hidePick: boolean,
): CaptionBox[] {
  ctx.save();
  ctx.clearRect(0, 0, viewWidth, viewHeight);
  ctx.drawImage(image, 0, 0, viewWidth, viewHeight);
  const boxes = sheet.notes.map((note, index) => drawNote(ctx, viewWidth, viewHeight, note, !(hidePick && index === sheet.pick)));
  ctx.restore();
  return boxes;
}

export async function captionPng(shot: PrivacyShot, sheet: CaptionSheet): Promise<Blob> {
  const canvas = document.createElement("canvas");
  canvas.width = shot.width;
  canvas.height = shot.height;
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    throw new Error("그림을 그리지 못했습니다.");
  }
  try {
    paintNotes(ctx, shot.image, shot.width, shot.height, sheet, false);
    return await canvasToBlob(canvas);
  } finally {
    canvas.width = 0;
    canvas.height = 0;
  }
}

function canvasToBlob(canvas: HTMLCanvasElement): Promise<Blob> {
  return new Promise((resolve, reject) => {
    canvas.toBlob((blob) => {
      if (!blob) {
        reject(new Error("그림을 만들지 못했습니다."));
        return;
      }
      resolve(blob);
    }, "image/png");
  });
}
