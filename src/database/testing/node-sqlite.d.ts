// só o que os testes usam, para não puxar os tipos do Node inteiro para a interface
declare module "node:sqlite" {
  export class StatementSync {
    all(...params: unknown[]): unknown[];
    setReturnArrays(enabled: boolean): void;
  }
  export class DatabaseSync {
    constructor(path: string);
    exec(sql: string): void;
    prepare(sql: string): StatementSync;
  }
}
