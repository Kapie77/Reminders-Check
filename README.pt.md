# Reminders Check

**Lembretes recorrentes que se renovam a cada conferência.**

Anote tarefas que precisam ser feitas de tempos em tempos — como *entrar na conta de e-mail a cada 6 meses* ou *fazer backup do PC todo mês*. Quando o prazo chega, o Reminders Check avisa com uma notificação do sistema (e, opcionalmente, pelo Telegram ou Discord). Depois de fazer, clique em **Conferido** e a contagem recomeça a partir de agora.

Aplicativo desktop nativo em Rust, leve, com temas escuro (inspirado no launcher da Epic Games) e claro, inglês como idioma padrão (além de português e espanhol) e dados 100% locais.

![Janela principal do Reminders Check](docs/screenshot-main.png)

## Funcionalidades

- **Lembretes recorrentes** com intervalo em dias, semanas, meses ou anos.
- **Conferido reinicia o ciclo** a partir do momento do clique e mostra quando será o próximo aviso.
- **Avisos repetidos até você conferir**: defina de quanto em quanto tempo o aviso se repete e quantas vezes (ex.: a cada 15 minutos, mais 3 vezes).
- **Notificações nativas**: no Windows, um toast com os botões **Conferido** e **Abrir** — dá para marcar o lembrete como resolvido direto na notificação, sem abrir a janela.
- **Notificações remotas**: receba os avisos de vencimento no celular ou em outro dispositivo pelo **Telegram** (Bot API) ou pelo **Discord** (webhook). As mensagens são enviadas automaticamente em segundo plano, somente quando um lembrete dispara, respeitando as repetições. Há instruções passo a passo de configuração dentro das Configurações.
- **Temas escuro e claro**: escolha **Escuro** (padrão, inspirado no launcher da Epic Games) ou **Claro** nas Configurações. A mudança é aplicada na hora e fica salva com as suas configurações.
- **Idiomas**: o inglês é o idioma padrão da interface; você pode mudar para **Português (Brasil)** ou **Español** a qualquer momento nas Configurações. O app, o menu da bandeja, as notificações, os diálogos, os toasts e os formatos de data mudam na hora.
- **Segundo plano e bandeja do sistema por padrão**: ao fechar a janela, o app continua rodando na bandeja para avisar dos lembretes. O menu da bandeja tem *Abrir*, *Novo lembrete* e *Sair*, e um clique esquerdo no ícone traz a janela de volta.
- **Iniciar com o computador por padrão**: o app abre minimizado na bandeja junto com o sistema. A cada execução, o caminho do executável no item de inicialização automática é atualizado.
- **Instância única**: abrir o executável de novo traz a janela da instância que já está rodando; nunca ficam duas bandejas abertas.
- **Backup em JSON**: exporte e importe seus lembretes para levar para outro computador ou recuperar depois de formatar. Na importação, escolha **mesclar** (adiciona só os novos, sem duplicar) ou **substituir**.
- **Organização**: busca, filtros *Todos / Vencidos / Ativos / Pausados*, pausar e retomar, editar, excluir com confirmação, link clicável, barra de progresso do ciclo e contagem regressiva.
- **Dados locais**: tudo fica salvo no seu computador. O único tráfego de saída é para o Telegram/Discord, e somente se você ativar esses canais.

## Capturas de tela

| Lista de lembretes (tema Escuro) | Novo lembrete |
| --- | --- |
| ![Lista de lembretes](docs/screenshot-main.png) | ![Novo lembrete](docs/screenshot-editor.png) |
| **Configurações** | **Notificação do Windows** |
| ![Configurações](docs/screenshot-settings.png) | ![Notificação do Windows](docs/screenshot-notification.png) |
| **Tema claro** | **Configurações no tema claro** |
| ![Tema claro](docs/screenshot-main-light.png) | ![Configurações no tema claro](docs/screenshot-settings-light.png) |

### Notificações remotas

![Configurações de notificações remotas](docs/screenshot-remote.png)

### Tutorial de configuração do Telegram

![Tutorial de configuração do Telegram](docs/screenshot-tutorial.png)

## Como funciona

