import { useEffect, useRef } from "react";
import { createPulse } from "./pulse";

/** A layer behind the page content; it stays out of the sidebar. */
export function PulseWaves() {
  const container = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    try {
      return createPulse(container.current!, () => document.querySelector(".watch3d"));
    } catch (error) {
      // decoration only: the app works without WebGL
      console.error(error);
    }
  }, []);

  return <div ref={container} className="pulse" aria-hidden />;
}
