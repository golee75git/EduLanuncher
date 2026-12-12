import { invoke } from "@tauri-apps/api/core";
import { useSettingsStore } from "../stores/settingsStore";
import { useToolStore } from "../stores/toolStore";

export function syncLauncherTree(): void {
  const enabled = useSettingsStore.getState().settings.explorerTree !== false;
  const targets = useToolStore
    .getState()
    .tools.filter((tool) => tool.type === "folder")
    .map((tool) => tool.target);
  void invoke("sync_launcher_tree", { enabled, targets }).catch(() => {
    // 브라우저 미리보기에는 이 명령이 없다. 탐색기 항목이 거절돼도 목록은 유지한다.
  });
}
