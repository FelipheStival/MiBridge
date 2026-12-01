/** Contador de não-lidas; some quando é zero. */
export function CountBadge({ count }: { count: number }) {
  return count > 0 ? <span className="count">{count}</span> : null;
}
