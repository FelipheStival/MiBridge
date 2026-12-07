# Arquitetura

O MiBridge é um app Tauri com a interface em React. A divisão é:

- **React (interface):** orquestra e é o **único dono dos dados**. Grava no banco o que o relógio
  entrega, manda confirmar, lê o histórico, guarda os mostradores e avalia os alarmes.
- **Rust:** o que depende do sistema. Bluetooth (um plugin), protocolo, execução do SQL que a
  interface manda, montagem do mostrador e barra de menus. Não guarda dados do relógio em disco.

O app está sempre aberto: fechar a janela só a esconde, e a interface continua rodando.

```
┌──────────────────────── janelas (webview) ────────────────────────┐
│ main (App)                                    popover (Popover)   │
│                                                                   │
│ components/ ─► hooks/ ─► stores/            um estado por janela  │
│                  │                                                │
│                  ├─► database/repositories/  (Drizzle)            │
│                  └─► services/               (invoke e listen)    │
└──────────┬──────────────────────────────────▲─────────────────────┘
           │ comandos                         │ eventos: relogio, activity-file,
           │                                  │ alarmes, historico, relogio-removido
┌──────────▼──────────────────────────────────┴─────────────────────┐
│ lib.rs          banco (database.rs), mostrador (face/), pastas    │
│                 antigas (export.rs), barra de menus               │
│ bluetooth.rs    plugin "bluetooth": comandos, Keychain, sistema   │
│   ├─ worker.rs  a conexão (thread), testável sem macOS            │
│   ├─ protocol/  sessão, sem I/O                                   │
│   ├─ data.rs    o que pedir de novo ao relógio                    │
│   └─ xiaomi.rs  busca da chave na conta                           │
└──────────┬────────────────────────────────────────────────────────┘
           │ bt.rs (FFI)
┌──────────▼──────┐
│ native/bt.m     │  IOBluetooth (RFCOMM/SPP), na thread principal
└──────────┬──────┘
           ▼
        relógio
```

## O caminho dos dados

```
relógio ─► Worker ─► evento activity-file ─► useDatabase ─► ActivityRepository (uma transação)
                                                                   │ gravou?
                          confirm_file ◄───────────────────────────┘ sim: o relógio pode apagar
                                                                     não: o arquivo fica nele

abrir o app ─► useHistory ─► HistoryRepository.loadHistory ─► watchStore ─► tela
            └► useDatabase ─► HistoryRepository.loadKnown ─► remember (o módulo guarda na memória)

mostrador ─► editor ─► build_watchface (Rust monta o .bin) ─► FaceRepository
          └► enviar: FaceRepository.faceBin ─► install_watchface
```

Batimentos ao vivo e bateria vão direto do evento `relogio` para a tela e não são gravados.

## Pastas

| Caminho | Conteúdo |
|---|---|
| `src/components/` | Componentes por área: `transfer`, `home`, `setup`, `sidebar`, `device` (mostradores em `device/faces/`), `details`, `alarms`, `popover`, `watchface` (editor), `watch3d` |
| `src/components/ui/`, `src/components/charts/` | Peças genéricas (diálogos, seletor, ícones, estado vazio) e gráficos |
| `src/hooks/` | Orquestração: liga serviços, repositórios, stores e navegação. Por área: `alarm`, `transfer`, `database`, `face`, `ui`, `watch`, `xiaomi` |
| `src/services/` | Único ponto que fala com o Rust. Uma classe por área (`<área>/<área>.service.ts`): `alarm`, `database`, `export`, `faces`, `files`, `history`, `watch`, `xiaomi` |
| `src/database/` | `drizzle/` (conexão, schemas, migrações), `repositories/<área>/` (classes, reunidas em `repositories`), `queue.ts` (uma gravação por vez) e `testing/` (SQLite de verdade para os testes) |
| `src/stores/` | Estado (Zustand): `alarm/`, `watch/`, e `connectionStore`, `uiStore`, `xiaomiStore` |
| `src/helpers/` | Lógica pura, sem React nem Tauri. Uma classe por arquivo, em pastas por área (`<área>/<nome>.helper.ts`), ao lado do teste |
| `src/enums/` | Enums do treino: o esporte gravado (`WorkoutType`, os 160 códigos do relógio) e a categoria do arquivo (`WorkoutCategory`, o subtipo do id) |
| `src/types/` | Tipos compartilhados, incluindo os eventos do Rust |
| `src-tauri/src/` | Rust (ver abaixo) |
| `src-tauri/native/` | Ponte em Objective-C para o IOBluetooth |
| `src-tauri/proto/` | Arquivos `.proto` do Gadgetbridge, compilados no build |
| `docker/core-tests/` | Roda no Linux os testes dos módulos portáveis |

