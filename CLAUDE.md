# MiBridge

App para macOS (Tauri 2 + React 19 + Rust) que conecta a relógios e pulseiras Xiaomi/Redmi por
Bluetooth Clássico. Os modelos compatíveis estão em `src/helpers/models/models.helper.ts`; em aparelho real,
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
npm run db:generate                         # migração nova, depois de mudar um schema do banco
./build.sh                                  # testes + .app otimizado em dist-app/
./build.sh --docker                         # verificação em Linux (sem .app)
```

Para testar o Bluetooth, abra o `.app` (a permissão do macOS é pedida em nome dele). O app
continua vivo na barra de menus ao fechar a janela: encerre o processo `relogio-mac` antes de
abrir um build novo.

Não há linter nem formatador configurados. Siga o estilo do arquivo que estiver editando e não
reformate código que não mudou.

## Regras que não podem ser quebradas

- **O app confirma ao relógio o recebimento de cada arquivo de atividade** (comando 8/5), como
  o Gadgetbridge, e só **depois** de gravá-lo. O relógio apaga o arquivo confirmado, e o Mi
  Fitness deixa de recebê-lo: o dono do projeto decidiu assim em 01/12/2026, para o relógio
  continuar entregando os arquivos seguintes. Nunca confirmar antes de salvar. Desde 03/12/2026 a
  ordem é: o Rust entrega o arquivo à interface, **sem gravar nada em disco**; ela grava no banco
  (`db.batch`, com o original junto) e só então chama `confirm_file`
  (`helpers/save/save.helper.ts`). O Rust só aceita confirmar o que entregou naquela conexão e está
  pronto (`export::Awaiting`).
- **O app está sempre aberto** (fechar a janela só a esconde): a interface é a dona dos dados. O
  módulo do Bluetooth não lê o banco; ela lhe diz o que já tem (`remember`).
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
- Ícones vêm do Lucide (`lucide-react`), sempre por `<Icon name="…" />` (`components/ui/Icon.tsx`):
  ícone novo entra em `ICONS`. Não desenhe SVG de ícone à mão.
- Componentes não chamam `invoke` direto: use `services/`. A orquestração fica em `hooks/`.
- Serviços, repositórios e helpers seguem o padrão do vertice-app: **uma classe por arquivo**, sem funções
  exportadas soltas, e **todo método com comentário `/** … */` em bloco** (várias linhas). Fora deles, **não use
  comentário `/** … */` de uma linha** em constantes, tipos, campos ou funções: o dono acha excesso. Serviço em
  `services/<área>/<área>.service.ts`, exportando a instância (`export const watchService = new
  WatchService()`). Helper em `helpers/<área>/<nome>.helper.ts` (`export const faceFlowHelper`);
  constantes e tipos continuam exportados soltos. Repositório em
  `database/repositories/<área>/<área>.repository.ts`, reunido em `repositories` (`index.ts`). Chame sempre pela instância: o método passado solto perde o `this`.
- O Bluetooth é um plugin (`src-tauri/src/bluetooth.rs`). Comando novo dele entra no
  `generate_handler!`, em `BLUETOOTH` no `build.rs` e em um serviço como `plugin:bluetooth|nome`.
- Banco: schemas em `src/database/drizzle/schemas/` (um `*.schema.ts` por assunto, colunas em
  `snake_case`). Migração já aplicada não se edita: mude o schema e gere outra. Para gravar várias
  coisas juntas use `db.batch([...])`, nunca `db.transaction()`. Binário usa `schemas/bytes.ts`.
  Quem lê antes de gravar passa por `database/queue.ts`. Teste de banco usa o SQLite de
  `database/testing/sqlite.ts` no lugar do `databaseService`.
- Cada janela (principal e painel) tem os próprios stores. Uma mudança que as duas precisam ver
  é avisada por evento do Tauri (`relogio`, `alarmes`, `relogio-removido`).
- **Toda tela, aba, painel ou diálogo novo entra e sai com transição suave**, como o resto do app:
  entrada com `animation: enter 0.35s ease-out backwards` (aparece subindo 14px; `.screen`,
  `.panel-popover` e as abas usam isso), saída com fade (`leave`) antes de desmontar, e diálogos
  com `@starting-style`. Trocou de aba ou de tela: o conteúdo novo leva `key` próprio para a
  animação rodar de novo. Nunca troque conteúdo "de repente". A regra de
  `prefers-reduced-motion` em `styles.css` já desliga tudo; se esperar `animationend`, trate esse caso.
- **Um painel ou diálogo com abas não muda de tamanho ao trocar de aba.** O modal crescendo e
  encolhendo é feio. Dê à área das abas uma altura fixa (como `.data-pane` ou `dialog.detail.wide`),
  com rolagem para o que não couber e as ações presas embaixo. Antes de entregar, confira a altura
  em todas as abas e na janela mínima (1000×640).
- **Toda lista de cadastro que pode ficar vazia** (alarmes, notificações, mostradores etc.) mostra o
  `components/ui/EmptyState.tsx` no lugar dela, nunca um parágrafo solto: ícone, título curto
  ("Nenhum … ainda"), uma frase dizendo como preencher e, quando houver, o botão de criar em `action`.
  Vale também quando a lista não pode ser carregada (ex.: relógio não pronto). "Carregando…" não é
  estado vazio.
- Todo botão tem um `title` (ou `data-tip`) quando o texto não explica o que ele faz.
- **Arquivo com teste mora numa pasta da sua área, junto com o teste** (`hooks/alarm/useAlarmEngine.ts`
  e `useAlarmEngine.test.ts`), e os irmãos da mesma área vão junto. Não deixe teste solto na pasta
  da camada. Em `hooks/`, **todo** hook fica numa pasta de área, com ou sem teste.
- Mudança de comportamento vem com teste. Para o protocolo, use o relógio simulado de
  `protocol/testing.rs`. Conexão, queda, nova tentativa e confirmação se testam em `worker.rs`,
  com um `Host` falso; nada de Tauri nem de macOS nesse arquivo.
- Módulo Rust novo sem Tauri nem macOS: inclua em `docker/core-tests/lib.rs`. Dependência nova
  usada por esses módulos: repita em `docker/core-tests/Cargo.toml`.

## Commits

Mensagens em português no formato `tipo(escopo): resumo`. **Sem linha `Co-Authored-By`** nem
outra menção a assistentes de IA. Commit e push só quando o dono pedir.
