import { useEffect, useState } from "react";

export function usePictureFrame(): { width: number; height: number } {
  const [box, setBox] = useState(readPictureFrame);
  useEffect(() => {
    const apply = () => setBox(readPictureFrame());
    apply();
    window.addEventListener("resize", apply);
    return () => window.removeEventListener("resize", apply);
  }, []);
  return box;
}

function readPictureFrame(): { width: number; height: number } {
  const width = Math.round(Math.min(1400, Math.max(420, window.innerWidth - 32)));
  const height = Math.round(Math.min(1000, Math.max(280, Math.floor(window.innerHeight * 0.62))));
  return { width, height };
}
