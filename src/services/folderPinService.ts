import { invoke } from "@tauri-apps/api/core";
import type { ToolItem } from "../types/tool";
import { useToolStore } from "../stores/toolStore";

let chain: Promise<void> = Promise.resolve();

function folderKey(target: string): string {
  return target.trim().replace(/[\\/]+$/, "").toLocaleLowerCase();
}

function listed(target: string): boolean {
  const key = folderKey(target);
  if (!key) {
    return false;
  }
  return useToolStore.getState().tools.some((tool) => tool.type === "folder" && folderKey(tool.target) === key);
}

function enqueue(target: string, keep: boolean): void {
  const path = target.trim();
  if (!path) {
    return;
  }
  chain = chain.then(async () => {
    if (listed(path) !== keep) {
      return;
    }
    const command = keep ? "place_save_folder" : "take_save_folder";
    await invoke(command, { target: path }).catch(() => {
      // 브라우저 미리보기에는 이 명령이 없다. 빠른 액세스가 거절해도 목록은 유지한다.
    });
  });
}

export function placeSaveFolders(tools: ToolItem[]): void {
  const seen = new Set<string>();
  for (const tool of tools) {
    if (tool.type !== "folder") {
      continue;
    }
    const key = folderKey(tool.target);
    if (!key || seen.has(key)) {
      continue;
    }
    seen.add(key);
    enqueue(tool.target, true);
  }
}

export function placeSaveFolder(tool: Pick<ToolItem, "type" | "target">): void {
  if (tool.type === "folder") {
    enqueue(tool.target, true);
  }
}

export function takeSaveFolder(target: string): void {
  enqueue(target, false);
}