**Organização do código.** Arquivo com teste mora numa pasta da área, ao lado do teste; em
`hooks/`, todo hook fica numa pasta de área. Serviços, repositórios e helpers são classes, uma por arquivo,
com os métodos documentados em bloco `/** … */`, e se usam pela instância (`watchService`,
`repositories.activity`).

## Banco

`mibridge.db` (SQLite), definido em TypeScript com Drizzle (`database/drizzle/schemas/`). As
migrações são geradas por `npm run db:generate` e aplicadas ao abrir
(`database/drizzle/migrate/migrate.ts`). Para gravar várias coisas de uma vez, `db.batch([...])`.

| Tabela | Guarda |
|---|---|
| `watches` | O relógio cadastrado (a chave **não** fica aqui) |
| `activity_files` | Os arquivos originais recebidos do relógio |
| `daily_summaries` | Resumo de cada dia |
| `sleep_nights`, `sleep_stages` | Noites e as fases de cada uma |
| `workouts` | Treinos: detalhes e resumo |
| `spo2_readings` | Medições de SpO2 |
| `watch_faces` | Mostradores desenhados no app |

## Rust

- **`lib.rs`**: monta o app e registra o que não é do Bluetooth (`db_query`, `db_batch`,
  `build_watchface`, importação das pastas antigas, barra de menus).
- **`bluetooth.rs`**: o módulo nativo, um plugin do Tauri (`plugin:bluetooth|…`) usado em
  JavaScript por `watchService` e `xiaomiService`. Comando novo entra também em `BLUETOOTH` no
  `build.rs`, que gera a permissão (`services/watch/bluetooth.test.ts` confere). Roda o `Worker`
  numa thread e lhe dá o sistema de verdade (`MacHost`).
- **`worker.rs`**: a única dona da conexão. Não conhece o Tauri nem o macOS: tudo o que sai passa
  pelo trait `Host`, e os testes usam um relógio simulado (`protocol/testing.rs`). Comandos e eventos do Bluetooth viram `Msg` numa fila;
  a cada 250 ms ela também chama `tick` para tratar prazos. Todo `UiEvent` passa por
  `Worker::emit`, que alimenta a barra de menus e as janelas.
- **`data.rs`**: o que pedir de novo ao relógio, a partir do que a interface contou
  (`data::Known`, só na memória); exclusão de logs e pastas antigas.
- **`database.rs`**: executa o SQL que a interface manda numa conexão única. Um lote é uma
  transação; `BEGIN` solto e `ATTACH` são recusados. O `tauri-plugin-sql` não serviu: usa várias
  conexões e não tem transação.
- **`export.rs`**: interpreta um arquivo do relógio para a interface (`describe`), controla o que
  pode ser confirmado (`Awaiting`) e lê as pastas de versões anteriores.
