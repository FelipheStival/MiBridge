export const dayDate = (day: { timestamp: number }) => new Date(day.timestamp * 1000).toLocaleDateString("pt-BR");

/** "30/11 às 18:24" */
export const moment = (seconds: number) =>
  `${new Date(seconds * 1000).toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" })} às ${clock(seconds)}`;

export const duration = (minutes: number) => `${Math.floor(minutes / 60)}h${String(minutes % 60).padStart(2, "0")}`;

export const clock = (seconds: number) =>
  new Date(seconds * 1000).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
