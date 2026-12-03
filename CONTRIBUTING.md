# Como contribuir

## Preparar o ambiente

macOS, Node.js (o Docker e o desenvolvimento usam a versão 26), Xcode Command Line Tools e Rust:

```sh
xcode-select --install
brew install rustup && rustup default stable
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
npm install
npm run tauri dev
```

Mudou um schema do banco (`src/database/drizzle/schemas/`)? Gere a migração com
`npm run db:generate`; migração já aplicada não se edita.

A tela pode ser desenvolvida sem relógio. Para o Bluetooth, gere e abra o `.app`.

## Build

| Comando | Resultado |
|---|---|
| `./build.sh` | Testes e `dist-app/MiBridge.app` otimizado |
| `./build.sh --debug` | O mesmo, em modo de depuração |
| `./build.sh --dmg` | O app e o instalador `.dmg`, sem caminhos locais no binário |
| `./build.sh --sem-testes` | Só compila |
| `./build.sh --docker` | Em um container Linux: testes da interface e dos módulos portáveis do Rust, e a interface em `dist-docker/dist` |

O Docker **não gera o `.app`**: ele precisa do SDK da Apple, que só existe no macOS. O app é
assinado localmente (ad hoc) e não é notarizado; em outro Mac, o macOS vai bloquear a primeira
abertura.

## Antes de abrir um pull request

1. Rode `./build.sh` no macOS.
2. Escreva testes para o que mudou.
3. Confira que não há chave, endereço Bluetooth, número de série ou log no que você vai enviar.
4. Use mensagens no formato `tipo(escopo): resumo`, em português.

As regras do projeto estão em [CLAUDE.md](CLAUDE.md) e valem para pessoas também.

## Licença

Contribuições são distribuídas sob a AGPL-3.0-or-later.
