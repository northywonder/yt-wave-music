<div align="center">
  <img src="docs/icon.jpg" alt="YT Wave Music Icon" width="110" style="border-radius: 22px;" />
  <h1>YT Wave Music</h1>
  <p>A lightweight, fast, and customizable unofficial YouTube Music desktop client for Windows, built with <strong>Rust + WebView2</strong>.</p>

  <p>
    <a href="https://github.com/northywonder/yt-wave-music/releases/latest">
      <img src="https://img.shields.io/badge/⬇_Download-YT_Wave_Music_(Windows)-1DB954?style=for-the-badge" alt="Download" />
    </a>
  </p>

  <p>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?style=flat-square" alt="Platform" />
    <img src="https://img.shields.io/badge/portable-~800%20KB_.exe-1DB954?style=flat-square" alt="Portable" />
    <img src="https://img.shields.io/badge/language-Rust-DEA584?style=flat-square" alt="Rust" />
    <img src="https://img.shields.io/badge/license-MIT-FF5500?style=flat-square" alt="License" />
  </p>
</div>

> **Legal Disclaimer**: This project is an independent, unofficial open-source project and is **not** affiliated with, endorsed by, sponsored by, or connected to **YouTube**, **Google LLC**, **Spotify AB**, **SoundCloud Limited**, or **Microsoft Corporation**. It does **not** host, store, download, or redistribute copyrighted content, nor does it bypass ads, DRM, or subscriptions. It simply displays the official `https://music.youtube.com` web application inside a native Windows WebView2 window. See [DISCLAIMER.md](DISCLAIMER.md) for full details.

---

## Preview

![YT Wave Music Preview](docs/v140-main.png)

### Settings & Multi-Language (`TR` / `EN`)
<p align="center">
  <img src="docs/v091-settings.png" alt="YT Wave Music Settings" width="760" />
</p>

### Interactive Mini-Player & Track-Change Notification
<p align="center">
  <img src="docs/v140-mini.png" alt="YT Wave Music Mini-Player" width="350" />
  &nbsp;&nbsp;&nbsp;
  <img src="docs/v092-toast.png" alt="YT Wave Music 3s Notification" width="350" />
</p>

### Audio Output Device Switcher
<p align="center">
  <img src="docs/v140-audio-output.png" alt="YT Wave Music Audio Output Switcher" width="460" />
</p>

### Friends Activity & Discord Rich Presence
<p align="center">
  <img src="docs/v110-friends.png" alt="YT Wave Music Friends Activity" width="320" />
  &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/v120-discord-rpc.png" alt="YT Wave Music Discord Rich Presence" width="320" />
</p>

### System Tray Menu & Taskbar Thumbnail Controls
<p align="center">
  <img src="docs/v100-tray-menu.png" alt="YT Music Wave System Tray Menu" height="200" />
  &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/v100-taskbar-controls.png" alt="YT Music Wave Taskbar Controls" height="200" />
</p>

---

## Download & Run (Plug & Play — No Setup Required)

No Rust, no Visual Studio, and no installer needed!

