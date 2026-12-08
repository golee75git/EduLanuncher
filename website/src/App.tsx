import { useEffect, useState } from "react";
import { SiteFooter } from "./components/SiteFooter";
import { SiteHeader } from "./components/SiteHeader";
import { pathToView } from "./config";
import { DownloadPage } from "./pages/DownloadPage";
import { IntroPage } from "./pages/IntroPage";
import { ManagePage } from "./pages/ManagePage";
import { MenuPage } from "./pages/MenuPage";
import { OpinionPage } from "./pages/OpinionPage";
import { PreviewPage } from "./pages/PreviewPage";

function isInternalPath(href: string): string | null {
  try {
    const url = new URL(href, window.location.origin);
    if (url.origin !== window.location.origin) return null;
    return url.pathname;
  } catch {
    return null;
  }
}

export default function App() {
  const [pathname, setPathname] = useState(() => window.location.pathname);
  const view = pathToView(pathname);

  useEffect(() => {
    const applyPath = (nextPath: string) => {
      setPathname(nextPath);
      window.scrollTo(0, 0);
    };

    const onPop = () => applyPath(window.location.pathname);
    const onClick = (event: MouseEvent) => {
      if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
        return;
      }
      const anchor = (event.target as Element | null)?.closest("a");
      const rawHref = anchor?.getAttribute("href") ?? "";
      if (!anchor || anchor.hasAttribute("download") || rawHref === "" || rawHref.endsWith(".txt")) return;
      const pathname = isInternalPath(rawHref);
      if (!pathname) return;
      event.preventDefault();
      if (pathname !== window.location.pathname) {
        window.history.pushState({}, "", pathname);
      }
      applyPath(pathname);
    };

    window.addEventListener("popstate", onPop);
    document.addEventListener("click", onClick);
    return () => {
      window.removeEventListener("popstate", onPop);
      document.removeEventListener("click", onClick);
    };
  }, []);

  return (
    <div className="flex min-h-screen flex-col">
      <SiteHeader view={view} />
      <main className={pathname.startsWith("/menu/guide") || pathname.startsWith("/menu/newmenu") || /^\/menu\/handbook\/TOPIC-/.test(pathname) || /^\/menu\/topic\/topic-/.test(pathname) ? "mx-auto w-full max-w-[90rem] flex-1 overflow-x-hidden px-3 py-4 sm:px-4" : "mx-auto w-full max-w-5xl flex-1 overflow-x-hidden px-4 py-10 sm:px-6"}>
        {view === "intro" ? <IntroPage /> : null}
        {view === "menu" ? <MenuPage pathname={pathname} /> : null}
        {view === "preview" ? <PreviewPage /> : null}
        {view === "download" ? <DownloadPage /> : null}
        {view === "opinion" ? <OpinionPage /> : null}
        {view === "manage" ? <ManagePage /> : null}
      </main>
      <SiteFooter />
    </div>
  );
}