- **Ciclo**: cada lembrete guarda uma *âncora* (o momento da última conferência ou da criação) e um intervalo. O próximo vencimento é a âncora + intervalo. A barra de progresso mostra quanto do ciclo já passou.
- **Conferido**: ao clicar em **Conferido** (no cartão, no aviso dentro do app ou no botão da notificação do Windows), a âncora vira "agora", o contador de avisos do ciclo é zerado e a contagem regressiva começa de novo.
- **Avisos repetidos**: se o lembrete vencer e você ainda não tiver conferido, o app repete o aviso conforme o intervalo e o limite de repetições escolhidos. Ao atingir o limite, o lembrete continua marcado como **Vencido** até você conferir.
- **Pausar**: um lembrete pausado não dispara avisos nem aparece em *Vencidos*; a contagem continua de onde parou quando ele é retomado.

## Temas

Abra **Configurações → Tema do app** para escolher:

- **Escuro** (padrão) — inspirado no launcher da Epic Games: superfícies em carvão/quase preto, bordas discretas, texto branco e azul Epic como destaque.
- **Claro** — superfícies claras e de alto contraste com o mesmo azul de destaque.

O tema muda na hora em todo o app (cartões, modais, campos, toasts) e fica salvo em `reminders.json`. Arquivos de dados antigos sem configuração de tema passam a usar o tema Escuro.

## Idioma

O inglês é o padrão. Abra **Configurações → Idioma da interface** para escolher:

- English
- Português (Brasil)
- Español

A mudança é aplicada imediatamente em toda a interface, no menu da bandeja, nos toasts, nos botões das notificações do Windows e nos diálogos de arquivo. As datas e horas também seguem o idioma selecionado:

| Idioma | Exemplo |
| --- | --- |
| English | `Dec 17, 2026 at 2:30 PM` |
| Português (Brasil) | `17/12/2026 às 14:30` |
| Español | `17/12/2026 a las 14:30` |

## Notificações remotas

O Reminders Check pode enviar uma mensagem de alerta sempre que um lembrete dispara (o primeiro aviso e cada repetição) para um ou para os dois canais abaixo. O envio acontece em uma thread em segundo plano, então a interface nunca trava.

> **Observação:** as notificações remotas são apenas de alerta (mão única). Marcar o lembrete como conferido continua sendo feito no app ou na notificação do sistema. O WhatsApp ainda não está incluído nesta versão.

Cada cartão de notificação remota em **Configurações → Notificações remotas** tem um botão **📖 Como configurar** que abre as mesmas instruções passo a passo abaixo, em inglês, português ou espanhol.

### Telegram

1. Abra o Telegram e pesquise por **BotFather**. Clique no verificado — ele é um bot oficial do Telegram que serve para usuários criarem bots.
2. Clique em **Start Bot**, digite `/newbot` e digite um nome para o seu bot.
3. Escolha o username do seu bot. Ele deve terminar em `bot` — por exemplo `tetris_bot`, `archivedbot` ou `WipedBot`. Com Telegram Premium você também pode usar `agent`, `ai`, `app` ou `game`.
4. Agora copie o **token do bot** que foi gerado.
5. Converse com o bot no privado, ou adicione-o a um grupo e digite `/start@nome_do_seu_bot` (usando o username do seu bot).
6. Abra o navegador e digite, trocando `SEU_TOKEN_AQUI` pelo token do seu bot:

   ```text
   https://api.telegram.org/botSEU_TOKEN_AQUI/getUpdates
   ```

7. Procure por `"chat":{"id":` na resposta — esse número é o **Chat ID**.
8. No Reminders Check, abra **Configurações → Notificações remotas → Telegram**, ative, cole o **token do bot** e o **Chat ID** e clique em **Enviar teste**.

#### Formatos dos Chat IDs

| Tipo de chat | Formato do ID | Exemplo |
| --- | --- | --- |
| Chat privado | Número positivo | `123456789` |
| Grupo comum | Número negativo | `-987654321` |
| Supergrupo / Canal | Começa com `-100` | `-1001234567890` |

> **Por que não usar um token de bot compartilhado?** O Reminders Check é um app desktop de código aberto, então um token do desenvolvedor embutido no programa poderia ser extraído e usado por qualquer pessoa (spam, limites de taxa, bloqueio do bot). Além disso, o Telegram exige que cada chat inicie o bot antes de receber mensagens, e um bot compartilhado precisaria de um servidor confiável para parear os usuários com segurança. Criar o seu próprio bot mantém as credenciais privadas e funciona sem servidor.

