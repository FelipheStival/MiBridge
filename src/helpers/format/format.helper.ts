export class FormatHelper {
  /**
   * A data do dia, em português.
   */
  dayDate(day: { timestamp: number }) {
    return new Date(day.timestamp * 1000).toLocaleDateString("pt-BR");
  }

  /**
   * "30/11 às 18:24"
   */
  moment(seconds: number) {
    return `${new Date(seconds * 1000).toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" })} às ${this.clock(seconds)}`;
  }

  /**
   * Minutos como "7h05".
   */
  duration(minutes: number) {
    return `${Math.floor(minutes / 60)}h${String(minutes % 60).padStart(2, "0")}`;
  }

  /**
   * A hora e os minutos.
   */
  clock(seconds: number) {
    return new Date(seconds * 1000).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  }
}

export const formatHelper = new FormatHelper();
