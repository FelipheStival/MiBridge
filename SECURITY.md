# Segurança e privacidade

## O que é sensível

- **Chave do relógio**: permite conectar a ele. Fica no Keychain do macOS e não é enviada à
  interface.
- **Dados de saúde** (batimentos, sono, SpO2, passos): ficam só neste Mac, sem criptografia
  própria, no banco `mibridge.db` (e, para quem atualizou, nas cópias `atividade.importado-…`),
  listados em [ARCHITECTURE.md](ARCHITECTURE.md#dados-no-mac).
- **Backups (`.mibridge`) e planilhas (CSV)** salvos em Downloads: dados de saúde sem
  criptografia; o backup leva também o endereço Bluetooth do relógio. A chave não vai junto. **Remover**
  não os apaga. Não os anexe a uma issue.
- **Logs de sessão**: contêm os bytes trocados e os comandos decodificados, com número de série e
  medições. Revise antes de compartilhar.

## Rede

O app só acessa a internet quando você escolhe buscar a chave pela conta Xiaomi. A senha é
digitada na página da Xiaomi; o app não a vê nem grava a sessão. É um acesso não oficial.

## Apagar

**Desconectar** apaga os logs de sessão deste Mac. O histórico não é apagado: os dados de saúde se
acumulam no banco até você usar **Remover**.

**Remover**, no painel do relógio, apaga a chave, o histórico baixado, os logs e as notificações.
Regras de alarme, mostradores desenhados, o pareamento no macOS e avisos já entregues à Central de Notificações ficam.

## Relatar um problema

Use o relato privado do GitHub (aba **Security** > **Report a vulnerability**), se estiver
habilitado. Caso contrário, abra uma issue sem detalhes de exploração pedindo um contato. Nunca
anexe chaves ou logs sem revisão.

Este projeto não é afiliado à Xiaomi.
