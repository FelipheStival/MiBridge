# MiBridge

App para macOS (Tauri 2 + React 19 + Rust) que conecta a relógios e pulseiras Xiaomi/Redmi por
Bluetooth Clássico. Os modelos compatíveis estão em `src/helpers/models.ts`; em aparelho real,
só o Redmi Watch 5 Lite foi testado.

Antes de mudar a estrutura, leia [ARCHITECTURE.md](ARCHITECTURE.md). O protocolo está em
[docs/PROTOCOLO.md](docs/PROTOCOLO.md).

## Comandos

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"   # se o cargo não for encontrado

npm test                                    # interface (Vitest)
npm run build                               # checagem de tipos + build da interface
(cd src-tauri && cargo test --lib)          # Rust; exige macOS e um `npm run build` anterior
npm run app                                 # .app de depuração
./build.sh                                  # testes + .app otimizado em dist-app/
./build.sh --docker                         # verificação em Linux (sem .app)
```

Para testar o Bluetooth, abra o `.app` (a permissão do macOS é pedida em nome dele). O app
continua vivo na barra de menus ao fechar a janela: encerre o processo `relogio-mac` antes de
abrir um build novo.

Não há linter nem formatador configurados. Siga o estilo do arquivo que estiver editando e não
reformate código que não mudou.

## Regras que não podem ser quebradas

- **Nunca confirmar ao relógio o recebimento de arquivos de atividade** (comando 8/5). Sem a
  confirmação, eles continuam disponíveis para o Mi Fitness. Mudar isso é decisão do dono do
  projeto.
- **A chave do relógio não vai para a interface.** Fica no Keychain e na memória do Rust. Só é
  salva depois que o relógio a aceita.
- **Nada de dados reais no repositório**, que é público: chaves, endereços Bluetooth, números de
  série, logs e arquivos de atividade. Nos testes use valores fictícios (`AA:BB:CC:00:12:34`).
- `src-tauri/src/protocol/` não faz entrada nem saída: bytes e tempo entram, `Output`s saem.
- O identificador `local.relogiomac` (e o nome de pacote `relogio-mac`) é antigo, mas nomeia a
  pasta de dados, a de logs e o item do Keychain. Trocá-lo faz o usuário perder tudo isso.

## Convenções

- Textos da interface em português do Brasil. Comentários em português ou inglês, como já
  estiver no arquivo; eles explicam o porquê.
- Um componente React por arquivo, na pasta da área (`components/device/`, `components/alarms/`
  etc.). O que serve a mais de uma área vai em `components/ui/` ou `components/charts/`.
- Componentes não chamam `invoke` direto: use `services/`. A orquestração fica em `hooks/`.
- Cada janela (principal e painel) tem os próprios stores. Uma mudança que as duas precisam ver
  é avisada por evento do Tauri (`relogio`, `alarmes`, `relogio-removido`).
- Todo botão tem um `title` (ou `data-tip`) quando o texto não explica o que ele faz.
- Mudança de comportamento vem com teste. Para o protocolo, use o relógio simulado de
  `protocol/session.rs`.
- Módulo Rust novo sem Tauri nem macOS: inclua em `docker/core-tests/lib.rs`. Dependência nova
  usada por esses módulos: repita em `docker/core-tests/Cargo.toml`.

## Commits

Mensagens em português no formato `tipo(escopo): resumo`. **Sem linha `Co-Authored-By`** nem
outra menção a assistentes de IA. Commit e push só quando o dono pedir.
