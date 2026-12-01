const PATHS = {
  flame: "M12 21c-4 0-6.500-2.600-6.500-6 0-4.500 4.500-6 4.500-11 3 1.500 4 4.500 3.500 7 1.200-.4 2-1.400 2.200-2.600 1.700 1.800 2.800 4.200 2.800 6.600 0 3.400-2.500 6-6.500 6Z",
  watch: "M8 7h8a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2ZM9 7l.7-4h4.6L15 7M9 17l.7 4h4.6l.7-4M18 10.5v3",
  zap: "M13 2 3 14h7l-1 8 10-12h-7l1-8Z",
  plus: "M12 5v14M5 12h14",
  help: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM9.6 9.2a2.5 2.5 0 0 1 4.9.8c0 1.7-2.5 2-2.5 3.8M12 17h.01",
  bluetooth: "M7 7l10 10-5 4V3l5 4L7 17",
  lock: "M6 11h12v10H6zM9 11V7a3 3 0 0 1 6 0v4",
  battery: "M8 6h8v15H8zM10 3h4v3",
  clock: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 7v5l3 2",
  chip: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
  sync: "M20 7v5h-5M4 17v-5h5M5.5 9a7 7 0 0 1 12-2L20 12M4 12l2.5 5a7 7 0 0 0 12-2",
  heart: "M12 20S4 15 4 9a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 6-8 11-8 11ZM4 12h5l2-3 2 6 2-3h5",
  steps: "M13 5a1.5 1.5 0 1 0 0-.01M10 21l2-6-3-3 2-5 3 3 3 1M12 15l3 2v4M11 7l-3 2-1 3",
  moon: "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z",
  air: "M3 8h11a2.5 2.5 0 1 0-2.5-2.5M3 12h15a2.5 2.5 0 1 1-2.5 2.5M3 16h8",
  alarm: "M6 8a6 6 0 0 1 12 0c0 7 3 8 3 8H3s3-1 3-8M10.3 21a1.94 1.94 0 0 0 3.4 0",
  edit: "M4 20h4L19 9a2.8 2.8 0 0 0-4-4L4 16ZM13.5 6.5l4 4",
  trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
  back: "M15 5l-7 7 7 7",
  chevron: "M6 9l6 6 6-6",
  check: "M5 12.5l4.5 4.5L19 7.5",
  // três quartos de um círculo no centro exato, para girar sem balançar
  spinner: "M12 4a8 8 0 1 1-8 8",
  arrowUp: "M12 19V5M5 12l7-7 7 7",
  arrowDown: "M12 5v14M19 12l-7 7-7-7",
  target: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18ZM12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z",
};

export type IconName = keyof typeof PATHS;

export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
