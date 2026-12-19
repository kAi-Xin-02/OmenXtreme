<div align="center">
  <img src="docs/omen-xtreme.png" alt="Omen Xtreme falcon" width="92">
  <h1>Omen Xtreme</h1>
  <p>Power profiles, cooling and keyboard lighting for HP OMEN and Victus laptops.</p>
  <p>
    <img alt="Public beta 3.4.0" src="https://img.shields.io/badge/v3.4.0-PUBLIC_BETA-ff914d?style=flat-square">
    <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1676ca?style=flat-square">
    <img alt="Rust and egui" src="https://img.shields.io/badge/Rust-egui-303848?style=flat-square&amp;logo=rust">
    <a href="LICENSE.md"><img alt="GPL 3.0 or later" src="https://img.shields.io/badge/license-GPL--3.0%2B-248769?style=flat-square"></a>
  </p>
  <p><a href="https://github.com/kAi-Xin-02/OmenXtreme/releases/tag/v3.4.0-beta.1"><strong>Get the beta</strong></a> · <a href="#compatibility">Compatibility</a> · <a href="#build">Build</a> · <a href="https://github.com/kAi-Xin-02/OmenXtreme/issues/new">Report a device</a></p>
</div>

![Omen Xtreme dashboard showing power profiles, temperatures and four RGB zones](docs/dashboard.png)

*Dashboard preview with simulated telemetry and four-zone lighting. Available controls depend on the laptop.*

## Features

| | What you can do |
| --- | --- |
| ⚡ Power | Switch between Eco, Balanced, Performance and Ultra using the dashboard, tray or a keyboard shortcut. |
| 🌡️ Cooling | Track CPU and GPU temperatures, check fan state and view recent readings in a wide window. |
| 🎨 Lighting | Adjust brightness, choose an effect or set individual colours for supported RGB zones. |
| 🔋 Charging | Adjust an existing compatible charge service from 50% to 99%. |

The current source includes a dashboard Light Theme / Dark Theme button beside Restore Colour. Choose System under **Details → Theme** to follow Windows again.

On supported Windows 11 builds, Eco enables Energy Saver and applies the 2 GHz limit to the AC and battery power settings. The other modes turn Energy Saver off. The 2 GHz setting was verified while plugged in on a Victus 15-fb3xxx.

Close the dashboard to release its memory. The tray controller keeps listening for shortcuts.

## Compatibility

> **Public beta** — The automated tests cover profile selection for 119 board IDs. Earlier builds ran on a Victus 15-fb3xxx with board 8E5F. Version 3.4.0 still needs physical hardware testing.

| Feature | How availability is determined |
| --- | --- |
| Eco and Balanced | Recognized HP computer with working Windows power plans. Eco requests a 2 GHz ceiling. |
| Performance and Ultra | Matched laptop family and board, consistent firmware policy replies and readable max-fan state. Both require AC. Ultra checks CPU and GPU temperature before starting. |
| Temperature | HP WMI fallback for CPU and GPU, NVIDIA NVML preferred for GPU. Optional PawnIO EC reads are confined to the 8E5F Victus 15-fb3 family. |
| Keyboard | Single-zone or four-zone RGB requires a supported HP WMI keyboard type, brightness state and repeatable colour table. Per-key HID and fixed-colour keyboards are unsupported. |
| Battery cap | Requires a recognized running hp-charge-limit-rs service and the HP gaming WMI interface. |
| OMEN key | Requires the supported HP key event. Ctrl+Alt+P is an alternative. |

Open **Details** for the board, reported model, thermal policy, zone count and EC access status. Windows may return a series name instead of a retail model number. The firmware can accept commands without sustaining the requested performance level. The app checks fan state and Windows plan selection. It does not override OEM timers, power limits or firmware protections.

Ultra requests Balanced if a temperature is missing, CPU reaches 95 °C, GPU reaches 87 °C or max fan confirmation disappears. Avoid running multiple hardware control apps together. On unrecognized boards, firmware fan controls remain disabled.

## Getting started

The beta installer predates the Eco and theme updates on the main branch. Download **OmenXtreme-3.4.0-Setup.exe** and the SHA-256 file from the [v3.4.0-beta.1 pre-release](https://github.com/kAi-Xin-02/OmenXtreme/releases/tag/v3.4.0-beta.1). Verify the installer in PowerShell before opening it.

    Get-FileHash .\OmenXtreme-3.4.0-Setup.exe -Algorithm SHA256

Compare the result with the published checksum. If it matches, run the installer as the Windows account that will use the app. The unsigned installer needs administrator approval to install under Program Files and create two elevated scheduled tasks. It creates desktop and Start shortcuts. It does not install drivers, PawnIO modules or a battery service.

### Controls

- Press the OMEN key to reopen a closed dashboard. When open, it cycles available modes. Ctrl+Alt+P also cycles modes. A bottom-centre overlay identifies the applied mode.
- Select Left, Centre, Right, WASD or All before choosing a preset or custom colour. Brightness and animation timing affect the entire keyboard. Spectrum temporarily replaces the palette. Static restores it.
- Click Lights Off and Lights On to toggle brightness. Restore Colour returns to the controller's startup lighting.
- Green means below 50 °C. Orange extends up to the red threshold of 85 °C CPU or 80 °C GPU. These colours are display preferences.
- Maximize on a wide screen to see the last 36 readings.
- Before uninstalling, choose Restore & exit from the tray to restore the saved plan and lighting. Remove Omen Xtreme from Windows Installed Apps. Third-party services, saved settings and generated power plans are retained.

## Build

Use Windows x64, stable Rust GNU, MinGW-w64 with windres and gcc on PATH, and NSIS 3. Run these commands from the source root.

    cargo fmt --check
    cargo test --release --locked
    cargo build --release --locked
    makensis setup.nsi

The overlay test briefly displays a sample profile. Test releases on a separate machine before distributing. Attach the matching source to binary releases. See LICENSE.md and THIRD-PARTY-NOTICES.txt for attribution. This is an independent project unaffiliated with HP.


## Project structure

| Source | Responsibility |
| --- | --- |
| [policy.rs](src/policy.rs) | Board matching, exclusions and thermal command selection |
| [hp.rs](src/hp.rs) | Firmware interface, Windows power plans and restore operations |
| [worker.rs](src/worker.rs) | Hardware requests, temperature polling and cooling checks |
| [zones.rs](src/zones.rs) | Keyboard table layout and colour encoding |
| [ivory.rs](src/ivory.rs) | Dashboard controls and temperature history |
| [background.rs](src/background.rs) | Tray controller and dashboard messages |

## Contributing

For a compatibility report, include the series name, four-character board ID, BIOS revision, thermal policy, keyboard zone count and what failed. Remove serial numbers, usernames and device IDs. Include the observed behaviour after returning to Balanced. New hardware profiles need a matching firmware reference, tests for unknown replies and physical validation.

## Acknowledgments

Protocol references include [OmenCore](https://github.com/theantipopau/omencore), [OmenMon](https://omenmon.github.io/hardware) and [HP WMI](https://github.com/TUXOV/hp-wmi-fan-and-backlight-control). See [third-party notices](THIRD-PARTY-NOTICES.txt) and the [license](LICENSE.md).
