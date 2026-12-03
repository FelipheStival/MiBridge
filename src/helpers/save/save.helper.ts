export type Saved =
  | { status: "confirmed" }
  | { status: "not-saved"; error: unknown }
  | { status: "not-confirmed"; error: unknown };

export class SaveHelper {
  /**
   * A ordem que não pode ser invertida: gravar e, só se deu certo, confirmar.
   */
  async saveThenConfirm(save: () => Promise<unknown>, confirm: () => Promise<unknown>): Promise<Saved> {
    try {
      await save();
    } catch (error) {
      return { status: "not-saved", error };
    }
    try {
      await confirm();
    } catch (error) {
      return { status: "not-confirmed", error };
    }
    return { status: "confirmed" };
  }

  /**
   * Uma tarefa de cada vez, na ordem em que foram pedidas; uma falha não trava as seguintes.
   */
  serialQueue() {
    let last: Promise<unknown> = Promise.resolve();
    return <T>(task: () => Promise<T>): Promise<T> => {
      const next = last.then(task, task);
      last = next;
      return next;
    };
  }
}

export const saveHelper = new SaveHelper();
