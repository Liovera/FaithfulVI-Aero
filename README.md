<p align="center">
  <img src="docs/banner.png" alt="FaithfulVI Aero" width="100%">
</p>

<p align="center">
  <a href="https://github.com/Liovera/FaithfulVI-Aero/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Liovera/FaithfulVI-Aero?style=for-the-badge&color=3c7fb1&label=release"></a>
  <a href="https://github.com/Liovera/FaithfulVI-Aero/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Liovera/FaithfulVI-Aero/total?style=for-the-badge&color=5fa8e0"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white">
  <img alt="Requires VODKA" src="https://img.shields.io/badge/requires-VODKA-ff8a3d?style=for-the-badge">
  <img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-000000?style=for-the-badge&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="#features">Features</a> &nbsp;·&nbsp; <a href="#install">Install</a> &nbsp;·&nbsp; <a href="#uninstall">Uninstall</a> &nbsp;·&nbsp; <a href="#how-it-works">How it works</a> &nbsp;·&nbsp; <a href="#building">Building</a>
</p>

**The Windows 7 Aero edition of [FaithfulVI](https://github.com/Liovera/FaithfulVI): a tidy PC launcher companion for Grand Theft Auto VI running through [VODKA](https://github.com/skuza-oss/vodka).**

FaithfulVI makes the game feel like a proper PC game: it opens VODKA for you, gives the game window its real name and logo, shows *Grand Theft Auto VI* as your Discord activity, and keeps VODKA out of the way in the system tray while you play.

FaithfulVI Aero is FaithfulVI with a **Windows 7 Aero** look throughout: a custom Windows 7 window with a glass frame, a white content panel, glossy buttons and classic checkboxes.

> [!IMPORTANT]
> **This repository contains no game files.** No executables, assets or data from Grand Theft Auto VI are included, distributed or downloaded by FaithfulVI.
>
> **FaithfulVI is not a compatibility project.** It does not run, emulate, translate or patch the game, and it doesn't change the game's executable. Running the game on PC is entirely VODKA's job; FaithfulVI only adds a launcher shortcut, the window title and logo, Discord presence and a tray icon around it.

> [!WARNING]
> **FaithfulVI currently supports VODKA only.** It needs the VODKA launcher (0.7.0 or newer recommended) and does nothing on its own. Other runners aren't supported at the moment.

> [!NOTE]
> FaithfulVI is a fan-made tool. It is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive, Microsoft or the VODKA project. You need your own copy of the game, already set up in VODKA.

<p align="center">
  <img src="docs/showcase.png" alt="FaithfulVI Aero setup and tray settings flyout" width="100%">
</p>

## Features

- **One shortcut to play.** A *Grand Theft Auto VI* shortcut on the desktop and in the Start menu opens VODKA. If the game is already running, it tells you instead of opening a second copy.
- **Auto-play.** After your first game, the shortcut starts the game directly with the settings you picked in VODKA. VODKA runs hidden in the tray, and you can open it from there any time.
- **Splash screen.** The shining VI logo shows from Play until the game's window opens.
- **Real window title and logo.** A small VODKA mod keeps the game window titled *Grand Theft Auto VI* with the VI logo, instead of VODKA's frame-rate text, without flicker. It's loaded through VODKA's own `mods` folder, so it doesn't touch VODKA's code or the game executable.
- **VI-styled launcher.** When PlayGTAVI opens VODKA, the launcher gets the metal VI logo in place of its wordmark, a Windows 7 Aero look with a short startup intro and drifting light ribbons, and loses its community and donation links. This is styled at runtime through WebView2's DevTools port, so VODKA's files stay as they are. While the launcher is open, that port listens on this PC only, but any program running on it can connect.
- **Discord Rich Presence.** While the game runs, your Discord profile shows *Grand Theft Auto VI* through the game's official Discord app, with its cover art and your play time. You can switch it off at any time.
- **System tray.** While you play, VODKA hides in the tray behind a *Grand Theft Auto VI* icon:
  - **Left click:** settings flyout, at the bottom right like Windows' own flyouts.
  - **Right click:** show or hide VODKA, stop the game, exit the game and VODKA, settings.
- **Settings flyout.** Discord activity on or off, and hide VODKA while playing. Changes apply instantly.
- **FVI Settings tab.** The same settings, as a tab in VODKA's launcher, plus the logo, VI (default) or DBK, and the window frame: AeroXP's Basic (default), or Aero glass in a colour you pick. The logo choice also changes the launcher and updater window icons. For the glass, FaithfulVI draws what's behind the launcher's window into its page; Basic doesn't. Its toggles reach PlayGTAVI over the same local DevTools port.
- **Automatic updates for FaithfulVI and VODKA.** When you start the game, FaithfulVI shows *Connecting to FaithfulVI Services* and checks two places: VODKA's releases ([GTA Hub](https://git.gtahub.st/skuza/vodka/releases), where VODKA itself updates from, or [GitHub](https://github.com/skuza-oss/vodka/releases)) and this repository's. A newer VODKA is downloaded, checked against its release's SHA-256 and unpacked over your VODKA folder; if that folder is in Program Files, Windows asks for admin permission. A newer FaithfulVI installs itself, restarts and checks VODKA once more. The window's ✕ skips updating for that start.
- **English and Turkish**, following your Windows display language. All text lives in [`lang`](lang): to add a language, copy `en.lang` to `<code>.lang`, translate it and rebuild.
- **Clean install and uninstall.** It installs per user with no admin rights, and removes itself completely from *Apps & features* (listed as *Grand Theft Auto VI*).

## Windows 7 Aero

The launcher skin's icons, green Play orb and Basic frame come from [AeroXP](https://github.com/Sennanon87/AeroXP) by Sennanon87, through [GlassLab](https://github.com/Liovera/GlassLab).

The setup, the updater, the splash, the dialogs and the settings flyout are drawn as Windows 7 windows: their own caption with a glowing title and glossy minimize and close buttons, a glass frame, a white content panel, glossy buttons and classic checkboxes.

<table>
  <tr>
    <td align="center"><img src="docs/setup.png" alt="Setup" width="420"></td>
    <td align="center"><img src="docs/flyout.png" alt="Settings flyout" width="300"></td>
  </tr>
</table>

## Install

1. Set up the game in VODKA first, and make sure it starts from VODKA.
2. Download **FaithfulVI Aero Setup** from [Releases](../../releases/latest).
3. Run it. It finds your game folder and VODKA launcher from VODKA's settings, or you can browse for them. No VODKA on this PC? Setup downloads its latest release into `C:\Program Files\vodka-win64` (Windows asks for admin permission).
4. Play from the **Grand Theft Auto VI** shortcut.

**Requirements:** Windows 10 1803 or newer (Windows 11 for the rounded corners), and VODKA.

Installing FaithfulVI Aero replaces FaithfulVI if it is installed, and the other way round; your settings are kept.

## Uninstall

In *Settings → Apps → Installed apps*, select **Grand Theft Auto VI** and choose **Uninstall**. This removes FaithfulVI's files, shortcuts, settings and the title mod. VODKA stays as it is, and so does the game unless you tick *Uninstall game files*.

## How it works

| Part | What it does |
|---|---|
| `PlayGTAVI.exe` | Starts VODKA, watches for the game, and runs the tray icon, the settings flyout, Discord presence and the updates (its own, and VODKA's from its `vodka-win64.zip` release). |
| `faithfulvi_title.dll` | A VODKA mod. It subclasses the game window inside VODKA so title changes become *Grand Theft Auto VI*, and sets the logo. VODKA 0.7.0+ loads mods only from the `mods` folder beside `vodka.exe`, so PlayGTAVI keeps a copy there. If you disable it on VODKA's *Mods* page, it stays disabled. |
| `FaithfulVI Aero Setup.exe` | Installs the above into the game folder, creates the shortcuts and registers the uninstaller. |

Discord presence talks to Discord's local IPC pipe directly, so no SDK is needed. Settings live in `%APPDATA%\FaithfulVI\settings.json`.

## Building

You need:
- [Rust](https://rustup.rs) with the MSVC toolchain. `rust-toolchain.toml` selects it.
- Visual Studio Build Tools with the C++ workload, for the linker and `rc.exe`.

```powershell
.\build.ps1
```

The setup is written to `dist\FaithfulVI Aero Setup <version>.exe`, with PlayGTAVI and the mod built into it. The UI is [Slint](https://slint.dev).

| Folder | Contents |
|---|---|
| `play` | PlayGTAVI.exe: launcher, tray, flyout, Discord, updates |
| `title_mod` | the VODKA title and logo mod |
| `installer` | setup and uninstaller |
| `common` | shared text loading, settings, VODKA config reading and update downloads; the Aero frame, its Figma glass and the widgets come from [GlassLab](https://github.com/Liovera/GlassLab) |
| `lang` | the program's text, one `<code>.lang` file per language |
| `assets` | icons |
| `legacy-1.0.2` | the original C#, C and PowerShell version, for reference |

---

<p align="center"><sub>FaithfulVI Aero is a fan-made tool by Liovera. Not affiliated with Rockstar Games, Take-Two Interactive or the VODKA project. No game files included.</sub></p>
