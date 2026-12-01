import { useState } from "react";

/** The picked item of a list that is newest first; the newest until another is picked. */
export function useSelectedItem<T>(items: T[], key: (item: T) => number) {
  const [picked, setPicked] = useState<number>();
  const item = items.find((i) => key(i) === picked) ?? items[0];
  return { item, select: setPicked };
}