### Discord

1. Abra **Server Settings → Integrations → Create Webhook** (em algumas versões, **New Webhook**).
2. Dê um nome, escolha o canal e clique em **Copy Webhook URL** (parecida com `https://discord.com/api/webhooks/...`).
3. No Reminders Check, abra **Configurações → Notificações remotas → Discord**, ative, cole a **URL do webhook** e clique em **Enviar teste**.

Somente URLs `https://` hospedadas em domínios do Discord (`discord.com`, `discordapp.com`, `ptb.discord.com`, `canary.discord.com`) são aceitas. As mensagens são cortadas para caber no limite de 2000 caracteres do Discord e as menções são desativadas.

### Signal

O Signal não tem uma API oficial de bots. Para dar suporte seria preciso usar uma ponte auto-hospedada como o `signal-cli`, vinculada a um número de telefone, então o Signal não está incluído nesta versão.

### Credenciais e privacidade

- Tokens de bot, IDs de chat e URLs de webhook ficam salvos localmente em `reminders.json` no seu computador.
- As credenciais **não entram nos backups exportados**.
- Mensagens de erro exibidas na interface nunca incluem tokens ou URLs de webhook.

## Baixar e executar

Os executáveis de cada versão podem ser baixados na aba **Actions** (artefatos `reminders-check-windows`, `reminders-check-linux` e `reminders-check-macos` gerados pelo workflow de build) ou compilados a partir do código-fonte.

### Windows

Requer Windows 10 ou 11. O executável é `reminders-check.exe` e não precisa de instalação — coloque-o em qualquer pasta e execute. O ícone, os metadados e os recursos do Windows são embutidos no próprio `.exe`.

- As notificações usam o AppUserModelID `Kapie77.RemindersCheck` e o protocolo `reminders-check://`, registrados automaticamente em `HKCU\Software\Classes` na primeira execução (não pede privilégios de administrador).
- O botão **Conferido** do toast ativa `reminders-check://check/<id>`; o **Abrir** ativa `reminders-check://open`. Se o app estiver fechado, o Windows o inicia e a ação é aplicada assim que ele abre.
- Se você mover o executável para outra pasta, execute-o uma vez para atualizar o registro do protocolo e o caminho da inicialização automática.

### Linux

Requer Rust 1.92 ou mais recente e as bibliotecas de desenvolvimento gráfico (exemplo para Ubuntu/Debian):

```bash
sudo apt-get install -y build-essential pkg-config libx11-dev libxcb1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libgl1-mesa-dev libegl1-mesa-dev \
  libwayland-dev libxcursor-dev libxrandr-dev libxi-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
./target/release/reminders-check
```

- A bandeja usa o backend **KSNI (StatusNotifierItem)** — funciona em KDE Plasma, GNOME com extensão de AppIndicator, Xfce, Cinnamon, entre outros. Se não houver bandeja disponível, o app abre com a janela visível normalmente.
- As notificações usam o serviço de notificações do ambiente desktop via D-Bus (`notify-rust`).

### macOS

Requer as ferramentas de linha de comando do Xcode (`xcode-select --install`):

```bash
cargo build --release
./target/release/reminders-check
```

- O ícone fica na barra de menus; as notificações usam a Central de Notificações via `osascript`; o início automático usa um LaunchAgent.

### Compilando no Windows

Requer Rust 1.92+ com o toolchain MSVC (Visual Studio Build Tools com *Desenvolvimento para desktop com C++* e Windows SDK).

```powershell
git clone https://github.com/Kapie77/Reminders-Check.git
cd Reminders-Check
cargo build --release
.\target\release\reminders-check.exe
```

O workflow em `.github/workflows/build.yml` compila e testa automaticamente nas três plataformas a cada push.

## Uso

### Bandeja e segundo plano

