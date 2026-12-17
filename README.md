# Reminders Check

**Lembretes recorrentes que se renovam a cada conferência.**

Anote tarefas que precisam ser feitas de tempos em tempos — como *entrar na conta de e-mail a cada 6 meses* ou *fazer backup do PC todo mês*. Quando o prazo chega, o Reminders Check avisa com uma notificação do sistema. Depois de fazer, clique em **Conferido**: a contagem recomeça a partir de agora.

Aplicativo desktop nativo em Rust, leve, com tema escuro, interface em português e dados 100% locais.

![Janela principal do Reminders Check](docs/screenshot-main.png)

## Funcionalidades

- **Lembretes recorrentes** com intervalo em dias, semanas, meses ou anos.
- **Conferido reinicia o ciclo** a partir do momento do clique e mostra quando será o próximo aviso.
- **Avisos repetidos até você conferir**: defina de quanto em quanto tempo o aviso se repete e quantas vezes (ex.: a cada 15 minutos, mais 3 vezes).
- **Notificações nativas**: no Windows, um toast com os botões **Conferido** e **Abrir** — dá para marcar o lembrete como resolvido direto na notificação, sem abrir a janela.
- **Segundo plano e bandeja do sistema**: ao fechar a janela, o app continua rodando na bandeja para avisar dos lembretes (configurável). O menu da bandeja tem *Abrir*, *Novo lembrete* e *Sair*, e um clique esquerdo no ícone traz a janela de volta.
- **Iniciar com o computador**: abre minimizado na bandeja junto com o sistema.
- **Instância única**: abrir o executável de novo traz a janela da instância que já está rodando; nunca ficam duas bandejas abertas.
- **Backup em JSON**: exporte e importe seus lembretes para levar para outro computador ou recuperar depois de formatar. Na importação, escolha **mesclar** (adiciona só os novos, sem duplicar) ou **substituir**.
- **Organização**: busca, filtros *Todos / Vencidos / Ativos / Pausados*, pausar e retomar, editar, excluir com confirmação, link clicável, barra de progresso do ciclo e contagem regressiva.
- **Dados locais**: tudo fica salvo no seu computador; nada é enviado para a internet.

## Capturas de tela

| Lista de lembretes | Novo lembrete |
| --- | --- |
| ![Lista de lembretes](docs/screenshot-main.png) | ![Novo lembrete](docs/screenshot-editor.png) |
| **Configurações** | **Notificação do Windows** |
| ![Configurações](docs/screenshot-settings.png) | ![Notificação do Windows](docs/screenshot-notification.png) |

## Como funciona

- **Ciclo**: cada lembrete guarda uma *âncora* (o momento da última conferência ou da criação) e um intervalo. O próximo vencimento é a âncora + intervalo. A barra de progresso mostra quanto do ciclo já passou.
- **Conferido**: ao clicar em **Conferido** (no cartão, no aviso dentro do app ou no botão da notificação do Windows), a âncora vira "agora", o contador de avisos do ciclo é zerado e a contagem regressiva começa de novo.
- **Avisos repetidos**: se o lembrete vencer e você ainda não tiver conferido, o app repete o aviso conforme o intervalo e o limite de repetições escolhidos. Ao atingir o limite, o lembrete continua marcado como **Vencido** até você conferir.
- **Pausar**: um lembrete pausado não dispara avisos nem aparece em *Vencidos*; a contagem continua de onde parou quando ele é retomado.

## Baixar e executar

Os executáveis de cada versão podem ser baixados na aba **Actions** (artefatos `reminders-check-windows`, `reminders-check-linux` e `reminders-check-macos` gerados pelo workflow de build) ou compilados a partir do código-fonte.

### Windows

Requer Windows 10 ou 11. O executável é `reminders-check.exe` e não precisa de instalação — coloque-o em qualquer pasta e execute. O ícone, os metadados e os recursos do Windows são embutidos no próprio `.exe`.

- As notificações usam o AppUserModelID `Kapie77.RemindersCheck` e o protocolo `reminders-check://`, registrados automaticamente em `HKCU\Software\Classes` na primeira execução (não pede privilégios de administrador).
- O botão **Conferido** do toast ativa `reminders-check://check/<id>`; o **Abrir** ativa `reminders-check://open`. Se o app estiver fechado, o Windows o inicia e a ação é aplicada assim que ele abre.
- Se você mover o executável para outra pasta, execute-o uma vez para atualizar o registro do protocolo.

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
- Com **Iniciar com o computador** ligado, o app é iniciado com o argumento `--minimized` e já começa escondido na bandeja. Se mover o executável de pasta, ative a opção novamente para atualizar o caminho.

### Iniciar automaticamente com o sistema

Ativado em **Configurações → Iniciar com o computador**:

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

A importação também aceita um arquivo de dados do app ou uma lista simples de lembretes.

### Onde ficam os dados

| Sistema | Arquivo |
| --- | --- |
| Windows | `%APPDATA%\Kapie77\RemindersCheck\data\reminders.json` |
| Linux | `~/.local/share/reminderscheck/reminders.json` (ou `$XDG_DATA_HOME/reminderscheck/reminders.json`) |
| macOS | `~/Library/Application Support/com.Kapie77.RemindersCheck/reminders.json` |

O arquivo é gravado de forma atômica. Se estiver corrompido, ele é preservado como `reminders.corrompido-AAAAMMDD-HHMMSS.json` e o app inicia avisando, sem perder o arquivo original.

## Estrutura do projeto

```
src/
  main.rs      ponto de entrada, argumentos (--minimized), instância única
  app.rs       interface egui, lógica de avisos, modais, backup
  model.rs     modelo de dados (lembrete, intervalo, ciclo, notificações)
  storage.rs   persistência local, exportação e importação de backups
  notify.rs    notificações nativas por sistema operacional
  tray.rs      ícone e menu da bandeja do sistema
  instance.rs  instância única e ativação pelo protocolo reminders-check://
  autostart.rs início automático com o sistema
  theme.rs     paleta, fontes (Inter) e estilo visual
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

Os testes cobrem o cálculo de ciclos e meses (inclusive fim de mês), repetição de avisos até o limite, reset do ciclo ao conferir, serialização dos dados, gravação/leitura em disco, backup corrompido, exportação/importação e o protocolo de ativação.

## Licença

Copyright (C) 2026 Kapie77.

Este projeto é software livre distribuído sob a **GNU General Public License v3.0 ou posterior** (`GPL-3.0-or-later`). Veja [LICENSE](LICENSE) para o texto completo.

A fonte [Inter](https://rsms.me/inter/), incluída em `assets/fonts/`, é licenciada sob a SIL Open Font License 1.1 (veja `assets/fonts/OFL.txt`).
