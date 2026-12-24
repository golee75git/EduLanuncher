import { create } from "zustand";
import type { GuideCourseId } from "../data/guideSteps";

/** 길잡이를 켜고 끄는 상태. 저장하지 않는다. */
interface GuideState {
  open: boolean;
  /** 사람이 없어 저절로 열린 경우. 다 돈 뒤 스스로 닫는다. */
  unattended: boolean;
  auto: boolean;
  /** '자세히 보기'로 들어가 있는 화면. 홈 안내 중이면 없다. */
  course: GuideCourseId | null;
  /** 자세히 보기를 누른 곳. 돌아오면 그다음부터 잇는다. */
  after: string | null;
  /** 처음 설치한 뒤의 안내. 홈만 돌고, 자세한 설명은 눌러야 들어간다. */
  welcome: boolean;
  /** 길잡이를 눌러 열었다. 캐릭터가 그 글자에서 돌며 나온다. */
  fromLink: boolean;
  start: (unattended?: boolean) => void;
  greet: () => void;
  /** 쉬는 AI콩을 눌러 열었다. 그 자리에서 걸어 나온다. */
  wake: () => void;
  setAuto: (auto: boolean) => void;
  enter: (course: GuideCourseId, after: string) => void;
  back: () => void;
  stop: () => void;
}

export const useGuideStore = create<GuideState>((set) => ({
  open: false,
  unattended: false,
  auto: false,
  course: null,
  after: null,
  welcome: false,
  fromLink: false,
  start: (unattended = false) => set({ open: true, unattended, fromLink: !unattended, welcome: false, auto: true, course: null, after: null }),
  greet: () => set({ open: true, unattended: false, fromLink: false, welcome: true, auto: true, course: null, after: null }),
  wake: () => set({ open: true, unattended: false, fromLink: false, welcome: false, auto: true, course: null, after: null }),
  setAuto: (auto) => set({ auto }),
  enter: (course, after) => set({ course, after }),
  back: () => set({ course: null }),
  stop: () => set({ open: false, course: null, after: null }),
}));