- **`protocol/`**: portado do Gadgetbridge.
  - `packet.rs`: enquadramento SPP V1 e V2.
  - `crypto.rs`: derivação de chaves, AES-CCM e AES-CTR.
  - `session.rs`: máquina de estados (versão, sessão, autenticação, pedidos, reenvio).
  - `activity.rs`: fila e remontagem dos arquivos de atividade, com CRC.
  - `upload.rs`: envio de um mostrador (`.bin`) ao relógio, em passos puros (pedido 4/4, pedido de
    upload 22/0, partes numeradas no canal de dados, confirmação 4/5). A `Session` o roteia e só o
    deixa começar com o relógio autenticado e a busca de sono/SpO2 terminada.
  - `daily.rs`, `sleep.rs`, `manual.rs`, `workout.rs`: leitores de resumo diário, sono, SpO2
    avulso e detalhes e resumo de treino (só o treino livre: batimentos de cada segundo e, no resumo, duração,
    calorias e o código do esporte). O relógio
    às vezes manda a noite antes de calcular as fases (só resumos parciais, sem estágios):
    `sleep::is_unfinished` reconhece esse arquivo e `sleep::pending` lê, do cabeçalho, a hora de
    dormir e de acordar.
- **`bt.rs`** e **`native/bt.m`**: cada conexão tem um número; retornos atrasados de uma conexão
  anterior são ignorados.
- **`tray.rs`**, **`summary.rs`**, **`popover.rs`**: ícone, menu e painel da barra de menus, e o
  aviso de bateria baixa. `summary.rs` é estado puro.
- **`xiaomi.rs`**: login na página da Xiaomi para obter a chave. Só abre links HTTPS da Xiaomi.

## Interface

`main.tsx` escolhe a janela pelo endereço: `index.html#popover` é o painel, o resto é o app. Nas
duas, `useWatchEvents`, `useSavedWatchSync`, `useHistory` e `useAlarms` ligam os stores aos eventos
e ao banco. Só a janela principal usa `useDatabase` (grava o que chega e confirma ao relógio).

| Store | Guarda |
|---|---|
| `watchStore` | Estado da conexão e leituras do relógio |
| `connectionStore` | Modelo, relógio escolhido, chave digitada, relógio salvo |
| `alarmStore` | Regras, histórico e não-lidas |
| `uiStore` | Tela atual e passo do assistente |
| `xiaomiStore` | Andamento do login |

Não há roteador: `uiStore.screen` escolhe entre início, assistente e painel.

## Backup e exportação

Tudo na interface (`hooks/transfer/useDataTransfer.ts`), pela `databaseQueue`:

- **Backup:** `BackupRepository.read` monta um JSON (`types/backup.ts`, versão 1, binários em
  base64) e os alarmes entram junto. **Tabela ou coluna nova precisa entrar aqui**, senão fica fora
  do backup. A coluna `watch_faces.design`, hoje sem uso, não vai.
- **Restauração:** `backupHelper.parse` confere o arquivo inteiro antes de qualquer gravação;
  `BackupRepository.restore` junta pelas mesmas regras de um arquivo do relógio
  (`ActivityRepository.mergeData`). Não é uma transação única: se parar no meio, restaurar de novo
  completa. Depois, a interface avisa as janelas e o módulo (`remember`).
- **CSV:** `helpers/export/csv.helper.ts`, a partir da mesma leitura do backup.

Os arquivos vão para Downloads com nome `MiBridge-…`, o único padrão que a permissão libera.

## Alarmes

Rodam na interface, só na **janela principal** (`hooks/alarm/useAlarmEngine.ts`): a segunda janela
avaliando repetiria cada aviso. Cada leitura do evento `relogio` é avaliada contra as regras
(`helpers/alarm/alarm.helper.ts`); o histórico vem do banco e não passa pelo evento. O disparo
vai para o histórico (`stores/alarm/alarmStore.ts`), para `alarmes.json` (plugin de arquivos) e para
o aviso do macOS (plugin de notificação). O Rust só acende o ponto vermelho do ícone
(`set_tray_alert`). A janela principal tem `backgroundThrottling: "disabled"` para o macOS não
adormecer a webview escondida; se ela for suspensa, os alarmes param.

