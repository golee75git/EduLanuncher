import { invoke } from "@tauri-apps/api/core";

export async function openPictureLook(title: string, canvas: HTMLCanvasElement | null): Promise<void> {
  if (!canvas || canvas.width < 1 || canvas.height < 1) {
    throw new Error("보여줄 미리보기가 없습니다.");
  }
  const png = canvas.toDataURL("image/png");
  if (!png.startsWith("data:image/png;base64,") || png.length > 4_000_000) {
    throw new Error("미리보기가 너무 커서 크게 보기를 열지 못했습니다.");
  }
  await invoke("open_picture_look", { title, png });
}
