<h1 align="center">MiBridge</h1>

<p align="center"><b>Seu relógio Xiaomi / Redmi no Mac.</b><br>
Sono, batimentos, passos, SpO2, treinos e mostradores customizados por Bluetooth.</p>

<p align="center">
  <a href="https://github.com/FelipheStival/MiBridge/releases/latest"><img src="https://img.shields.io/github/v/release/FelipheStival/MiBridge" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon-black?logo=apple" alt="macOS, Apple Silicon">
  <img src="https://img.shields.io/badge/Tauri%202-React%2019%20%2B%20Rust-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2, React 19, Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Português</b></p>

<p align="center">
  <a href="https://github.com/FelipheStival/MiBridge/releases/latest"><b>⬇ Baixar para macOS</b></a>
</p>

![Painel do relógio com bateria, batimentos, passos, sono e oxigenação](docs/images/painel.png)

## O que ele faz
- ⌚ **Dados ao vivo:** batimentos, passos, calorias, horas em pé e bateria.
- 😴 **Histórico:** resumo diário, fases do sono, SpO2 e treino livre.
- 🔔 **Alertas no Mac:** limites para batimentos, passos, sono, bateria e outros.
- 📌 **Painel na barra de menus:** uma olhada sem abrir a janela.
- 🎨 **Editor de mostradores:** desenhe e envie ao relógio (só no Redmi Watch 5 Lite).
- 💾 **Backup e exportação:** um arquivo para restaurar depois e planilhas CSV para o Numbers ou o Excel.
- 🔒 **Dados locais:** o histórico fica num banco SQLite no seu Mac. O app só acessa a internet se
  você escolher buscar a chave pela conta Xiaomi.

| Início | Detalhes do sono |
|---|---|
| ![Tela inicial](docs/images/inicio.png) | ![Fases do sono ao longo da noite](docs/images/sono.png) |

| Alarmes | Painel da barra de menus |
|---|---|
| ![Lista de alarmes cadastrados](docs/images/alarmes.png) | <img src="docs/images/popover.png" alt="Painel da barra de menus com leituras e notificações" width="280"> |

<sub>Imagens geradas a partir da interface com dados fictícios; no macOS, o fundo tem o efeito de vidro do sistema.</sub>

