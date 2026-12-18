# Reminders Check

**Recurring reminders that renew with every check-in.**

Write down tasks that need to be done from time to time — like *signing in to your email account every 6 months* or *backing up your PC every month*. When the due date arrives, Reminders Check alerts you with a system notification (and, optionally, Telegram or Discord). Once you are done, click **Done** and the count starts over from now.

A lightweight native desktop app built with Rust, with dark (Epic Games–inspired) and light themes, English by default (plus Portuguese and Spanish), and your data kept 100% local.

![Reminders Check main window](docs/screenshot-main.png)

## Features

- **Recurring reminders** with intervals in days, weeks, months or years.
- **Done restarts the cycle** from the moment you click it and shows when the next alert will be.
- **Repeated alerts until you check it**: choose how often the alert repeats and how many times (e.g. every 15 minutes, 3 more times).
- **Native notifications**: on Windows, a toast with **Done** and **Open** buttons — you can mark the reminder as resolved right from the notification without opening the window.
- **Remote notifications**: receive due alerts on your phone or another device through **Telegram** (Bot API) or **Discord** (webhook). Messages are sent automatically in the background, only when a reminder fires, respecting the repeat schedule. Step-by-step setup instructions are available right inside Settings.
- **Dark and light themes**: choose **Dark** (default, inspired by the Epic Games Launcher) or **Light** in Settings. The change applies immediately and is saved with your settings.
- **Languages**: English is the default interface language; you can switch to **Português (Brasil)** or **Español** in Settings at any time. The app, tray menu, notifications, dialogs, toasts and date formats update immediately.
- **Background and system tray by default**: when you close the window, the app stays running in the tray to alert you about reminders. The tray menu has *Open*, *New reminder* and *Quit*, and left-clicking the icon brings the window back.
- **Start with the computer by default**: the app launches minimized in the tray together with the system. On every launch, the autostart entry is re-synced with the current executable path.
- **Single instance**: opening the executable again brings the window of the instance that is already running to the front; there are never two tray icons.
- **JSON backup**: export and import your reminders to move them to another computer or recover them after formatting. When importing, choose **merge** (adds only new ones, without duplicates) or **replace**.
- **Organization**: search, *All / Overdue / Active / Paused* filters, pause and resume, edit, delete with confirmation, clickable link, cycle progress bar and countdown.
- **Local data**: everything is stored on your computer. The only outbound traffic is to Telegram/Discord, and only if you enable those channels.

## Screenshots

| Reminder list (Dark theme) | New reminder |
| --- | --- |
| ![Reminder list](docs/screenshot-main.png) | ![New reminder](docs/screenshot-editor.png) |
| **Settings** | **Windows notification** |
| ![Settings](docs/screenshot-settings.png) | ![Windows notification](docs/screenshot-notification.png) |
| **Light theme** | **Light theme settings** |
| ![Light theme](docs/screenshot-main-light.png) | ![Light theme settings](docs/screenshot-settings-light.png) |

### Remote notifications

![Remote notifications settings](docs/screenshot-remote.png)

### Telegram setup tutorial

![Telegram setup tutorial](docs/screenshot-tutorial.png)

## How it works

- **Cycle**: each reminder stores an *anchor* (the moment of the last check-in or creation) and an interval. The next due date is anchor + interval. The progress bar shows how much of the cycle has elapsed.
- **Done**: clicking **Done** (on the card, in the in-app toast or on the Windows notification button) sets the anchor to "now", resets the alert counter for the cycle and restarts the countdown.
- **Repeated alerts**: if a reminder becomes due and you have not checked it yet, the app repeats the alert according to the interval and repeat limit you chose. Once the limit is reached, the reminder stays marked as **Overdue** until you check it.
- **Pause**: a paused reminder does not fire alerts and does not appear under *Overdue*; the countdown continues from where it stopped when you resume it.

## Themes

Open **Settings → App theme** to choose:

- **Dark** (default) — inspired by the Epic Games Launcher: charcoal/near-black surfaces, subtle borders, white text and Epic blue accents.
- **Light** — clean, high-contrast light surfaces with the same blue accent.

The theme changes immediately across the whole app (cards, modals, inputs, toasts) and is saved in `reminders.json`. Older data files without a theme setting default to Dark.

## Language

English is the default. Open **Settings → Interface language** to choose:

- English
- Português (Brasil)
- Español

The change applies immediately to the whole interface, tray menu, toasts, Windows notification buttons and file dialogs. Dates and times follow the selected language too:

