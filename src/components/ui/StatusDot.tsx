export function StatusDot({ on, busy }: { on: boolean; busy?: boolean }) {
  return <span className={on ? "dot on" : busy ? "dot busy" : "dot"} />;
}
