import { create } from "zustand";

/** 길잡이를 켜고 끄는 상태. 저장하지 않는다. */
interface GuideState {
  open: boolean;
  start: () => void;
  stop: () => void;
}

export const useGuideStore = create<GuideState>((set) => ({
  open: false,
  start: () => set({ open: true }),
  stop: () => set({ open: false }),
}));
