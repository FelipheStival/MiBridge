<h1 align="center">MiBridge</h1>

<p align="center"><b>Your Xiaomi / Redmi watch, on your Mac.</b><br>
Sleep, heart rate, steps, SpO2, workouts and custom watch faces over Bluetooth.</p>

<p align="center">
  <a href="https://github.com/FelipheStival/MiBridge/releases/latest"><img src="https://img.shields.io/github/v/release/FelipheStival/MiBridge" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon-black?logo=apple" alt="macOS, Apple Silicon">
  <img src="https://img.shields.io/badge/Tauri%202-React%2019%20%2B%20Rust-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2, React 19, Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><b>English</b> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <a href="https://github.com/FelipheStival/MiBridge/releases/latest"><b>⬇ Download for macOS</b></a>
</p>

![MiBridge dashboard with battery, heart rate, steps, sleep and blood oxygen](docs/images/painel.png)

> **Note:** the app UI is currently in Portuguese (pt-BR) only. Screenshots use made-up data.

## Features
- ⌚ **Live readings:** heart rate, steps, calories, standing hours and battery.
- 😴 **History:** daily summaries, sleep stages, SpO2 and free-training workouts.
- 🔔 **Alerts on your Mac:** set limits for heart rate, steps, sleep, battery and more.
- 📌 **Menu bar panel:** a quick look without opening the window.
- 🎨 **Watch face editor:** design a face and send it to the watch (Redmi Watch 5 Lite only).
- 💾 **Backup and export:** one backup file you can restore later, and CSV sheets for Numbers or Excel.
- 🔒 **Local data:** your history stays in a SQLite database on your Mac. The app only goes online
  if you choose to fetch the watch key from your Xiaomi account.

| Home | Sleep details |
|---|---|
| ![Home screen](docs/images/inicio.png) | ![Sleep stages through the night](docs/images/sono.png) |

| Alerts | Menu bar panel |
|---|---|
| ![List of alert rules](docs/images/alarmes.png) | <img src="docs/images/popover.png" alt="Menu bar panel with readings and notifications" width="280"> |

## Watch face editor
Build a face with a background image, live time and date, text and shapes, draw on it by hand and send it to
the watch. Redmi Watch 5 Lite only.

| Composer | Free drawing |
|---|---|
| ![Watch face composer with background, time and weekday](docs/images/editor.png) | ![Drawing by hand on the watch face](docs/images/editor-desenho.png) |

![List of watch faces designed in the app](docs/images/mostradores.png)

## Supported devices

| Device | Status |
|---|---|
| Redmi Watch 5 Lite | ✅ Tested on real hardware |
| Redmi Watch 4, 5, 5 Active, 6 | 🧪 Untested |
| Xiaomi Watch S3, S4 | 🧪 Untested |
| Xiaomi Smart Band 9, 9 Pro, 10 | 🧪 Untested |

The untested ones are models that [Gadgetbridge](https://codeberg.org/Freeyourgadget/Gadgetbridge)
connects to over Bluetooth Classic. Some data may not show up, because history file formats vary.
**Got one of them?** [Tell us how it went](https://github.com/FelipheStival/MiBridge/issues/new?template=device-report.yml).

## ⚠️ Before you connect
MiBridge confirms each activity file to the watch after saving it, as Gadgetbridge does. **The
watch then deletes that file, so Mi Fitness will not receive it.** Your Mac may hold the only copy:
use **Seus dados** (Your data) in the sidebar to back it up.

## Install
1. Download the `.dmg` from [Releases](https://github.com/FelipheStival/MiBridge/releases/latest).
   It is built for Apple Silicon Macs and tested on macOS 27 only.
2. Drag **MiBridge** to **Applications**.
3. The app is not notarized by Apple, so macOS blocks the first launch. Try to open it, then go to
   **System Settings > Privacy & Security** and click **Open Anyway**.
4. Allow Bluetooth access when macOS asks.

## Connect your watch
1. Keep the watch paired in Mi Fitness and **never unpair it there** (the key changes).
2. Turn off Bluetooth on your phone.
3. In MiBridge, click **Adicionar Dispositivo** (Add Device), choose your model, then fetch the key
   from your Xiaomi account or paste the 32-character hex key.
4. Pick the watch from the list and click **Conectar e sincronizar** (Connect and sync).

Fetching the key is an unofficial method that Xiaomi may change. Your password is typed only on
Xiaomi's own page.

## Build from source
You need macOS, Node.js, Xcode (or the Command Line Tools) and Rust
(`brew install rustup && rustup default stable`).

```sh
./build.sh
open dist-app/MiBridge.app
```

## Documentation (in Portuguese)
[Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) ·
[Watch protocol](docs/PROTOCOLO.md)

## Thanks
MiBridge only exists thanks to the reverse engineering done by
[Gadgetbridge](https://codeberg.org/Freeyourgadget/Gadgetbridge): the protocol, authentication,
activity file parsing and `.proto` files come from there. Thanks to Andreas Shimokawa, José Rebelo,
Yoran Vulker and every contributor. Thanks also to
[huami-token](https://codeberg.org/argrento/huami-token), the reference for fetching the key.

## License
[AGPL-3.0-or-later](LICENSE). MiBridge is an independent project, not affiliated with Xiaomi or
Gadgetbridge.
