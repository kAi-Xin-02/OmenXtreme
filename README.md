<div align="center">
  <img src="docs/omen-xtreme.png" alt="Omen Xtreme falcon" width="92">
  <h1>Omen Xtreme</h1>
  <p>Power profiles, cooling and keyboard lighting for HP OMEN and Victus laptops.</p>
  <p>
    <img alt="3.4.0 beta 3" src="https://img.shields.io/badge/v3.4.0-BETA_3-ff914d?style=flat-square">
    <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1676ca?style=flat-square">
    <img alt="Rust and egui" src="https://img.shields.io/badge/Rust-egui-303848?style=flat-square&amp;logo=rust">
    <a href="LICENSE.md"><img alt="GPL 3.0 or later" src="https://img.shields.io/badge/license-GPL--3.0%2B-248769?style=flat-square"></a>
  </p>
  <p><a href="https://github.com/kAi-Xin-02/OmenXtreme/releases/tag/v3.4.0-beta.3"><strong>Download beta 3</strong></a> · <a href="#compatibility">Compatibility</a> · <a href="#build">Build</a> · <a href="https://github.com/kAi-Xin-02/OmenXtreme/issues/new">Report a device</a></p>
</div>

![Omen Xtreme dashboard showing power profiles, temperatures and four RGB zones](docs/dashboard.png)

*Dashboard preview with simulated telemetry and four-zone lighting. Available controls depend on the laptop.*

## Getting started

Download **OmenXtreme-3.4.0-Setup.exe** and the SHA-256 file from the [v3.4.0-beta.3 pre-release](https://github.com/kAi-Xin-02/OmenXtreme/releases/tag/v3.4.0-beta.3). Verify the installer in PowerShell before opening it.

    Get-FileHash .\OmenXtreme-3.4.0-Setup.exe -Algorithm SHA256

Compare the result with the published checksum. If it matches, run the installer as the Windows account that will use the app. The unsigned installer needs administrator approval to install under Program Files and create two elevated scheduled tasks. It creates desktop and Start shortcuts. It does not install drivers, PawnIO modules or a battery service.

## Battery limit

Omen Xtreme reads the stop and resume levels from [hp-charge-limit-rs](https://github.com/kralonur/hp-charge-limit-rs). If the service is running on a supported laptop, you can set the stop level from 50% to 99%. The dashboard shows whether Windows still reports charging. Lowering the limit won't drain a full battery. Unplug the laptop if you want the charge to drop.

**Beta 3** asks Windows to delay idle sleep while the laptop charges on AC. Leave the tray icon running. The screen can still turn off. The request ends when you unplug, charging stops, the battery goes above the limit or the percentage stops rising for ten minutes. You can turn this off under **Details**.

Closing the lid, choosing Sleep or connecting the charger while the laptop is asleep can still interrupt monitoring. The service checks periodically, so the battery may go slightly above the limit.

## Controls

Close the dashboard to leave the shortcuts active in the tray. The button next to **Restore Colour** switches themes. Choose **Details → Theme → System** to follow Windows.

Eco requests a 2 GHz CPU ceiling on AC and battery. On supported Windows 11 builds, Eco turns Energy Saver on and the other profiles turn it off. Actual clock speeds depend on the laptop.

- Press the OMEN key to reopen a closed dashboard. When open, it cycles available modes. Ctrl+Alt+P also cycles modes. A bottom-centre overlay identifies the applied mode.
- Select Left, Centre, Right, WASD or All before choosing a preset or custom colour. Brightness and animation timing affect the entire keyboard. Spectrum temporarily replaces the palette. Static restores it.
- Click Lights Off and Lights On to toggle brightness. Restore Colour returns to the controller's startup lighting.
- Green means below 50 °C. Orange extends up to the red threshold of 85 °C CPU or 80 °C GPU. These colours are display preferences.
- Maximize on a wide screen to see the last 36 readings.
- Before uninstalling, choose Restore & exit from the tray to restore the saved plan and lighting. Remove Omen Xtreme from Windows Installed Apps. Third-party services, saved settings and generated power plans are retained.

## Compatibility

The profile tests cover 119 board IDs. Hardware checks so far cover a Victus 15-fb3xxx (8E5F). Check **Details** before relying on a particular control.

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
| [charge.rs](src/charge.rs) | Charge service settings, battery state and idle sleep |
| [background.rs](src/background.rs) | Tray controller and dashboard messages |

## Contributing

For a compatibility report, include the series name, four-character board ID, BIOS revision, thermal policy, keyboard zone count and what failed. Remove serial numbers, usernames and device IDs. Include the observed behaviour after returning to Balanced. New hardware profiles need a matching firmware reference, tests for unknown replies and physical validation.

## Acknowledgments

Protocol references include [OmenCore](https://github.com/theantipopau/omencore), [OmenMon](https://omenmon.github.io/hardware) and [HP WMI](https://github.com/TUXOV/hp-wmi-fan-and-backlight-control). See [third-party notices](THIRD-PARTY-NOTICES.txt) and the [license](LICENSE.md).
