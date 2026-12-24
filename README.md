# Memori

**Never miss what matters.**

Memori is a recurring reminder, annual calendar and free game alert app in one place. Write down tasks that need to be done from time to time — like *signing in to your email account every 6 months* or *backing up your PC every month*. When the due date arrives, Memori alerts you with a system notification (and, optionally, Telegram or Discord). Once you are done, click **Done** and the count starts over from now.

It also includes a separate **Calendar** area with annual events: birthdays, holidays and special dates open a popup every year on the scheduled day and time, with an optional description and image. Activate ready-made calendars, import or export your own from a JSON/ICS file or URL, and manage your own events in the **Events** tab.

And a **Free Games** screen that checks Epic Games, Steam, GOG, Lenovo Game Key Drops and other stores for free games, early access offers and key giveaways - and alerts you when a new offer appears.

A lightweight native desktop app built with Rust, with dark (Epic Games–inspired) and light themes, English by default (plus Portuguese and Spanish), and your data kept 100% local.

> **About the rename:** Memori was previously called Reminders Check. To keep your existing data and notifications working, the data folder and the `reminders-check://` notification protocol keep their original names, old backups still import, and the autostart entry is migrated automatically.

![Memori main window](docs/screenshot-main.png)

## Features

- **Calendar date and time formats**: in **Settings → Calendar** (or the **All** tab), choose the date order (Automatic, Month/Day/Year, Day/Month/Year or Year/Month/Day) and the time format (Automatic, 12-hour `1 PM` or 24-hour `13:00`), with a live preview.
- **Annual calendar (default screen)**: a month grid completely separate from reminders. Events repeat every year on their month and day at the scheduled time and open a popup with title, description and optional image. Changing the year plays a smooth slide/fade transition so the new year is easy to notice. Easter-based events follow the movable date automatically, and February 29 falls back to February 28 in non-leap years.
- **Ready-made calendars**: activate **Western Calendar** (New Year, Valentine's Day, Easter, Halloween and Christmas) or **Brazil Holidays** (Brazilian national holidays, including Easter and Christmas) with one click. Each comes with localized titles, descriptions and illustrations; activating a second pack skips holidays that are already in your calendar.
- **Events tab**: manage your own calendar events in a dedicated **Calendar → Events** tab, separate from calendar packs and import/export. Each event opens a popup every year on its date and time.
- **Import and export calendars**: in **Calendar → Calendars**, import events from a local **JSON** or **ICS** file or from an internet **URL**, choosing to merge new events or replace all events. Export all your events as a JSON calendar file.
- **Free Games alerts (optional)**: turn on **Free game alerts** to hear about free games, early access offers and key giveaways from **Epic Games**, **Steam**, **GOG**, **Lenovo Game Key Drops** and other stores. The screen explains that Free Games is an online feature that needs internet access to check the feeds and load images. Offers are checked automatically at a configurable interval (default 15 minutes, 5 to 1440 minutes) in the background and can be refreshed manually. The list shows cover images, with **Upcoming** first and **Active offers** after it. Upcoming cards use a tinted, dimmed style with a disabled **Coming soon** button instead of **Redeem**, and active cards have a solid green **FREE** badge (also shown in the alert popup). You can filter by platform (PC, console or mobile) and choose which stores to include; the filters apply both to the displayed list and to alerts. Each new active offer alerts once through the in-app popup, native notification and any enabled remote channels (Telegram/Discord). The first check after enabling records current offers silently, so you are not flooded with old offers.
- **Channel icons and clear explanations**: Telegram and Discord cards show their icons, and Settings explains in English, Portuguese and Spanish why **WhatsApp** and **Signal** are not supported.
- **Store and project icons**: Free Games store chips use the Epic Games, Steam, GOG and itch.io logos (with a fallback for other stores), and the **GitHub** button in Settings → About opens the project page.
- **Recurring reminders** with intervals in days, weeks, months or years.
- **Done restarts the cycle** from the moment you click it and shows when the next alert will be.
- **Repeated alerts until you check it**: choose how often the alert repeats and how many times (e.g. every 15 minutes, 3 more times).
- **Native notifications**: on Windows, a toast with **Done** and **Open** buttons — you can mark the reminder as resolved right from the notification without opening the window.
- **Combined notification popup**: when more than one reminder, calendar event or free game alert is pending, they are shown together in one popup. Each card has its own dismiss button, and the header has a close button that dismisses all of them at once.
- **Remote notifications**: receive due alerts on your phone or another device through **Telegram** (Bot API) or **Discord** (webhook). Messages are sent automatically in the background only when a reminder fires or a new free game offer appears (if Free Games alerts are enabled), respecting the reminder repeat schedule. Step-by-step setup instructions are available right inside Settings.
- **Dark and light themes**: choose **Dark** (default, inspired by the Epic Games Launcher) or **Light** in Settings. The change applies immediately and is saved with your settings.
- **Languages**: English is the default interface language; you can switch to **Português (Brasil)** or **Español** in Settings at any time. The app, tray menu, notifications, dialogs, toasts, calendar names and date formats update immediately.
- **Tabbed settings**: **Settings** has **All**, **Calendar**, **Reminders** and **Free games** tabs. Each tab shows only its own options, while **All** (the default) shows everything together.
- **Background and system tray by default**: when you close the window, the app stays running in the tray to alert you about reminders and calendar events. The tray menu has *Open*, *New reminder* and *Quit*, and left-clicking the icon brings the window back.
- **Start with the computer by default**: the app launches minimized in the tray together with the system. On every launch, the autostart entry is re-synced with the current executable path.
- **Single instance**: opening the executable again brings the window of the instance that is already running to the front; there are never two tray icons.
- **JSON backup**: export and import your reminders **and calendar events** to move them to another computer or recover them after formatting. Hovering **Export backup** or **Import backup** (in Settings or in the sidebar menu) reveals the scope choices: everything (calendars and reminders), calendar only, or reminders only. When importing, choose **merge** (adds only new items, without duplicates) or **replace**. Custom audio files selected for calendar events and for reminder/calendar notification sounds are embedded in the backup (up to 16 MB each), so they keep working even if the original file is moved or the backup is restored on another computer.
- **Organization**: collapsible **Calendar**, **Reminders** and **Free Games** sidebar groups; search, *All / Overdue / Active / Paused* filters, pause and resume, edit, delete with confirmation, clickable link, cycle progress bar and countdown.
- **Local data**: everything is stored on your computer. The only outbound traffic is to Telegram/Discord (only if you enable those channels), to calendar URLs you explicitly ask to import, and to the free game feeds and store image CDNs (GamerPower, Epic Games Store, Lenovo Game Key Drops with a Web Archive fallback when the Lenovo page is blocked, and the stores' cover image hosts) when the Free Games screen is checked or Free Games alerts are enabled.

## Screenshots

| Calendar (Dark theme) | Reminders |
| --- | --- |
| ![Calendar](docs/screenshot-main.png) | ![Reminders](docs/screenshot-reminders.png) |
| **Events tab** | **Calendars manager** |
| ![Events tab](docs/screenshot-events.png) | ![Calendars manager](docs/screenshot-calendars.png) |
| **New calendar event** | **Calendar event popup** |
| ![New calendar event](docs/screenshot-event-editor.png) | ![Calendar event popup](docs/screenshot-calendar-popup.png) |
| **New reminder** | **Settings** |
| ![New reminder](docs/screenshot-editor.png) | ![Settings](docs/screenshot-settings.png) |
| **Windows notification** | **Light theme** |
| ![Windows notification](docs/screenshot-notification.png) | ![Light theme](docs/screenshot-main-light.png) |
| **Light theme settings** | **Free Games** |
| ![Light theme settings](docs/screenshot-settings-light.png) | ![Free Games screen](docs/screenshot-free-games.png) |

### Remote notifications

![Remote notifications settings](docs/screenshot-remote.png)

### Why WhatsApp and Signal are not supported

![WhatsApp and Signal explanation cards](docs/screenshot-unsupported.png)

### Telegram setup tutorial

![Telegram setup tutorial](docs/screenshot-tutorial.png)

## Calendar

The **Calendar** screen is the first screen on startup and lives in its own sidebar group, separate from reminders:

- **Calendar → Month**: month grid (Monday first) with event chips on every date. Click a day to see its events in the side panel, double-click a day (or use **New event on this day**) to create an event on that date, click the month/year button to open a picker table and jump directly to any month and year, and use the arrows or **Today** to navigate. When the year changes, the year label slides and the grid fades/flashes briefly so the transition is clearly visible; clicking the year arrows inside the month picker also slides/fades the year label.
- **Calendar → Events**: manage your own events — create new ones, and edit or delete any event in **My events**.
- **Calendar → Calendars**: the import/export box is at the top, followed by the ready-made calendars. Import or export calendars from a URL or file, or activate and remove ready-made packs. Your own events live in the **Events** tab.

### Events

Each event repeats **every year** on its month and day at the scheduled hour and minute:

- **Title**, optional **description** and optional **image** (PNG or JPEG; large images are resized automatically to at most 900 px and stored inside your data file).
- **Easter-based events** (movable date) are supported, for example Easter Sunday or Easter + 60 days. When editing an event you can switch it to a fixed date at any time.
- When the scheduled day and time arrives, the app shows an in-app popup (with the image, title, date, time and description), sends a native notification and brings the window to the front. The **Open in calendar** button jumps straight to that date. Each event fires once per year.
- Example: an event on December 25 at 09:00 titled *Christmas* with the description *Today is Christmas. Merry Christmas!* and an illustration opens every year on December 25 at 09:00.

### Ready-made calendars

| Calendar | Events |
| --- | --- |
| **Western Calendar** | New Year (Jan 1, 00:00), Valentine's Day (Feb 14, 09:00), Easter (movable, 09:00), Halloween (Oct 31, 09:00), Christmas (Dec 25, 09:00) |
| **Brazil Holidays** | New Year, Easter, Tiradentes (Apr 21), Independence Day (Sep 7), Our Lady of Aparecida (Oct 12), All Souls' Day (Nov 2), Republic Day (Nov 15), Christmas |

On the first launch of version 1.3.0 (or when opening old data without calendar events), the Western Calendar is activated automatically. Each pack can be removed later without affecting your own events.

### Importing calendars

- **From the internet**: paste a `http://` or `https://` URL to a JSON or ICS calendar. The app connects with a 10-second timeout (25 seconds total), accepts up to 2 MB, and never shows the URL in error messages.
- **From a file**: pick a local `.json` or `.ics` file.
- Before importing, a preview shows the calendar name, how many events were found and how many are new; choose **Merge with current** (adds only events not yet in your calendar, compared by identifier) or **Replace all events**.

Supported formats:

- **JSON** — either an exported calendar file or a flexible object with an `events` array. Each event accepts `title` (or `name`/`summary`), `description` (or `notes`), `month` + `day`, or `date` (`"MM-DD"`, `"YYYY-MM-DD"` or `"DD/MM/YYYY"`), `hour`/`minute` (or `time: "HH:MM"`), `easter_offset`, and an optional `image` data URL.
- **ICS** — `VEVENT` entries with `SUMMARY`, `DESCRIPTION`, `DTSTART` and `RRULE`. Yearly events (or events without `RRULE`) are imported; all-day events default to 09:00. Events with other frequencies (such as weekly) are skipped. `X-WR-CALNAME` is used as the calendar name.

```json
{
  "name": "My calendar",
  "events": [
    {
      "title": "Mom's birthday",
      "description": "Call and say happy birthday!",
      "date": "05-12",
      "time": "09:00"
    },
    {
      "title": "Easter",
      "easter_offset": 0,
      "time": "09:00"
    }
  ]
}
```

### Exporting calendar events

**Export my events** in the Calendars screen writes a readable JSON file that can be imported again by the app or edited by hand:

```json
{
  "app": "Memori",
  "format": 1,
  "kind": "calendar",
  "exported_at": "2026-12-19T18:00:00Z",
  "name": "Calendar",
  "events": [ ... ]
}
```

## Free Games

The **Free Games** screen lives in its own sidebar group (**Free Games → Offers**) and follows the idea of Discord "free game" bots:

- **What it shows**: active free games, early access offers and key giveaways from **Epic Games**, **Steam**, **GOG**, **Lenovo Game Key Drops** and other stores. **Upcoming** offers appear first, followed by **Active offers**. Upcoming cards use a tinted, slightly dimmed style and show a disabled **Coming soon** button instead of **Redeem**. Each card shows its cover image, the store, the kind of offer, a solid green **FREE** badge, the original value (when available), start/end dates, the description and, on active offers, a **Redeem** button that opens the store page. The alert popup also displays a wide cover image and the green **FREE** badge.
- **Online feature**: the Free Games screen includes a note explaining that it works online — it needs an internet connection to check the GamerPower, Epic Games Store and Lenovo Game Key Drops feeds and load game images, and while Memori is running offers are checked automatically at the interval set in Settings.
- **Sources**: [GamerPower](https://www.gamerpower.com/) (PC, console and mobile offers, early access and key giveaways), the official **Epic Games Store** free promotions feed and the **Lenovo Game Key Drops** page (`gaming.lenovo.com/game-key-drops`). Lenovo drops are read from the page's featured hero blocks; when the live site blocks the request (Akamai/Queue-it), the app falls back to the latest Web Archive snapshot (raw replay, then iframe replay with links restored to the original Lenovo URLs). Drops with a date hint such as "Free Dec 23rd" become upcoming offers and alert once they become active. Duplicates are merged, preferring the official Epic entry, then Lenovo, then GamerPower; if a source fails the others are still shown. Cover images are loaded in the background from the offer's image URL, resized to a small thumbnail and kept only in memory.
- **Alerts and filters**: enable **Free game alerts** on the Free Games screen or in **Settings → Free games**. Choose the platform (**All**, **PC**, **Console** or **Mobile**) and which stores to include (**Epic Games**, **Steam**, **GOG**, **itch.io**, **STOVE**, **IndieGala**, **DRM-Free**, **Lenovo**, **PC** and **Mobile**); unchecked stores are hidden from the list and do not trigger alerts. The first successful check records the offers that are already active without alerting; after that, each new active offer matching the filters alerts once. Upcoming offers are listed but only alert after they become active. Disabling alerts clears pending popups; enabling again records the current offers silently before alerting on new ones.
- **Channels**: each new offer shows an in-app popup and toast, sends a native system notification and, when configured, a Telegram/Discord remote message. The window is brought to the front when an alert arrives.
- **Automatic checks**: while alerts are enabled, offers are checked at the configured interval (default **15 minutes**, adjustable from **5 to 1440 minutes**, including while the app is in the tray) and can be refreshed manually with **Refresh**. Opening the screen also loads offers even with alerts turned off.
- **Local state**: the enabled flag, the baseline flag, the check interval, platform and store filters, and the list of already-seen offers (up to 2000 ids) are stored in `reminders.json`; settings are not included in exported backups. Cover images are cached only in memory and are not written to disk or backups.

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

Automatic formats follow the language above. You can override the date order and the 12/24-hour time format in **Settings → Calendar** (or **Settings → All → Calendar**), with a live preview.

## Remote notifications

Memori can send an alert message whenever a reminder fires (the first alert and each repeat) to one or both channels below. Sending happens in a background thread, so the interface never blocks.

> **Note:** remote notifications are alert-only (one-way). Marking a reminder as done still happens in the app or in the system notification. WhatsApp and Signal are not supported — see [WhatsApp](#whatsapp-not-supported) and [Signal](#signal-not-supported) below, and the in-app explanation cards in **Settings → Remote notifications**.

Each remote notification card in **Settings → Remote notifications** has its channel icon and a **How to set up** button that opens the same step-by-step instructions below, in English, Portuguese or Spanish.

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
8. In Memori, open **Settings → Remote notifications → Telegram**, enable it, paste the **bot token** and **Chat ID**, and click **Send test**.

#### Chat ID formats

| Chat type | ID format | Example |
| --- | --- | --- |
| Private chat | Positive number | `123456789` |
| Common group | Negative number | `-987654321` |
| Supergroup / Channel | Starts with `-100` | `-1001234567890` |

> **Why not a shared bot token?** Memori is an open-source desktop app, so a developer-owned token shipped inside it could be extracted and abused by anyone (spam, rate limits, bot revocation). Telegram also requires each chat to start the bot before receiving messages, and a shared bot would need a trusted backend to pair users securely. Creating your own bot keeps credentials private and works with no server.

### Discord

1. Open **Server Settings → Integrations → Create Webhook** (in some versions, **New Webhook**).
2. Give it a name, choose the channel and click **Copy Webhook URL** (it looks like `https://discord.com/api/webhooks/...`).
3. In Memori, open **Settings → Remote notifications → Discord**, enable it, paste the **Webhook URL**, and click **Send test**.

Only `https://` webhook URLs hosted on Discord domains (`discord.com`, `discordapp.com`, `ptb.discord.com`, `canary.discord.com`) are accepted. Messages are truncated to fit Discord's 2000-character limit and mentions are disabled.

### WhatsApp (not supported)

WhatsApp does not offer a free, open API for personal accounts. Official automated messages require the **WhatsApp Business Platform (Meta)**, with a verified business account and paid message templates. Unofficial libraries that connect a personal phone number violate WhatsApp's terms and can get the number banned. For these reasons, Memori does not include WhatsApp.

### Signal (not supported)

Signal has no official bot API for sending automated messages. The only way to automate a Signal account is to self-host a bridge such as `signal-cli`, linked to a phone number, which requires a computer or server running all the time and constant maintenance. For this reason, Memori does not include Signal.

Both explanations are shown right inside Settings in English, Portuguese and Spanish, next to the WhatsApp and Signal icons.

### Credentials and privacy

- Bot tokens, chat IDs and webhook URLs are stored locally in `reminders.json` on your computer.
- Credentials are **not included in exported backups**.
- Error messages shown in the interface never include tokens or webhook URLs.

## Download and run

Prebuilt executables for each release can be downloaded from the **Actions** tab (artifacts `memori-windows`, `memori-linux` and `memori-macos` produced by the build workflow) or built from source.

### Windows

Requires Windows 10 or 11. The executable is `memori.exe` and needs no installation — put it in any folder and run it. The icon, metadata and Windows resources are embedded in the `.exe`.

- Notifications use the AppUserModelID `Kapie77.Memori` and the `reminders-check://` protocol (kept for compatibility with existing notifications), registered automatically under `HKCU\Software\Classes` on first run (no administrator privileges required).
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
./target/release/memori
```

- The tray uses the **KSNI (StatusNotifierItem)** backend — works on KDE Plasma, GNOME with the AppIndicator extension, Xfce, Cinnamon and others. If no tray is available, the app opens with the window visible as usual.
- Notifications use the desktop environment's notification service via D-Bus (`notify-rust`).

### macOS

Requires the Xcode command line tools (`xcode-select --install`):

```bash
cargo build --release
./target/release/memori
```

- The icon sits in the menu bar; notifications use Notification Center via `osascript`; autostart uses a LaunchAgent.

### Building on Windows

Requires Rust 1.92+ with the MSVC toolchain (Visual Studio Build Tools with *Desktop development with C++* and the Windows SDK).

```powershell
git clone https://github.com/Kapie77/Reminders-Check.git
cd Reminders-Check
cargo build --release
.\target\release\memori.exe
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
| Windows | `Memori` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with `--minimized` (an existing `Reminders Check` entry is migrated automatically) |
| Linux | `.desktop` file in `~/.config/autostart` (XDG Autostart) |
| macOS | LaunchAgent in `~/Library/LaunchAgents` |

### Backup and restore

Hovering **Export backup** or **Import backup** in **Settings** (or the matching items in the sidebar three-dots menu) opens the scope menu: **Everything (calendars and reminders)**, **Calendar only**, or **Reminders only**. Clicking the button or menu item directly uses everything.

In **Export backup**, the app suggests a name such as `memori-backup-2026-12-19.json` (or `memori-calendar-...` / `memori-reminders-...` for scoped exports) and writes the selected items as readable JSON. In **Import backup**, pick the file and choose how to apply it:

- **Merge with current**: adds only reminders and/or calendar events from the selected scope that are not yet in your list (compared by identifier) and reports how many are new.
- **Replace all reminders and events**: deletes the current items from the selected scope and uses only the backup content; items outside the scope are kept.

The backup format is:

```json
{
  "app": "Memori",
  "format": 3,
  "exported_at": "2026-12-19T18:00:00Z",
  "reminders": [ ... ],
  "calendar_events": [ ... ],
  "notification_sounds": { ... }
}
```

Import also accepts older format 1 and 2 backups, backups exported by the old Reminders Check name, an app data file or a plain list of reminders. Settings and remote notification credentials are not part of backups, except the custom audio files for reminder/calendar notification sounds (embedded in `notification_sounds`) and custom event sounds (embedded in each event as `sound_custom_data`). Calendar exports on the **Calendars** screen also embed event custom audio the same way.

### Where the data is stored

| System | File |
| --- | --- |
| Windows | `%APPDATA%\Kapie77\RemindersCheck\data\reminders.json` |
| Linux | `~/.local/share/reminderscheck/reminders.json` (or `$XDG_DATA_HOME/reminderscheck/reminders.json`) |
| macOS | `~/Library/Application Support/com.Kapie77.RemindersCheck/reminders.json` |

The folder names keep the original `RemindersCheck`/`reminderscheck` identifiers so existing data is preserved after the rename to Memori.

The file is written atomically. If it is corrupted, it is preserved as `reminders.corrupted-YYYYMMDD-HHMMSS.json` and the app starts with a warning, without losing the original file.

## Project structure

```
src/
  main.rs      entry point, arguments (--minimized), single instance
  app.rs       egui interface, calendar UI, alert logic, modals, backups, settings UI
  model.rs     data model (reminder, interval, cycle, calendar events, settings)
  calendar.rs  annual calendar: ready-made packs, images, JSON/ICS/URL import, export
  freegames.rs free games: GamerPower, Epic Games Store and Lenovo Game Key Drops feeds, cover images, filtering, dedupe, alerts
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
  channels/    WhatsApp, Signal, Telegram and Discord icons
  icons/       GitHub, Epic Games, Steam, GOG and itch.io brand icons
  calendar/    illustrations for the ready-made calendars
docs/          screenshots used in this README
build.rs       Windows executable icon and metadata
```

## Tests

```bash
cargo test
```

The tests cover cycle and month calculations (including end of month), repeated alerts up to the limit, cycle reset on check-in, data serialization, disk save/load, corrupted file backup, backup export/import (including calendar events), the activation protocol, localization (dates, plurals, phrases), settings defaults, the Telegram/Discord request payloads and error handling (against a local mock HTTP server), the calendar (Easter dates, leap-year clamping, yearly firing, ready-made packs and duplicate skipping, JSON/ICS parsing, calendar export/import and image data URLs) and free games (GamerPower, Epic Games Store and Lenovo Game Key Drops parsing, date hints and year rollover, filtering, three-source merging and duplicate removal, cover image extraction and preference, thumbnail decoding, baseline/alert-once behavior, seen-list sanitization and URL validation).

## License

Copyright (C) 2026 Kapie77.

This project is free software distributed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [LICENSE](LICENSE) for the full text.

The [Inter](https://rsms.me/inter/) font, included in `assets/fonts/`, is licensed under the SIL Open Font License 1.1 (see `assets/fonts/OFL.txt`).

---

[Leia esta documentação em português](README.pt.md)
