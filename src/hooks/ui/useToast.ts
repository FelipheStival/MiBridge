import { useEffect, useRef, useState } from "react";

export function useToast(duration = 2800) {
  const [message, setMessage] = useState<string | null>(null);
  const timer = useRef<number>(0);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  const show = (text: string) => {
    window.clearTimeout(timer.current);
    setMessage(text);
    timer.current = window.setTimeout(() => setMessage(null), duration);
  };
  return { message, show };
}