> ⚠️ O app confirma ao relógio cada arquivo de atividade depois de salvá-lo, e **o relógio o apaga:
> o Mi Fitness deixa de recebê-lo.** Veja [Histórico](#histórico).

## Editor de mostradores
Monte um mostrador com imagem de fundo, hora e data ao vivo, textos e formas, desenhe por cima e envie ao
relógio. Só no Redmi Watch 5 Lite.

| Compositor | Desenho livre |
|---|---|
| ![Compositor de mostrador com fundo, hora e dia da semana](docs/images/editor.png) | ![Desenho à mão livre sobre o mostrador](docs/images/editor-desenho.png) |

![Lista dos mostradores desenhados no app](docs/images/mostradores.png)

## Instalar
1. Baixe o `.dmg` em [Releases](https://github.com/FelipheStival/MiBridge/releases/latest).
   Ele é para Macs com Apple Silicon; foi testado só no macOS 27.
2. Abra o arquivo e arraste o **MiBridge** para **Aplicativos**.
3. O app não é notarizado pela Apple, então o macOS bloqueia a primeira abertura. Tente abrir,
   depois vá em **Ajustes do Sistema > Privacidade e Segurança** e clique em **Abrir Mesmo
   Assim**.
4. Permita o acesso ao Bluetooth quando o macOS pedir.

## Aparelhos compatíveis
- Redmi Watch 4, 5, 5 Active, 5 Lite e 6
- Xiaomi Watch S3 e S4
- Xiaomi Smart Band 9, 9 Pro e 10

São os modelos que o [Gadgetbridge](https://codeberg.org/Freeyourgadget/Gadgetbridge) conecta
por Bluetooth Clássico. Neste app, o testado em aparelho real é o **Redmi Watch 5 Lite**; nos
outros, algum dado pode não aparecer, porque o formato dos arquivos de histórico varia.

Os **mostradores customizados** funcionam só no Redmi Watch 5 Lite: nos outros modelos o botão fica
desabilitado.

## Requisitos
- macOS, Node.js e Xcode (ou Command Line Tools)
- Rust: `brew install rustup && rustup default stable`
- No zsh: `export PATH="/opt/homebrew/opt/rustup/bin:$PATH"`

## Rodar
```sh
./build.sh
open dist-app/MiBridge.app
```
O script instala as dependências, roda os testes e compila (`./build.sh --help` lista as opções).
Use o `.app` para testar o Bluetooth: assim a permissão do macOS é pedida em nome do app.
Se ela foi negada, libere em Ajustes do Sistema > Privacidade e Segurança > Bluetooth.

## Docker
```sh
./build.sh --docker
```
Em um ambiente limpo, roda os testes da interface e dos módulos portáveis do Rust e gera a
interface em `dist-docker/dist`. O `.app` **não** sai do Docker: o container é Linux, e o app
precisa do SDK da Apple. Ele só é gerado em um Mac.

## Documentação
- [ARCHITECTURE.md](ARCHITECTURE.md): como o app é organizado
- [CONTRIBUTING.md](CONTRIBUTING.md): ambiente, build e envio de mudanças
- [SECURITY.md](SECURITY.md): dados sensíveis e privacidade
- [CLAUDE.md](CLAUDE.md): regras do projeto para assistentes de código
- [docs/PROTOCOLO.md](docs/PROTOCOLO.md): protocolo do relógio

## Telas
Início, assistente (modelo, conta Xiaomi, conexão) e painel do relógio, com o nome MiBridge.
O relógio é um modelo ilustrativo feito em código com Three.js (`src/components/watch3d/`);
gira sozinho e pode ser arrastado com o mouse.

## Como funciona

| Parte | Responsabilidade |
|---|---|
| **React** (interface) | Orquestra tudo e é a **dona dos dados**: grava, lê, decide quando confirmar ao relógio e avalia os alarmes |
| **Módulo Bluetooth** (Rust) | Conexão, autenticação e protocolo. Entrega o que chega e executa o que a interface pede |
| **Resto do Rust** | Executa o SQL, monta o arquivo do mostrador e cuida da barra de menus |

### O Bluetooth é um módulo

O Bluetooth é um plugin do Tauri chamado `bluetooth` (`src-tauri/src/bluetooth.rs`), que fica
dentro do próprio projeto. Por baixo, o Rust usa uma ponte em Objective-C para o IOBluetooth. Do
lado do JavaScript, ele é usado como um serviço comum:

```ts
await watchService.connectWatch(endereco, nome, chave);       // comando: plugin:bluetooth|connect
const parar = await watchService.onActivityFile((arquivo) => { /* chegou um arquivo */ });
await watchService.confirmFile(arquivo.fileId);               // o relógio pode apagá-lo
```

Ele não lê o banco e não grava os dados do relógio em disco. Para não pedir de novo o que já
existe, a interface conta ao módulo o que tem (`rememberHistory`), e ele guarda isso só na memória.

### Do relógio ao banco

```
relógio ──► módulo Bluetooth ──► interface ──► banco (uma transação)
                                                   │
                      gravou? ── sim ──► confirma ao relógio, que apaga o arquivo
                              └─ não ──► nada é confirmado: o arquivo continua no relógio
```

A ordem é sempre **gravar e só depois confirmar** (`saveHelper.saveThenConfirm`), porque o relógio
apaga o que foi confirmado. Um arquivo por vez passa por uma fila (`database/queue.ts`).

### A transação

O arquivo original e tudo o que foi lido dele são gravados com `db.batch([...])`: ou entra tudo,
ou nada. O Drizzle monta o SQL na interface, e o Rust o executa numa única conexão
(`db_batch`).

A transação vale **só para o banco**. A confirmação ao relógio vem depois, fora dela, e não tem
como ser desfeita. O que protege os dados é a ordem:

| Se falhar | O que acontece |
|---|---|
| a gravação | o banco desfaz tudo, nada é confirmado e o arquivo continua no relógio |
| a confirmação (ou o app fechar entre as duas) | o arquivo já está gravado; o relógio o envia de novo, e regravar não duplica |

Como segunda proteção, o Rust só aceita confirmar um arquivo que ele mesmo entregou naquela
conexão e que o relógio já terminou de escrever.

### Banco de dados

SQLite em `~/Library/Application Support/local.relogiomac/mibridge.db`, modelado em TypeScript com
Drizzle (`src/database/drizzle/schemas/`). Guarda o relógio cadastrado, os arquivos originais,
resumos diários, noites de sono, treinos, SpO2 e os mostradores desenhados. A chave do relógio
**não** vai para o banco: fica no Keychain. As migrações são aplicadas ao abrir o app. Alarmes e
notificações ainda ficam em `alarmes.json`.

Mostradores seguem o mesmo desenho: o editor monta o pedido, o Rust gera o arquivo, a interface o
guarda no banco e, para enviar, lê do banco e manda ao módulo.

### O app precisa estar aberto

Fechar a janela só a esconde: a interface continua rodando e recebendo. Se ela não estiver
rodando, nada é gravado nem confirmado, e os arquivos continuam no relógio.

## Barra de menus
Clicar no ícone abre um painel com bateria, batimentos, passos, sono, calorias e horas em pé; o
clique com o botão direito abre o menu, com a opção de sair. Fechar a janela **não** encerra o app. Com a
bateria em 20% ou menos aparece uma notificação.

## Testar o relógio
1. Mantenha o relógio pareado no Mi Fitness e **nunca desemparelhe por lá** (a chave muda).
2. Desligue o Bluetooth do celular.
3. No app, clique em **Adicionar Dispositivo**, escolha o modelo e pegue a chave pela conta
   Xiaomi (ou cole a chave de 32 caracteres hexadecimais).
4. Escolha o relógio na lista e clique em **Conectar e sincronizar**. Se ele não aparecer,
   pareie em Ajustes do Sistema > Bluetooth ou marque "Mostrar todos os aparelhos".

A chave só é salva (no Keychain) depois que o relógio a aceita. Para tirar um relógio do app, use
**Remover** no painel dele: a chave, o histórico baixado, os registros de sessão e as notificações são apagados
deste Mac, sem volta; os alarmes cadastrados, os mostradores desenhados e o pareamento no macOS ficam.

## Obtendo a chave
No app, clique em **Pegar a chave pela conta Xiaomi** e entre na página da Xiaomi que abrir.
A senha é digitada só lá; o app não grava a sessão e mantém a chave na memória até o relógio
aceitá-la. É um acesso não oficial, que a Xiaomi pode mudar. Alternativas:
[Xiaomi-cloud-tokens-extractor](https://github.com/PiotrMachowski/Xiaomi-cloud-tokens-extractor),
[huami-token](https://codeberg.org/argrento/huami-token) ou os logs do app Mi Fitness.

## Problemas
| Mensagem | O que fazer |
|---|---|
| Não respondeu à consulta SDP / tempo esgotado | Bluetooth do celular desligado, relógio perto; reinicie o relógio |
| Conexão RFCOMM recusada | Pareie em Ajustes do Sistema > Bluetooth e tente de novo |
| Chave inválida | Use outra chave candidata |

Logs completos (hex e comandos decodificados): `~/Library/Logs/local.relogiomac/`.
Eles contêm dados do relógio (número de série, medições); revise antes de compartilhar.

## Desenvolvimento
- A barra lateral usa o Liquid Glass nativo do macOS 26+, pela
  [window-vibrancy](https://github.com/tauri-apps/tauri-plugin-vibrancy) (API privada do macOS,
  fora das regras da Mac App Store)
- Interface em `src/`: `components/`, `hooks/` (orquestração), `services/` (chamadas ao Rust),
  `database/` (Drizzle e repositórios), `helpers/` (lógica pura), `stores/` (estado, com Zustand)
  e `types/`
- Serviços, repositórios e helpers são classes, uma por arquivo, usadas pela instância; arquivo
  com teste mora numa pasta da área, ao lado dele
- Ícones do [Lucide](https://lucide.dev), sempre por `<Icon name="…" />`
- Os detalhes e as limitações conhecidas estão em [ARCHITECTURE.md](ARCHITECTURE.md)
- `npm test` — testes da interface e do banco
- `npm run db:generate` — migração nova, depois de mudar um schema
- `cd src-tauri && cargo test --lib` — protocolo e autenticação, com um relógio simulado (rode
  `npm run build` antes)
- `npm run tauri dev` — recarga automática

## Histórico
Ao conectar, o app baixa os arquivos de atividade do relógio e confirma o recebimento de cada um
(como o Gadgetbridge); o relógio então os apaga, e o Mi Fitness não os recebe. Eles ficam no banco `~/Library/Application Support/local.relogiomac/mibridge.db`. São dados de saúde.
Hoje ele lê o resumo diário (versão 5), o sono (versão 2), as medições de SpO2 feitas no
relógio (versão 1) e o treino livre (batimentos, duração, calorias e o esporte gravado); clique em um cartão do painel para ver os detalhes. Detalhe por horário, as
demais medições manuais, outros esportes além do treino livre e reconexão após uma queda
ainda não existem.

Como o relógio costuma entregar um arquivo por conexão, quando falta o sono ou o SpO2 o app
espera até 3 minutos na mesma conexão e, se nada chegar, desconecta e tenta de novo depois de
30 segundos, no máximo 3 vezes para cada um. Os batimentos ao vivo ficam ligados durante a busca.

Só os arquivos dos últimos 7 dias são baixados; os mais antigos ficam no relógio. O que já foi
baixado **fica no banco** e se acumula: o relógio não tem mais esses dados. **Desconectar** apaga só
os logs de sessão. Para apagar o histórico, use **Remover** no painel do relógio.

## Backup e exportação
Em **Seus dados**, na barra lateral, os arquivos são salvos na pasta Downloads (o macOS pode pedir
permissão):

- **Fazer backup** grava um `.mibridge` com os arquivos originais do relógio, o que se leu deles, os
  mostradores desenhados, os alarmes e as notificações. A chave do relógio não vai junto.
- **Restaurar backup** junta o arquivo ao que já existe, sem apagar nem duplicar. Num Mac novo, o
  histórico aparece depois que você adicionar o mesmo relógio.
- **Exportar planilhas** grava CSVs de dias, sono, SpO2 e treinos. Elas não servem para restaurar.

Esses arquivos têm dados de saúde sem criptografia, e o backup tem também o endereço Bluetooth do
relógio: guarde-os com cuidado.

## Agradecimentos
Um muito obrigado ao projeto [Gadgetbridge](https://codeberg.org/Freeyourgadget/Gadgetbridge).
O MiBridge só existe graças ao trabalho de engenharia reversa feito por ele: o protocolo, a
autenticação, a leitura dos arquivos de atividade e os arquivos `.proto` usados aqui vêm de lá.
Obrigado a Andreas Shimokawa, José Rebelo, Yoran Vulker e a todas as pessoas que contribuem
com o projeto.

Obrigado também ao [huami-token](https://codeberg.org/argrento/huami-token), referência para a
busca da chave pela conta Xiaomi.

O MiBridge é um projeto independente, sem vínculo oficial com o Gadgetbridge.

## Licença
AGPL-3.0-or-later. A lógica de protocolo e os arquivos `.proto` vêm do
[Gadgetbridge](https://codeberg.org/Freeyourgadget/Gadgetbridge) (AGPL-3.0).
