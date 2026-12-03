import { useEffect, useState } from "react";

export function useNow(interval = 30_000) {
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), interval);
    return () => clearInterval(timer);
  }, [interval]);
  // data can arrive between ticks
  return Math.max(now, Date.now());
}
