# Arquitetura

O MiBridge tem uma interface em React dentro de um app Tauri. Quase toda a lógica (Bluetooth,
protocolo, alarmes, arquivos) está no Rust, que continua rodando com as janelas fechadas.

```
┌──────────── janelas (webview) ─────────────┐
│ main (App)              popover (Popover)  │  React + Zustand, um estado por janela
└──────┬─────────────────────────▲───────────┘
       │ invoke (comandos)       │ eventos: relogio, alarmes, relogio-removido
┌──────▼─────────────────────────┴───────────┐
│ lib.rs   comandos + thread Worker          │
│   ├─ protocol/   sessão, sem I/O           │
│   ├─ alarms.rs   regras e notificações     │
│   ├─ tray.rs, summary.rs   barra de menus  │
│   ├─ xiaomi.rs   busca da chave na conta   │
│   └─ data.rs     exclusão dos dados        │
└──────┬─────────────────────────────────────┘
       │ bt.rs (FFI)
┌──────▼──────────┐
│ native/bt.m     │  IOBluetooth (RFCOMM/SPP), na thread principal
└──────┬──────────┘
       ▼
    relógio
```

## Pastas

| Caminho | Conteúdo |
|---|---|
| `src/components/` | Componentes por área: `home`, `setup`, `sidebar`, `device`, `details`, `alarms`, `popover`, `watch3d` |
| `src/components/ui/` | Peças genéricas: diálogos, seletor, ícones, estado vazio, erro, contador |
| `src/components/charts/` | Gráficos e grades de valores |
| `src/hooks/` | Orquestração: liga serviços, stores e navegação |
| `src/services/` | Único ponto que fala com o Rust (`invoke` e `listen`) |
| `src/stores/` | Estado (Zustand) |
| `src/helpers/` | Funções puras |
| `src/types/` | Tipos compartilhados, incluindo os eventos do Rust |
| `src-tauri/src/` | Rust (ver abaixo) |
| `src-tauri/native/` | Ponte em Objective-C para o IOBluetooth |
| `src-tauri/proto/` | Arquivos `.proto` do Gadgetbridge, compilados no build |
| `docker/core-tests/` | Roda no Linux os testes dos módulos portáveis |

## Rust

- **`lib.rs`**: monta o app, registra os comandos e roda o `Worker`, uma thread que é a única dona
  da conexão. Comandos e eventos do Bluetooth viram `Msg` numa fila; a cada 250 ms ela também
  chama `tick` para tratar prazos. Todo `UiEvent` passa por `Worker::emit`, que alimenta a barra
  de menus, os alarmes e as janelas.
- **`protocol/`**: portado do Gadgetbridge.
  - `packet.rs`: enquadramento SPP V1 e V2.
  - `crypto.rs`: derivação de chaves, AES-CCM e AES-CTR.
  - `session.rs`: máquina de estados (versão, sessão, autenticação, pedidos, reenvio).
  - `activity.rs`: fila e remontagem dos arquivos de atividade, com CRC.
  - `daily.rs`, `sleep.rs`, `manual.rs`: leitores de resumo diário, sono e SpO2 avulso.
- **`bt.rs`** e **`native/bt.m`**: cada conexão tem um número; retornos atrasados de uma conexão
  anterior são ignorados.
- **`alarms.rs`**: avalia cada leitura contra as regras, respeita o intervalo de cada uma,
  notifica pelo macOS e guarda até 200 disparos. Roda no Rust para funcionar com a janela
  fechada. Leituras relidas do disco não disparam.
- **`tray.rs`**, **`summary.rs`**, **`popover.rs`**: ícone, menu e painel da barra de menus, e o
  aviso de bateria baixa. `summary.rs` é estado puro.
- **`xiaomi.rs`**: login na página da Xiaomi para obter a chave. Só abre links HTTPS da Xiaomi.

## Interface

