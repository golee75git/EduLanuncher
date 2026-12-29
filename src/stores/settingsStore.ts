import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";
import { disable, enable } from "@tauri-apps/plugin-autostart";
import {
  DEFAULT_SETTINGS,
  asListColumns,
  asMemoHeight,
  asMemoWidth,
  asPanelHeight,
  asPanelSkin,
  asPanelWidth,
  asHomeJumps,
  asHomeJumpsHidden,
  asMemoHomeHidden,
  asExplorerTree,
  asHomeBands,
  asHomeBandsHidden,
  asHomeBlocksHidden,
  asHomeFloats,
  asUiFont,
  asIdList,
  type AppSettings,
  type PanelSkin,
} from "../types/settings";
import { asReferenceSites } from "../services/referenceSiteRules";
import { loadSettings, saveSettings } from "../services/storageService";
import { syncLauncherTree } from "../services/launcherTreeService";
import { registerShortcut, setLauncherPosition } from "../services/windowService";

interface SettingsState {
  settings: AppSettings;
  loaded: boolean;
  shortcutNote: string;
  hydrate: (settings: AppSettings) => void;
  update: (patch: Partial<AppSettings>) => Promise<void>;
  completeOnboarding: () => Promise<void>;
}

function paintSkin(skin: PanelSkin): void {
  const next = asPanelSkin(skin);
  document.documentElement.dataset.skin = next === "prior" ? "paper" : next;
  // 창 맨 앞에 두기의 앞에·해제 단추는 Windows에서 그리므로 스킨 이름을 알려 준다.
  if ("__TAURI_INTERNALS__" in window) {
    void invoke("set_pin_skin", { skin: next }).catch(() => undefined);
  }
}

function paintUiFont(name: string): void {
  const chosen = asUiFont(name);
  if (!chosen) {
    document.documentElement.style.removeProperty("--font-sans");
    return;
  }
  document.documentElement.style.setProperty("--font-sans", `"${chosen}", system-ui, sans-serif`);
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  settings: DEFAULT_SETTINGS,
  loaded: false,
  shortcutNote: "",
  hydrate: (settings) => {
    const next = {
      ...settings,
      panelSkin: asPanelSkin(settings.panelSkin),
      listColumns: asListColumns(settings.listColumns),
      panelWidth: asPanelWidth(settings.panelWidth),
      panelHeight: asPanelHeight(settings.panelHeight),
      memoWidth: asMemoWidth(settings.memoWidth),
      memoHeight: asMemoHeight(settings.memoHeight),
      shortcutOrder: asIdList(settings.shortcutOrder),
      computerToolOrder: asIdList(settings.computerToolOrder),
      homeJumps: asHomeJumps(settings.homeJumps),
      homeJumpsHidden: asHomeJumpsHidden(settings.homeJumpsHidden),
      memoHomeHidden: asMemoHomeHidden(settings.memoHomeHidden),
      explorerTree: asExplorerTree(settings.explorerTree),
      homeBands: asHomeBands(settings.homeBands),
      homeBandsHidden: asHomeBandsHidden(settings.homeBandsHidden),
      homeFloats: asHomeFloats(settings.homeFloats),
      homeBlocksHidden: asHomeBlocksHidden(settings.homeBlocksHidden),
      uiFont: asUiFont(settings.uiFont),
      referenceSites: asReferenceSites(settings.referenceSites),
    };
    paintSkin(next.panelSkin);
    paintUiFont(next.uiFont);
    set({ settings: next, loaded: true });
  },
  update: async (patch) => {
    if (!get().loaded) {
      const stored = await loadSettings();
      if (!get().loaded) {
        get().hydrate(stored);
      }
    }
    const settings = {
      ...get().settings,
      ...patch,
      panelSkin: asPanelSkin(patch.panelSkin ?? get().settings.panelSkin),
      listColumns: asListColumns(patch.listColumns ?? get().settings.listColumns),
      panelWidth: asPanelWidth(patch.panelWidth ?? get().settings.panelWidth),
      panelHeight: asPanelHeight(patch.panelHeight ?? get().settings.panelHeight),
      memoWidth: asMemoWidth(patch.memoWidth ?? get().settings.memoWidth),
      memoHeight: asMemoHeight(patch.memoHeight ?? get().settings.memoHeight),
      shortcutOrder: asIdList(patch.shortcutOrder ?? get().settings.shortcutOrder),
      computerToolOrder: asIdList(patch.computerToolOrder ?? get().settings.computerToolOrder),
      homeJumps: asHomeJumps(patch.homeJumps ?? get().settings.homeJumps),
      homeJumpsHidden: asHomeJumpsHidden(patch.homeJumpsHidden ?? get().settings.homeJumpsHidden),
      memoHomeHidden: asMemoHomeHidden(patch.memoHomeHidden ?? get().settings.memoHomeHidden),
      explorerTree: asExplorerTree(patch.explorerTree ?? get().settings.explorerTree),
      homeBands: asHomeBands(patch.homeBands ?? get().settings.homeBands),
      homeBandsHidden: asHomeBandsHidden(patch.homeBandsHidden ?? get().settings.homeBandsHidden),
      homeFloats: asHomeFloats(patch.homeFloats ?? get().settings.homeFloats),
      homeBlocksHidden: asHomeBlocksHidden(patch.homeBlocksHidden ?? get().settings.homeBlocksHidden),
      uiFont: asUiFont(patch.uiFont ?? get().settings.uiFont),
      referenceSites: asReferenceSites(patch.referenceSites ?? get().settings.referenceSites),
    };
    set({ settings });
    paintUiFont(settings.uiFont);
    await saveSettings(settings);
    if (patch.panelSkin) {
      paintSkin(settings.panelSkin);
    }

    if (patch.launcherPosition) {
      await setLauncherPosition(settings.launcherPosition);
    }
    if (patch.globalShortcut) {
      try {
        await registerShortcut(settings.globalShortcut);
        set({ shortcutNote: "" });
      } catch (error) {
        set({
          shortcutNote:
            error instanceof Error
              ? error.message
              : "이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.",
        });
      }
    }
    if (patch.explorerTree !== undefined) {
      syncLauncherTree();
    }
    if (patch.autoStart !== undefined) {
      try {
        if (patch.autoStart) {
          if (!import.meta.env.DEV) {
            await enable();
          }
        } else {
          await disable();
        }
      } catch {
        // Autostart plugin may be unavailable in some environments.
      }
    }
  },
  completeOnboarding: async () => {
    const settings = { ...get().settings, onboarded: true };
    set({ settings });
    await saveSettings(settings);
  },
}));

export async function hydrateSettings(): Promise<AppSettings> {
  const settings = await loadSettings();
  useSettingsStore.getState().hydrate(settings);
  try {
    await setLauncherPosition(settings.launcherPosition);
  } catch {
    // 브라우저 미리보기에는 이 명령이 없다.
  }
  if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
    try {
      await registerShortcut(settings.globalShortcut);
      useSettingsStore.setState({ shortcutNote: "" });
    } catch (error) {
      useSettingsStore.setState({
        shortcutNote:
          error instanceof Error
            ? error.message
            : "이 단축키는 쓸 수 없습니다. 수정키와 일반 키를 다시 지정하세요.",
      });
    }
  }
  try {
    if (settings.autoStart) {
      if (!import.meta.env.DEV) {
        await enable();
      }
    } else {
      await disable();
    }
  } catch {
    // Autostart is also applied from Rust setup; ignore frontend sync errors.
  }
  syncLauncherTree();
  return settings;
}
