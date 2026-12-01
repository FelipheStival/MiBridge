# MiBridge

App para macOS (Tauri + React) que conecta a **relógios e pulseiras Xiaomi/Redmi** por
Bluetooth Clássico (SPP/RFCOMM) e mostra bateria, informações do aparelho, dados ao vivo e o
histórico de atividade.

![Painel do relógio com bateria, batimentos, passos, sono e oxigenação](docs/images/painel.png)

| Início | Detalhes do sono |
|---|---|
| ![Tela inicial](docs/images/inicio.png) | ![Fases do sono ao longo da noite](docs/images/sono.png) |

| Alarmes | Painel da barra de menus |
|---|---|
| ![Lista de alarmes cadastrados](docs/images/alarmes.png) | <img src="docs/images/popover.png" alt="Painel da barra de menus com leituras e notificações" width="280"> |

<sub>Imagens geradas a partir da interface com dados fictícios; no macOS, o fundo tem o efeito de vidro do sistema.</sub>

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
deste Mac, sem volta; os alarmes cadastrados e o pareamento no macOS ficam.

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
  `stores/` (estado, com Zustand), `types/` e `helpers/`
- `npm test` — testes do estado da interface
- `cd src-tauri && cargo test --lib` — protocolo e autenticação, com um relógio simulado (rode
  `npm run build` antes)
- `npm run tauri dev` — recarga automática

## Histórico
Ao conectar, o app baixa os arquivos de atividade do relógio (sem confirmar o recebimento a ele)
e os guarda em `~/Library/Application Support/local.relogiomac/atividade/`. São dados de saúde.
Hoje ele lê o resumo diário (versão 5), o sono (versão 2) e as medições de SpO2 feitas no
relógio (versão 1); clique em um cartão do painel para ver os detalhes. Detalhe por horário, as
demais medições manuais, treinos e reconexão após uma queda ainda não existem. Enquanto está
conectado, o app reconecta sozinho para buscar dados novos: a cada poucos segundos no começo,
enquanto faltar o essencial, e depois a cada 15 minutos. **Atualizar agora** busca na hora.

Só os últimos 7 dias são baixados. Ao clicar em **Desconectar**, os logs de sessão e o que for
mais antigo que isso são apagados deste Mac.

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
