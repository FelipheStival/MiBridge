# Protocolo Xiaomi SPP

Usado pelos relógios e pulseiras compatíveis. Os exemplos e as versões de arquivo citados aqui
foram conferidos no Redmi Watch 5 Lite.

Referência: Gadgetbridge, commit `e5507037` (2026-11-29). Caminhos relativos a
`app/src/main/java/nodomain/freeyourgadget/gadgetbridge/`; `X/` = `service/devices/xiaomi/`.

## Conexão
`devices/xiaomi/watches/RedmiWatch5LiteCoordinator.java`: `BT_CLASSIC`, nome
`^Redmi Watch 5 Lite [0-9A-F]{4}$` (linha 48). Serviço Serial Port `0x1101`
(`X/XiaomiUuids.java:26`).

## Versão (`X/XiaomiSppSupport.java`)
Ao conectar envia o pedido de versão em V1: `ba dc fe 00 c0 03 00 00 00 00 ef`.
Sem resposta em 5 s (linha 82), segue em V1. Se o primeiro byte da resposta for
`>= 2` (linha 275), troca para V2. O comentário do Java diz "maior que 2", mas o teste é `>= 2`.

## Pacote V1 (`X/XiaomiSppPacketV1.java`, `encode` linha 304, `decode` linha 235)
`ba dc fe` · canal (4 bits) · flags (0x80 flag, 0x40 pede resposta) · tamanho u16 LE
(payload + 3) · opcode · serial · tipo · payload · `ef`.
Canais: 0 versão, 1 protobuf RX, 2 protobuf TX, 3 atividade, 5 dados.
Tipos: 0 plain, 1 criptografado, 2 auth. Opcodes: 0 leitura, 2 envio. Sem checksum.
Comando criptografado enviado: contador u16 LE (começa em 1) + AES-CCM.

## Pacote V2 (`X/XiaomiSppPacketV2.java`, `encodeFrame` linha 461)
`a5 a5` · tipo · sequência · tamanho u16 LE · CRC-16/ARC do payload (linha 439) · payload.
Tipos: 0 NACK, 1 ACK, 2 configuração de sessão, 3 dados.
Dados: canal (1 protobuf, 2 dados, 5 atividade) · opcode (1 claro, 2 criptografado) · corpo.
Fluxo (`X/XiaomiSppProtocolV2.java`): envia a configuração de sessão; a resposta dispara a
autenticação; cada pacote de dados recebido é confirmado com ACK. ACKs são cumulativos,
NACK pede reenvio, e há reenvio após 10 s (3 falhas derrubam a conexão).

## Autenticação (`X/XiaomiAuthService.java`)
1. `Command(1, 26)` com nonce do celular, 16 bytes (linha 92).
2. O relógio responde nonce + HMAC. Derivação (linha 268):
   `prk = HMAC(chave = nonceCel||nonceRelógio, msg = authKey)`, depois expansão de
   64 bytes: `T(n) = HMAC(prk, T(n-1) || "miwear-auth" || n)`.
3. Divisão (linha 204): 0-16 decKey, 16-32 encKey, 32-36 decNonce, 36-40 encNonce.
   Validação: `HMAC(decKey, nonceRelógio||nonceCel)` igual ao HMAC do relógio.
4. `Command(1, 27)`: `HMAC(encKey, nonceCel||nonceRelógio)` e `CompanionDevice` em
   AES-CCM com contador 0. A resposta de subtipo 27 marca como autenticado.

Criptografia:
- **CCM** (V1 e AuthStep3): tag de 4 bytes (linha 345); nonce de 12 bytes =
  sal de 4 · u32 zero · u32 contador (LE). A descriptografia V1 usa sempre contador 0.
- **CTR** (V2, linha 375): AES-CTR com **a própria chave como IV**, reiniciado a cada mensagem.
  O guia original não mencionava esta diferença.

## Comandos
| Tipo | Subtipo | Uso |
|---|---|---|
| 2 (`X/services/XiaomiSystemService.java`) | 1 | bateria (linha 382); estado 1 carregando, 2/3 não |
| 2 | 2 | modelo, firmware, série (linha 357) |
| 2 | 3 | relógio (acerto de hora; o app não envia) |
| 2 | 78 | estado básico (carregando, em uso, bateria) |
| 8 (`X/services/XiaomiHealthService.java`) | 45 / 46 | iniciar / parar tempo real |
| 8 | 47 | evento: passos, calorias, batimentos, horas em pé (linha 1137) |
| 8 | 1 | lista os arquivos de atividade de hoje |
| 8 | 2 | lista os arquivos anteriores |
| 8 | 3 | pede um arquivo pelo id |
| 8 | 5 | confirma o recebimento (**o app nunca envia**, para o arquivo continuar no relógio) |

## Arquivos de atividade (`X/activity/XiaomiActivityFileFetcher.java`)
Chegam pelo canal de atividade (3 no V1, 5 no V2) em blocos: total u16 · número u16 (a partir
de 1) · dados. O arquivo remontado tem id (7 bytes) · 1 byte de preenchimento · conteúdo ·
CRC-32. O id traz horário (u32 LE), versão e um byte com tipo (1 bit), subtipo (5 bits) e
detalhe (2 bits).

| Tipo/subtipo/detalhe | Versão lida | Conteúdo |
|---|---|---|
| 0/0/1 | 5 | resumo do dia |
| 0/8/0 | 2 | sono |
| 0/6/0 | 1 | medições avulsas (o app lê só SpO2) |

## Protobuf
Os arquivos ficam hoje em `GBProtobufGenerator/src/main/proto/` (não mais em
`app/src/main/proto/`), divididos em `xiaomi.proto` e `xiaomi/*.proto`. Há cópia em
`src-tauri/proto/`, compilada no build com `protox` + `prost`.
