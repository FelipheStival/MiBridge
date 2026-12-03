import { useEffect, useRef, useState } from "react";
import { createScene } from "./scene";

export function Watch3D({ bpm }: { bpm?: number }) {
  const container = useRef<HTMLDivElement>(null);
  const latest = useRef(bpm);
  latest.current = bpm;
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    try {
      return createScene(container.current!, () => latest.current);
    } catch (error) {
      console.error(error);
      setFailed(true);
    }
  }, []);

  return (
    <div ref={container} className="watch3d" role="img" aria-label="Relógio em 3D; arraste para girar">
      {failed && <p className="muted">Não foi possível desenhar o relógio em 3D.</p>}
    </div>
  );
}
