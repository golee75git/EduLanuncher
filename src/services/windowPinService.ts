import { invoke } from "@tauri-apps/api/core";

export type PinState = "free" | "ours" | "other";

export interface PinRow {
  id: string;
  title: string;
  app: string;
  iconImage?: string;
  state: PinState;
  areaKind?: number;
  areaIndex?: number;
}

export interface PinBoard {
  rows: PinRow[];
  /** 목록에 보이지 않는 창까지 포함해, 런처가 고정한 창이 남아 있는지. */
  holding: boolean;
}

export async function listPinWindows(): Promise<PinBoard> {
  return invoke<PinBoard>("list_pin_windows");
}

export async function setWindowPin(id: string, pinned: boolean): Promise<void> {
  await invoke("set_window_pin", { id, pinned });
}

export async function releaseWindowPins(): Promise<void> {
  await invoke("release_window_pins");
}

export async function revealPinWindow(id: string): Promise<void> {
  await invoke("reveal_pin_window", { id });
}

export async function placePinArea(id: string, kind: number, index: number): Promise<void> {
  await invoke("place_pin_area", { id, kind, index });
}

export async function placePinWords(): Promise<void> {
  await invoke("place_pin_words");
}

export async function clearPinWords(): Promise<void> {
  await invoke("clear_pin_words");
}