`main.tsx` escolhe a janela pelo endereço: `index.html#popover` é o painel, o resto é o app.
Em cada uma, `useWatchEvents`, `useSavedWatchSync` e `useAlarms` ligam os stores aos eventos.

| Store | Guarda |
|---|---|
| `watchStore` | Estado da conexão e leituras do relógio |
| `connectionStore` | Modelo, relógio escolhido, chave digitada, relógio salvo |
| `alarmStore` | Regras, histórico e não-lidas |
| `uiStore` | Tela atual e passo do assistente |
| `xiaomiStore` | Andamento do login |

Não há roteador: `uiStore.screen` escolhe entre início, assistente e painel.

## Uma sincronização, do começo ao fim

1. A interface chama `connect`; o Rust resolve a chave (digitada, vinda da conta ou do Keychain).
2. `bt.m` abre o canal RFCOMM; o `Worker` cria uma `Session`.
3. A sessão pede a versão do protocolo (V1 ou V2) e autentica com a chave.
4. Autenticado: o app salva a chave, mostra o histórico em disco e pede informações do aparelho,
   bateria, dados em tempo real e a lista de arquivos de atividade.
5. Os arquivos são pedidos um por vez, até 3 tentativas cada: primeiro os que ainda não estão no
   Mac (o resumo mais recente, a última noite, o último SpO2 e os demais), depois os já salvos.
   O resumo mais recente volta a contar como faltante após 10 minutos. Cada arquivo é conferido
   por CRC, salvo e enviado à interface. Como o relógio às vezes entrega só o primeiro, cada
   reconexão traz algo novo.
6. Se faltar a última noite ou um SpO2, a conexão do **Sincronizar** entra em modo de busca:
   os batimentos ao vivo ficam desligados, o app recebe um arquivo, desconecta e tenta de novo
   30 segundos depois. Cada dado é pedido em no máximo 3 conexões; falhas de conexão são
   repetidas até 3 vezes seguidas (`protocol/collect.rs`). No fim, fica conectado, liga os
   batimentos e avisa o que não conseguiu.

## Dados no Mac

| O quê | Onde |
|---|---|
| Chave, endereço e nome do relógio | Keychain, serviço `local.relogiomac` |
| Arquivos de atividade | `~/Library/Application Support/local.relogiomac/atividade/` |
| Alarmes e histórico | `~/Library/Application Support/local.relogiomac/alarmes.json` |
| Logs de sessão | `~/Library/Logs/local.relogiomac/` |

**Desconectar** (na janela, no painel ou no menu) apaga os logs de sessão e os arquivos de
atividade com mais de 7 dias, que também deixam de ser baixados. Reconexões automáticas, quedas
e sair do app não apagam nada.

**Remover** um relógio apaga a chave, os arquivos de atividade, os logs e o histórico de
notificações. As regras de alarme ficam.

## Decisões

- **Sem confirmação de arquivos ao relógio**, ao contrário do padrão do Gadgetbridge, para que o
  Mi Fitness continue recebendo os dados.
- **Protocolo sem I/O**, testado com um relógio simulado, sem aparelho.
- **IOBluetooth em Objective-C**, porque o Bluetooth Clássico não está no CoreBluetooth.
- **Build do `.app` só no macOS**; o Docker cobre o que é portável.

## Limitações conhecidas

- Depois do primeiro arquivo, o relógio pode ficar de 50 s a alguns minutos sem responder. A
  causa não foi confirmada; uma suspeita é a falta da confirmação de recebimento.
- O histórico não é separado por relógio, e o app guarda um relógio por vez.
- Fora do modo de busca não há reconexão automática: reconectar logo após fechar a conexão já deixou o canal sem
  conseguir enviar, e a escrita seguinte travou o app inteiro (`writeAsync` na thread
  principal, em `native/bt.m`). Por isso o modo de busca fica 30 segundos desconectado entre as
  tentativas, e ao reconectar à mão convém esperar alguns segundos.
- Detalhe por horário, treinos, trajeto por GPS e reconexão após uma queda não existem.