1. Go to the **[Latest Release](https://github.com/northywonder/yt-wave-music/releases/latest)** page.
2. Download **`YT-Wave-Music.exe`** (`~1 MB`).
3. Double-click **`YT-Wave-Music.exe`** and start listening immediately.

> **Note**: Windows 10/11 already includes WebView2 Runtime out of the box. If Windows SmartScreen displays a warning (because the executable is open-source and unsigned), click **More info → Run anyway**.

---

## Features

- **Ultra-Lightweight Portable App**: Single `~840 KB` executable with low RAM and CPU usage.
- **Full Turkish & English Language Support (`TR` / `EN`)**: Switch live in **Settings** without restarting — updates Settings, Mini-Player, 3s Toast Popup, System Tray menu, Taskbar tooltips, and hotkey conflict messages instantly.
- **One-Click Automatic Updates (GitHub Releases)**: Checks GitHub Releases in the background on startup; when a newer version is published, an **`Update available`** badge appears right next to the Settings icon. Click it, confirm, and the app automatically downloads, replaces itself, and restarts. Also includes a manual **Check for Updates** button in Settings.
- **Live Bluetooth Headset Battery Indicator**: Automatically detects connected Bluetooth headphones/earbuds and displays the device name and battery percentage (with a color-coded status dot: green `>35%`, amber `16–35%`, red `≤15%`) in the **main top bar**, **Mini-Player**, and **System Tray tooltip**.
  - Supports **Apple AirPods / Beats** via live Windows BLE Proximity Pairing advertisements — shows **`L` / `R`** levels and **charging case battery (`Case: XX%`) automatically only when broadcast by the headset** (models that don't report case battery never show empty placeholders).
  - Supports standard **Bluetooth headsets** (Sony, JBL, Samsung, Bose, etc.) via Windows PnP battery reporting.
  - **Dynamic Instant Disconnect & Startup Sync**: Uses native Windows `IMMDeviceEnumerator` audio endpoint monitoring to detect disconnects in ~1 second (zero flicker while connected) and immediately syncs when launching with headphones already connected.
- **Spotify-Style Audio Output Device Switcher**: When **2 or more** audio output devices are connected (wired/wireless headphones, speakers, monitors, etc.), a clean **Connect to a device** icon automatically appears between the **Volume** and **Repeat** buttons in the player bar (also accessible by clicking the Bluetooth battery pill). Click to switch the active Windows default audio output device instantly via native Win32 COM (`IMMDeviceEnumerator` + `IPolicyConfig`).
- **Friends Activity (Plug & Play — Zero User Setup)**: Create a permanent one-time unique **`@nick`**, send friend invites (Accept / Decline / Cancel with notification dot), toggle privacy (*"Share what I'm listening to"*), view each friend's **live playback timestamp & mini progress bar**, and click any friend to **Listen Along** in real time (syncs track, seek position, and play/pause automatically) — powered by built-in Supabase cloud with Row Level Security (RLS).
- **Native Discord Rich Presence (ON/OFF)**: Pure Rust Windows named-pipe (`\\.\pipe\discord-ipc-0`) client with zero extra dependencies — built-in Discord integration, just toggle on/off anytime in Settings.
- **Dynamic Album-Art Ambient Color**: Subtly tints the main app background and **Mini-Player / 3s Toast** to match the dominant color of the currently playing album artwork (toggleable in Settings).
- **Audio Compressor / Volume Leveler**: Optional Web Audio `DynamicsCompressorNode` toggle to smooth out loud peaks and quiet tracks.
- **Auto-Dismiss "Still listening?" Prompt**: Optional toggle (OFF by default) to prevent YouTube Music from pausing during long background playlists.
- **Start with Windows**: Optional toggle in Settings to launch automatically at Windows sign-in (`HKCU\...\Run`).
- **Custom Dark Hybrid Theme & Accent Presets**:
  - **Wave** (Orange + Green gradient)
  - **Green**
  - **Orange**
  - Main window and **Mini-Player** theme colors stay synchronized in real time.
  - Inline animated **equalizer (waveform)** inside the player bar (toggleable in Settings).
- **Native Windows SMTC Integration**:
  - Displays **YT Wave Music**, the custom app icon, high-resolution album artwork (`512x512`), and playback controls directly in the Windows 11 media card.
- **Taskbar Thumbnail Toolbar Controls (`ITaskbarList3`)**:
  - Hover over the taskbar icon for instant **Previous**, **Play / Pause** (dynamic icon), and **Next** controls.
- **System Tray & Interactive Mini-Player**:
  - Optionally minimize or close to the system tray while music continues playing in the background.
  - **Main window visible** → click tray icon to hide it to the tray.
  - **In tray** → 1st click opens the **Mini-Player**:
    - Smooth **draggable seek bar** with live scrubbing
    - Elapsed time, **remaining time**, and total duration
    - Smooth **marquee scrolling** for long song titles
    - Native Windows 11 hardware-accelerated rounded corners (`DWMWA_WINDOW_CORNER_PREFERENCE`)
    - Stays pinned on top until you click `✕` or click the tray icon again
  - **Mini-Player open** → 2nd click closes the Mini-Player and restores the main window.
  - Right-click menu: Show / Open, Play / Pause, Previous, Next, Settings, Quit.
- **3-Second Track-Change Notification (`toast-mode`)**:
  - When a track changes while minimized to the tray, a non-intrusive popup (`SW_SHOWNOACTIVATE`, never steals focus) displays large album art, track title, and artist for 3 seconds (toggleable in Settings).
- **Customizable Global Hotkeys (`RegisterHotKey`)**:
  - Works globally even while minimized to the tray, in full-screen games, or in other apps.
  - Rebind any action directly inside **Settings** (**Click → Press key/combo → Save**):

| Action | Default Global Hotkey |
| :--- | :--- |
| Play / Pause | `Ctrl + Alt + Space` |
| Next Track | `Ctrl + Alt + Right` |
| Previous Track | `Ctrl + Alt + Left` |
| Mute | `Ctrl + Alt + M` |
| Toggle Mini-Player | `Ctrl + Alt + Y` |
| Open Settings (In-App) | `Ctrl + ,` |

- **Privacy & Persistent Session**:
  - Your Google session is stored locally on your machine (`%LOCALAPPDATA%\ytm-desktop\webview`). No data is sent to any third-party server.
  - All theme, tray, notification, and keybind preferences are saved automatically.

---

## Performance & RAM Usage

Measured live on Windows 11 during playback (`~1.1 MB` single `.exe` on disk). Working Set reflects OS-paged memory (including after trim), while **Private Bytes** reflects real committed RAM used by WebView2:

| Metric | Before Optimization (Baseline) | After Optimization (`v1.3.0`) | Notes |
| :--- | :---: | :---: | :--- |
| **Rust host (`YT-Wave-Music.exe`)** | `71.7 MB` WS / `8.1 MB` Private | **`3.7 MB` WS** *(tray)* / **`7.6–8.2 MB` Private** | Single-instance guard, SMTC, Tray, Taskbar, Audio Switcher & Hotkeys |
| **WebView2 `gpu-process` (Private)** | `578.8 MB` | **`23.2 MB`** | `--disable-gpu --disable-software-rasterizer` |
| **WebView2 total (8 processes, Private)** | `936.2 MB` | **`~326–349 MB`** | `--enable-low-end-device-mode`, V8 `160 MB` cap, `wry::MemoryUsageLevel::Low` on hide |
| **WebView2 total (Working Set, trimmed)** | `1206.8 MB` | **`~73.9 MB`** *(tray trim)* / **`~710–730 MB`** *(active)* | OS Working Set drops on tray trim; pages may fault back in during active playback |

> **Conditions**: Windows 11, active YouTube Music playback (`~10–15s` post-launch measurement). `MemoryUsageLevel::Low` and `set_visible(false)` activate automatically when minimized or hidden to tray.

---

---

<details>
<summary><strong>🛠️ Build from Source (For Developers Only)</strong></summary>

Requirements:
- Windows 10 / 11 (WebView2 Runtime)
- [Rust](https://rustup.rs/) (`cargo`)
- Visual Studio 2022 C++ Build Tools

```powershell
git clone https://github.com/northywonder/yt-wave-music.git
cd yt-wave-music
cargo build --release
```

Output binary: `target\release\ytm-desktop.exe` *(distributed in releases as **`YT-Wave-Music.exe`**)*

</details>

---

## ☕ Buy Me a Coffee

If you enjoy this project and would like to support development, you can send a tip to:

- **Network**: `Tron (TRX) / TRC20`
- **Token**: `USDT` or `TRX`
- **Address**:
  ```text
  TGDoHF1M3GgmZhuGWW9odNDRuXGV88Eb2e
  ```

Thank you for your support!

---

## Free vs. YT Wave Pro (\$2 One-Time)

| Feature | Free | YT Wave Pro (\$2 One-Time) |
| :--- | :---: | :---: |
| Portable Windows App, Themes, EQ, Ambient Color | ✅ | ✅ |
| Mini-Player & 3s Track-Change Notification | ✅ | ✅ |
| Global Hotkeys, SMTC, System Tray & Taskbar Controls | ✅ | ✅ |
| Discord Rich Presence & Audio Output Device Switcher | ✅ | ✅ |
| Multi-Language (`TR` / `EN`) | ✅ | ✅ |
| **Friends Activity (Cloud Sync)** | — | ✅ |
| **Live Bluetooth Headset Battery Indicator (`L` / `R` / `Case`)** | — | ✅ |
| **One-Click Auto-Updater** | — | ✅ |

### How to Activate YT Wave Pro
1. Get a license key (one-time **\$2 USD** via **[Shopier](https://www.shopier.com/northwonder/54418032)** — 1 account / 1 device).
2. Open **YT Wave Music → Settings → YT Wave Pro** *(or click the **Friends** icon in the top bar)*.
3. Paste your license key and click **Activate**. Keys are verified securely online against Supabase and stay linked to your device.

> **Important**: YT Wave Pro is a one-time fee strictly for optional independent companion features developed by the author (**Friends** cloud service and **Bluetooth** battery reader) — **not** for YouTube Music content, ad removal, or Google services. See [TERMS.md](TERMS.md) for full license & privacy terms.

---

## Author

**Designed & Coded by Mert Karasu**

## License & Legal

- Open-source core: [MIT License](LICENSE)
- Legal disclaimer & trademarks: [DISCLAIMER.md](DISCLAIMER.md)
- YT Wave Pro terms: [TERMS.md](TERMS.md)
- Privacy policy (KVKK / GDPR): [PRIVACY.md](PRIVACY.md)
