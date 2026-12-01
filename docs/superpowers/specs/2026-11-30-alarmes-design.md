# Alarmes de métricas — design

## Intenção e porquê

Deixar o usuário configurar alarmes por métrica medida pelo relógio (ex.: Batimentos acima de 100), receber notificações nativas do macOS quando a condição for atingida, rever o histórico de disparos no app, e ter um indicador disso na barra de status. O app hoje já dispara notificação nativa para bateria baixa; a ideia é generalizar isso para qualquer métrica.

## Objetivos

- Um ícone de alarme ao lado do "Criar mostrador" (pincel), no sidebar.
- Regras de alarme por métrica: métrica + operador (acima/abaixo) + valor limite + intervalo de re-notificação.
- Rodapé do sidebar com item "Notificações" que abre o histórico de alarmes disparados.
- Ícone da barra de status do macOS refletindo alarme não lido.
- Regras e histórico persistidos (sobrevivem ao restart).

## Não-objetivos

- Alarmes agendados por horário (relógio/alarme de despertador).
- Enviar comandos ao relógio (vibrar, tocar) — só notificação no Mac.
- Regras por aparelho: o app usa um relógio ativo por vez; as regras são globais.

## Restrições

- Ícone de barra de menu no macOS não tem "badge" com número. A solução é trocar a imagem do ícone (variante com ponto vermelho) e usar `set_icon_as_template(false)` para o ponto ficar colorido.
- Os alarmes precisam ser avaliados no Rust, não no webview, para dispararem com a janela fechada (o app continua vivo na barra de menu).
- A notificação nativa é feita pelo `tauri_plugin_notification`, já configurado.

## Abordagens consideradas

1. **Avaliação no Rust (escolhida).** Espelha o padrão existente de bateria baixa (`tray.rs` → notificação). Única fonte de verdade, funciona com janela fechada. Regras persistidas em JSON na pasta de dados.
2. **Avaliação no frontend (webview).** Mais simples de ligar à UI, mas as notificações dependem do webview vivo; com a janela fechada não há garantia, e duplica o caminho que já existe no Rust. Descartada.
3. **Serviço/cron em background separado.** Overkill para um alarme por limiar.

Persistência: JSON em `app_data_dir` (consistente com os arquivos `atividade/`). Keychain é para segredos; localStorage vive no webview e não é acessível ao Rust.

Ícone de status: trocar para uma variante colorida `tray-alert.png` com ponto vermelho (`set_icon` + `set_icon_as_template(false)`). Alternativas (`set_title`, só mudar menu) não satisfazem "o ícone mostra o alerta".

## Como fica

### Backend (Rust)

- Novo módulo `alarms.rs` com estado gerenciado `Alarms { rules, history, unread, last_fired }`, carregado de `alarmes.json`.
- `Rule { id, metric, op, threshold, interval_minutes, enabled }`; `metric` ∈ Batimentos, SpO2, Estresse, Passos, Calorias, Sono, Bateria; `op` ∈ acima/abaixo.
- Extração da métrica a partir de `UiEvent`: `Stats.heart_rate` (Batimentos ao vivo), `Day.{spo2_avg, stress_avg, steps, calories, heart_avg}` (SpO2/Estresse/Passos/Calorias/Batimentos diários), `Sleep.total` (Sono), `Battery.level` (Bateria).
- Avaliação: dispara quando a condição é verdadeira e `now - last_fired >= interval`. Ignora leituras nulas/zero (ex.: bpm 0). Cooldown por regra.
- Dispara notificação nativa, grava no histórico, incrementa `unread`, emite `UiEvent::Alarm` ao webview e avisa a tray para trocar o ícone.
- Comandos: `list_alarms`, `save_alarm`, `delete_alarm`, `alarm_history`, `clear_alarms`.
- Tray: ícone com ponto vermelho quando `unread > 0`.

### Frontend (React/TS)

- Tipos em `types/alarm.ts`; store `alarmStore.ts` (zustand) com `rules`, `history`, `unread`.
- Ícone de alarme (`Icon name="alarm"`) ao lado do pincel em cada linha de aparelho; abre o editor de regras (dialog).
- Editor: lista regras + formulário (métrica, acima/abaixo, valor com unidade, intervalo em minutos) + ativar/desativar/apagar.
- Rodapé do sidebar: botão "Notificações" com badge de não-lidas; abre o histórico (lista de disparos com horário) e zera `unread`.
- Hook para ouvir o evento `Alarm` e sincronizar o store; carga inicial das regras/histórico ao montar.

### Métricas e unidades

| Métrica | Fonte | Unidade do limiar |
|---|---|---|
| Batimentos | `Stats.heart_rate` / `Day.heart_avg` | bpm |
| SpO2 | `Day.spo2_avg` | % |
| Estresse | `Day.stress_avg` | (escala do relógio) |
| Passos | `Day.steps` | passos |
| Calorias | `Day.calories` | kcal |
| Sono | `Sleep.total` | minutos |
| Bateria | `Battery.level` | % |

## O que fica a cargo do builder

- Detalhe exato do layout do dialog e do footer (seguindo o estilo visual já existente).
- Geração do `tray-alert.png` (cópia do `tray.png` + ponto vermelho; ImageMagick se disponível, senão script).
- Escolha dos textos/ícones dos alertas.