## Uma sincronização, do começo ao fim

0. Ao abrir e a cada mudança no banco, a interface chama `remember`: os arquivos que já tem, se há
   SpO2 e o resumo da barra de menus. O **Sincronizar** do menu usa o que estiver na memória.
1. A interface chama `connect`; o Rust resolve a chave (digitada, vinda da conta ou do Keychain).
2. `bt.m` abre o canal RFCOMM; o `Worker` cria uma `Session`.
3. A sessão pede a versão do protocolo (V1 ou V2) e autentica com a chave.
4. Autenticado: o app salva a chave, a interface relê o histórico do banco e o app pede informações do aparelho,
   bateria, dados em tempo real e a lista de arquivos de atividade.
5. Os arquivos são pedidos um por vez, até 3 tentativas cada: primeiro os que ainda não estão no
   banco (o resumo mais recente, a última noite, o último SpO2 e os demais), depois os que já temos.
   O resumo mais recente volta a contar como faltante após 10 minutos. Cada arquivo é conferido
   por CRC e entregue à interface. Como o relógio às vezes entrega só o primeiro, cada
   reconexão traz algo novo.
   Uma noite que o relógio ainda não fechou não conta como "já temos" por 24 horas (`data.rs`):
   ela é pedida de novo depois de 10 minutos, e a busca mira a noite anterior (a última
   completa). A interface mostra a noite pendente com "calculando" (`sleepPending`).
6. Se faltar a última noite ou um SpO2, a conexão do **Sincronizar** entra em modo de busca. Os
   batimentos ao vivo ligam logo na autenticação e seguem durante a busca. A cada arquivo
   recebido, a conexão espera até 3 minutos pelo próximo; se nada chegar, desconecta e tenta de
   novo 30 segundos depois. Cada dado é pedido em no máximo 3 conexões; falhas de conexão são
   repetidas até 3 vezes seguidas (`protocol/collect.rs`). No fim, fica conectado e avisa o
   que não conseguiu.

## Confirmação e espera

Cada arquivo de atividade é confirmado ao relógio (comando 8/5), como faz o Gadgetbridge, mas só
depois de gravado: o Rust emite `activity-file` sem escrever nada em disco; a interface grava no
banco numa transação (o original junto) e chama `confirm_file` (`Worker::confirm_file`). Se a interface não
responder, o arquivo continua no relógio. A webview precisa estar carregada para haver confirmação. O relógio apaga o que foi confirmado, então o Mi Fitness não o recebe.
Uma noite que o relógio ainda não fechou **não é confirmada** (`safe_to_acknowledge`): ela fica
lá para ser pedida de novo.
Na busca de sono e SpO2, a conexão continua aberta até 3 minutos esperando o próximo arquivo
(`Session::set_stay_after_file`), em vez de desconectar a cada um. O log da sessão diz, em cada
arquivo recebido, quantos segundos depois de conectar ele chegou.

## Dados no Mac

| O quê | Onde |
|---|---|
| Chave, endereço e nome do relógio | Keychain, serviço `local.relogiomac` |
| Alarmes e histórico | `~/Library/Application Support/local.relogiomac/alarmes.json` (gravado pela interface) |
| Banco SQLite (arquivos originais do relógio, o que se leu deles e os mostradores desenhados) | `~/Library/Application Support/local.relogiomac/mibridge.db` |
| Logs de sessão | `~/Library/Logs/local.relogiomac/` |

O que versões anteriores guardavam em `atividade/` e `mostradores/` vai para o banco ao abrir; as
pastas são renomeadas para `….importado-…`, não apagadas.

**Desconectar** (na janela, no painel ou no menu) apaga os logs de sessão. O histórico no banco
nunca é apagado sozinho, só por **Remover**: o relógio já apagou o que foi confirmado. Arquivos com
mais de 7 dias não são baixados. Reconexões automáticas, quedas e sair do app não apagam nada.

