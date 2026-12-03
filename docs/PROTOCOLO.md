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
| 8 | 5 | confirma o recebimento de um arquivo (id de 7 bytes); o relógio o apaga. O app envia depois de gravar o arquivo no banco |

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
| 1/8/0 | 2 | detalhes de um treino livre: `0xC0`, depois trechos com cabeçalho de 9 bytes (registros u32, início u32, fase) e registros `[batimentos][calorias]`, um por segundo |
| 1/8/1 | 8 | resumo do treino livre: depois do id, 1 de preenchimento e 6 de validade vêm início, fim e segundos ativos (u32), calorias (u16), batimentos médio, máximo e mínimo (u8), e, a partir do byte 65, calorias totais (u16) e, no byte 76, o código do esporte (u16, tabela `XiaomiWorkoutType`: 900 xadrez, 901 damas) |

Sono (0/8/0, versão 2): depois do id e do preenchimento vêm 1 byte de validade, 1 de "acordado",
hora de dormir e de acordar (u32 LE cada) e as seções de amostras. A noite que o relógio ainda
não fechou chega com só resumos parciais (tipo 16, com o total mas sem leve, REM e profundo) e
pacotes de estágios (tipo 17) vazios; o cabeçalho já traz a hora de dormir e de acordar.
Medições avulsas: o tipo da amostra é 1 batimentos, 2 SpO2, 3 estresse, e o id não diz qual é.

## Protobuf
Os arquivos ficam hoje em `GBProtobufGenerator/src/main/proto/` (não mais em
`app/src/main/proto/`), divididos em `xiaomi.proto` e `xiaomi/*.proto`. Há cópia em
`src-tauri/proto/`, compilada no build com `protox` + `prost`.

## Envio de mostrador (`X/services/XiaomiWatchfaceService.java`, `XiaomiDataUploadService.java`)
Conferido também no APK do Mi Fitness (`FaceInstallBleImpl`). O arquivo é o `.bin` do mostrador
(assinatura `5A A5 34 12`, id de 12 dígitos em 0x28, nome em 0x68).
1. `Command(4, 4)` com `WatchfaceInstallStart` (id, tamanho). A resposta (4/4) traz
   `installStatus`: 0 aceita, 2 já instalado.
2. `Command(22, 0)` com `DataUploadRequest` (tipo 16 = mostrador, MD5 e tamanho). A resposta
   traz `errno` e `resumePosition` (ambos 0) e, em alguns modelos, `chunkSize`; sem ele, 2048.
3. Dados no canal de dados (V1: canal 5, AES-CCM com contador 0 e sem prefixo de contador;
   V2: canal 2, texto puro). Carga = `00`, tipo, MD5 (16), tamanho (u32 LE), arquivo e CRC-32 de
   tudo isso (u32 LE). Cada parte = total de partes (u16 LE), número da parte (u16 LE, de 1) e
   `chunkSize - 4` bytes da carga.
4. O relógio avisa `Command(4, 5)` com `WatchfaceInstallFinish` (id e código; 2 ou 3 = instalado).
   Depois o app manda `Command(4, 1)` com o id para ativar o mostrador.
Não testado em aparelho real: o modelo de relógio pode pedir os campos de licença que o app
oficial manda na pré-instalação (versão, licença, assinatura).

## Formato do arquivo de mostrador (`.bin`)

Conferido em sete mostradores do Mi Fitness (tela 410×502, SoC SiFli). Tudo em little endian, exceto
o fluxo das imagens.

- Cabeçalho: `5A A5 34 12`; id (12 dígitos ASCII) em 0x28; nome em 0x68 (64 bytes); em 0x20 e 0xac, o
  início dos dados (a miniatura). Em 0xb0, 10 pares `(quantidade, offset)`, um por tipo de recurso.
- Tipo 0: elementos em 0x100, 16 bytes cada, na ordem de desenho: `[ref u32][x u16][y u16][0 ×8]`,
  `ref = tipo << 24 | índice`. Depois das tabelas de descritores vem uma cópia da lista.
- Tipos 2 (imagens), 3 (fontes), 7 (dados do relógio), 9 (grupos): descritores `[ref][0][offset][tamanho]`.
- Imagem: `[0x0c28][w u16][h u16][tamanho u32]` + `[bytes decodificados u32][0]` + fluxo big endian
  (`43 08 20 00` paleta, ou `4c 18 20 00` RGB565 + alfa; w, h; paleta RGBA; tabela de blocos de 128
  linhas; uma tabela Huffman dinâmica comum; blocos DEFLATE alinhados a 4 bytes). Cada linha tem um byte
  de filtro PNG.
- Fonte (tipo 3): `[0x28][N][0x0c][0][w u16][h u16][soma u32]` + N tamanhos u32 + N corpos de imagem.
  Dígitos 0 a 9, ou dias da semana de domingo a sábado.
- Tipo 7 (descritor de 20 bytes; 16 para o dia da semana): `[campo][fonte de dados][casas][formato]`
  `00 00 e8 03 [índice da fonte] 00 00 03 …`. Hora `08 11 02 15`, minuto `10 11 02 15`, mês
  `10 12 02 11`, dia `18 12 02 11`, dia da semana `20 12 00 20`. O número de casas e o preenchimento
  com zero (`15` contra `11`) ainda são hipóteses; demais campos (dados de passos, bateria, ponteiros)
  não foram decifrados.
- Tipo 9: nome (40 bytes), `0x50000000 | n`, n filhos (`[0][ref]`) e o tamanho do bloco. Não usado ainda.