| Language | Example |
| --- | --- |
| English | `Dec 17, 2026 at 2:30 PM` |
| Português (Brasil) | `17/12/2026 às 14:30` |
| Español | `17/12/2026 a las 14:30` |

## Remote notifications

Reminders Check can send an alert message whenever a reminder fires (the first alert and each repeat) to one or both channels below. Sending happens in a background thread, so the interface never blocks.

> **Note:** remote notifications are alert-only (one-way). Marking a reminder as done still happens in the app or in the system notification. WhatsApp is not included in this version yet.

Each remote notification card in **Settings → Remote notifications** has a **📖 How to set up** button that opens the same step-by-step instructions below, in English, Portuguese or Spanish.

### Telegram

1. Open Telegram and search for **BotFather**. Click the verified one — it is Telegram's official bot for creating bots.
2. Click **Start Bot**, send `/newbot` and type a name for your bot.
3. Choose your bot's username. It must end in `bot` — for example `tetris_bot`, `archivedbot` or `WipedBot`. With Telegram Premium you can also use `agent`, `ai`, `app` or `game`.
4. Copy the **bot token** that was generated.
5. Message your bot privately, or add it to a group and send `/start@your_bot_name` (using your bot's username).
6. Open this address in your browser, replacing `YOUR_TOKEN_HERE` with your bot token:

   ```text
   https://api.telegram.org/botYOUR_TOKEN_HERE/getUpdates
   ```

7. Look for `"chat":{"id":` in the response — that number is your **Chat ID**.
8. In Reminders Check, open **Settings → Remote notifications → Telegram**, enable it, paste the **bot token** and **Chat ID**, and click **Send test**.

#### Chat ID formats

| Chat type | ID format | Example |
| --- | --- | --- |
| Private chat | Positive number | `123456789` |
| Common group | Negative number | `-987654321` |
| Supergroup / Channel | Starts with `-100` | `-1001234567890` |

> **Why not a shared bot token?** Reminders Check is an open-source desktop app, so a developer-owned token shipped inside it could be extracted and abused by anyone (spam, rate limits, bot revocation). Telegram also requires each chat to start the bot before receiving messages, and a shared bot would need a trusted backend to pair users securely. Creating your own bot keeps credentials private and works with no server.

### Discord

1. Open **Server Settings → Integrations → Create Webhook** (in some versions, **New Webhook**).
2. Give it a name, choose the channel and click **Copy Webhook URL** (it looks like `https://discord.com/api/webhooks/...`).
3. In Reminders Check, open **Settings → Remote notifications → Discord**, enable it, paste the **Webhook URL**, and click **Send test**.

Only `https://` webhook URLs hosted on Discord domains (`discord.com`, `discordapp.com`, `ptb.discord.com`, `canary.discord.com`) are accepted. Messages are truncated to fit Discord's 2000-character limit and mentions are disabled.

### Signal

Signal has no official public bot API. Supporting it would require a self-hosted bridge such as `signal-cli` linked to a phone number, so Signal is not included in this version.

### Credentials and privacy

- Bot tokens, chat IDs and webhook URLs are stored locally in `reminders.json` on your computer.
- Credentials are **not included in exported backups**.
- Error messages shown in the interface never include tokens or webhook URLs.

## Download and run

Prebuilt executables for each release can be downloaded from the **Actions** tab (artifacts `reminders-check-windows`, `reminders-check-linux` and `reminders-check-macos` produced by the build workflow) or built from source.

### Windows

Requires Windows 10 or 11. The executable is `reminders-check.exe` and needs no installation — put it in any folder and run it. The icon, metadata and Windows resources are embedded in the `.exe`.

- Notifications use the AppUserModelID `Kapie77.RemindersCheck` and the `reminders-check://` protocol, registered automatically under `HKCU\Software\Classes` on first run (no administrator privileges required).
- The toast **Done** button triggers `reminders-check://check/<id>`; **Open** triggers `reminders-check://open`. If the app is closed, Windows starts it and the action is applied as soon as it opens.
- If you move the executable to another folder, run it once to update the protocol registration and the autostart path.

### Linux

Requires Rust 1.92 or newer and the graphical development libraries (example for Ubuntu/Debian):

```bash
sudo apt-get install -y build-essential pkg-config libx11-dev libxcb1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libgl1-mesa-dev libegl1-mesa-dev \
  libwayland-dev libxcursor-dev libxrandr-dev libxi-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
cargo build --release
./target/release/reminders-check
```

- The tray uses the **KSNI (StatusNotifierItem)** backend — works on KDE Plasma, GNOME with the AppIndicator extension, Xfce, Cinnamon and others. If no tray is available, the app opens with the window visible as usual.
- Notifications use the desktop environment's notification service via D-Bus (`notify-rust`).

### macOS

Requires the Xcode command line tools (`xcode-select --install`):

```bash
cargo build --release
./target/release/reminders-check
```

- The icon sits in the menu bar; notifications use Notification Center via `osascript`; autostart uses a LaunchAgent.

### Building on Windows

Requires Rust 1.92+ with the MSVC toolchain (Visual Studio Build Tools with *Desktop development with C++* and the Windows SDK).

```powershell
git clone https://github.com/Kapie77/Reminders-Check.git
cd Reminders-Check
cargo build --release
.\target\release\reminders-check.exe
```

The workflow in `.github/workflows/build.yml` tests and builds automatically on all three platforms on every push.

## Usage

### Tray and background

- Closing the window with the **X** hides the app in the tray (can be turned off in **Settings → Keep running in the background when closed**). The first time, a notification explains that it keeps running.
- To exit for real, right-click the tray icon and choose **Quit**.
- To reopen, click the icon or simply run the app again: the background instance brings the window to the front.
- With **Start with the computer** enabled (the default), the app is launched with the `--minimized` argument and starts hidden in the tray. On every launch the autostart entry is re-synced with the executable's current path, so moving the app does not break it.

### Automatic startup

Enabled by default in **Settings → Start with the computer**:

| System | Mechanism |
| --- | --- |
| Windows | `Reminders Check` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with `--minimized` |
| Linux | `.desktop` file in `~/.config/autostart` (XDG Autostart) |
| macOS | LaunchAgent in `~/Library/LaunchAgents` |

### Backup and restore

In **Export backup**, the app suggests a name such as `reminders-check-backup-2026-12-17.json` and writes all reminders as readable JSON. In **Import backup**, pick the file and choose how to apply it:

- **Merge with current**: adds only reminders that are not yet in your list (compared by identifier) and reports how many are new.
- **Replace all reminders**: deletes the current list and uses only the backup content.

The backup format is:

```json
{
  "app": "Reminders Check",
  "format": 1,
  "exported_at": "2026-12-17T18:00:00Z",
  "reminders": [ ... ]
}
```

Import also accepts an app data file or a plain list of reminders. Settings and remote notification credentials are not part of backups.

### Where the data is stored

| System | File |
| --- | --- |
| Windows | `%APPDATA%\Kapie77\RemindersCheck\data\reminders.json` |
| Linux | `~/.local/share/reminderscheck/reminders.json` (or `$XDG_DATA_HOME/reminderscheck/reminders.json`) |
| macOS | `~/Library/Application Support/com.Kapie77.RemindersCheck/reminders.json` |

The file is written atomically. If it is corrupted, it is preserved as `reminders.corrupted-YYYYMMDD-HHMMSS.json` and the app starts with a warning, without losing the original file.

## Project structure

```
src/
  main.rs      entry point, arguments (--minimized), single instance
  app.rs       egui interface, alert logic, modals, backups, settings UI
  model.rs     data model (reminder, interval, cycle, notifications, settings)
  storage.rs   local persistence, backup export and import
  i18n.rs      translations (English, Português do Brasil, Español)
  remote.rs    Telegram and Discord notification senders
  notify.rs    native notifications per operating system
  tray.rs      system tray icon and menu
  instance.rs  single instance and activation via reminders-check:// protocol
  autostart.rs automatic startup with the system
  theme.rs     dark (Epic-inspired) and light palettes, fonts (Inter) and visual style
  widgets.rs   custom-drawn interface components
assets/
  icon.png, icon.ico, fonts/ (Inter, SIL OFL license in fonts/OFL.txt)
docs/          screenshots used in this README
build.rs       Windows executable icon and metadata
```

## Tests

```bash
cargo test
```

The tests cover cycle and month calculations (including end of month), repeated alerts up to the limit, cycle reset on check-in, data serialization, disk save/load, corrupted file backup, backup export/import, the activation protocol, localization (dates, plurals, phrases), settings defaults and the Telegram/Discord request payloads and error handling (against a local mock HTTP server).

## License

Copyright (C) 2026 Kapie77.

This project is free software distributed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [LICENSE](LICENSE) for the full text.

The [Inter](https://rsms.me/inter/) font, included in `assets/fonts/`, is licensed under the SIL Open Font License 1.1 (see `assets/fonts/OFL.txt`).

---

[Leia esta documentação em português](README.pt.md)