**Erro ao desenhar.** `components/ui/ErrorBoundary.tsx` envolve a tela, a barra lateral e o painel.
Sem ele um erro desmontaria o app inteiro, e com ele os hooks que gravam os arquivos e disparam os
alarmes.

**Remover** um relógio apaga a chave, os registros de atividade (e as pastas antigas), os logs e o
histórico de notificações. As regras de alarme e os mostradores desenhados ficam.

## Decisões

- **Confirmar os arquivos ao relógio** (8/5) depois de gravá-los no banco, como o Gadgetbridge. Custo: o
  Mi Fitness deixa de receber o que o MiBridge baixou.
- **A interface é a dona dos dados** (o app está sempre aberto). Custo: sem a webview rodando,
  nada é gravado nem confirmado.
- **Bluetooth como plugin dentro do próprio app**, não como pacote separado.
- **Comandos de SQL próprios** em vez do `tauri-plugin-sql`, para haver transação.
- **Protocolo sem I/O**, testado com um relógio simulado, sem aparelho.
- **IOBluetooth em Objective-C**, porque o Bluetooth Clássico não está no CoreBluetooth.
- **Build do `.app` só no macOS**; o Docker cobre o que é portável.

## Limitações conhecidas

- Depois do primeiro arquivo, o relógio pode ficar de 50 s a alguns minutos sem responder. A
  causa não foi confirmada; a confirmação de recebimento e a espera na mesma conexão são a
  tentativa atual de resolver, ainda sem teste com o relógio.
- O app guarda um relógio por vez; no banco os dados já são separados por relógio, os mostradores
  não.
- As regras de juntar arquivos do mesmo dia, noite ou treino existem em dois lugares
  (`watchStore.ts`, para a tela, e `activity.repository.ts`, para o banco) e precisam concordar.
- Falta confirmar em uso que a webview continua rodando com a janela escondida por horas, e quando
  o app abre em segundo plano.
- Com a memória do relógio cheia, o envio de um mostrador falha na escrita
  (`Falha ao enviar dados (0xe00002e7)`) e a conexão cai. Durante um envio, o app troca essa
  mensagem por uma que sugere apagar um mostrador; o código continua no log.
- Alarmes e notificações continuam em `alarmes.json`, fora do banco.
- Fora do modo de busca não há reconexão automática: reconectar logo após fechar a conexão já deixou o canal sem
  conseguir enviar, e a escrita seguinte travou o app inteiro (`writeAsync` na thread
  principal, em `native/bt.m`). Por isso o modo de busca fica 30 segundos desconectado entre as
  tentativas, e ao reconectar à mão convém esperar alguns segundos.
- Detalhe por horário, outros esportes além do treino livre, distância dos treinos, trajeto por
  GPS e reconexão após uma queda não existem.

## Criação de mostradores (`src-tauri/src/face/`)

Módulo puro (sem E/S nem Tauri), também listado em `docker/core-tests/lib.rs`.

- `ezip.rs`: codifica e decodifica as imagens EZIP do `.bin` (paleta de até 255 cores e RGB565 com
  alfa) e as fontes (tipo 3: N glifos do mesmo tamanho).
- `compose.rs`: `build(&Spec)` monta o `.bin` do zero (fundo, elementos de hora, minuto, mês, dia,
  dia da semana e imagens fixas). O comando `build_watchface` o expõe à interface.

Na interface, `components/watchface/` é o editor (`FaceStudio`);
`helpers/face/faceDesign.helper.ts` guarda o modelo e `helpers/face/faceRender.helper.ts` desenha os glifos.
`useFaceSaver` monta o pedido, chama `build_watchface` e grava o resultado no banco;
`useSavedFaces` lista, exclui e envia (`install_watchface`).
Só o Redmi Watch 5 Lite tem o botão ativo (`modelsHelper.supportsFaces`).