- Fechar a janela pelo **X** esconde o app na bandeja (pode ser desligado em **Configurações → Continuar em segundo plano ao fechar**). Na primeira vez, uma notificação explica que ele continua rodando.
- Para encerrar de verdade, clique com o botão direito no ícone da bandeja e escolha **Sair**.
- Para reabrir, clique no ícone ou simplesmente execute o app de novo: a instância em segundo plano traz a janela para frente.
- Com **Iniciar com o computador** ligado (padrão), o app é iniciado com o argumento `--minimized` e já começa escondido na bandeja. A cada execução, o caminho do executável no item de inicialização é atualizado, então mover o app não quebra o início automático.

### Iniciar automaticamente com o sistema

Ativado por padrão em **Configurações → Iniciar com o computador**:

| Sistema | Mecanismo |
| --- | --- |
| Windows | Valor `Reminders Check` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` com `--minimized` |
| Linux | Arquivo `.desktop` em `~/.config/autostart` (XDG Autostart) |
| macOS | LaunchAgent em `~/Library/LaunchAgents` |

### Backup e restauração

Em **Exportar backup**, o app sugere um nome como `reminders-check-backup-2026-12-17.json` e grava todos os lembretes em JSON legível. Em **Importar backup**, escolha o arquivo e como aplicar:

- **Mesclar com os atuais**: adiciona apenas os lembretes que ainda não existem na sua lista (comparando pelo identificador) e informa quantos são novos.
- **Substituir todos os lembretes**: apaga a lista atual e usa somente o conteúdo do backup.

O formato do backup é:

```json
{
  "app": "Reminders Check",
  "format": 1,
  "exported_at": "2026-12-17T18:00:00Z",
  "reminders": [ ... ]
}
```

A importação também aceita um arquivo de dados do app ou uma lista simples de lembretes. Configurações e credenciais de notificações remotas não fazem parte dos backups.

### Onde ficam os dados

| Sistema | Arquivo |
| --- | --- |
| Windows | `%APPDATA%\Kapie77\RemindersCheck\data\reminders.json` |
| Linux | `~/.local/share/reminderscheck/reminders.json` (ou `$XDG_DATA_HOME/reminderscheck/reminders.json`) |
| macOS | `~/Library/Application Support/com.Kapie77.RemindersCheck/reminders.json` |

O arquivo é gravado de forma atômica. Se estiver corrompido, ele é preservado como `reminders.corrupted-AAAAMMDD-HHMMSS.json` e o app inicia avisando, sem perder o arquivo original.

## Estrutura do projeto

```
src/
  main.rs      ponto de entrada, argumentos (--minimized), instância única
  app.rs       interface egui, lógica de avisos, modais, backup, configurações
  model.rs     modelo de dados (lembrete, intervalo, ciclo, notificações, configurações)
  storage.rs   persistência local, exportação e importação de backups
  i18n.rs      traduções (English, Português do Brasil, Español)
  remote.rs    envio de notificações para Telegram e Discord
  notify.rs    notificações nativas por sistema operacional
  tray.rs      ícone e menu da bandeja do sistema
  instance.rs  instância única e ativação pelo protocolo reminders-check://
  autostart.rs início automático com o sistema
  theme.rs     paletas (escura inspirada na Epic e clara), fontes (Inter) e estilo visual
  widgets.rs   componentes de interface desenhados sob medida
assets/
  icon.png, icon.ico, fonts/ (Inter, licença SIL OFL em fonts/OFL.txt)
docs/          capturas de tela usadas neste README
build.rs       ícone e metadados do executável no Windows
```

## Testes

```bash
cargo test
```

Os testes cobrem o cálculo de ciclos e meses (inclusive fim de mês), repetição de avisos até o limite, reset do ciclo ao conferir, serialização dos dados, gravação/leitura em disco, backup corrompido, exportação/importação, o protocolo de ativação, a internacionalização (datas, plurais, frases), os padrões das configurações e os envios/erros de Telegram e Discord (contra um servidor HTTP simulado local).

## Licença

Copyright (C) 2026 Kapie77.

Este projeto é software livre distribuído sob a **GNU General Public License v3.0 ou posterior** (`GPL-3.0-or-later`). Veja [LICENSE](LICENSE) para o texto completo.

A fonte [Inter](https://rsms.me/inter/), incluída em `assets/fonts/`, é licenciada sob a SIL Open Font License 1.1 (veja `assets/fonts/OFL.txt`).

---

[Read this documentation in English](README.md)
