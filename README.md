<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo/gimbly-logo-dark.svg">
    <img src="assets/logo/gimbly-logo-light.svg" alt="Gimbly" width="420">
  </picture>
</p>

# Gimbly

A free, open-source desktop app for controlling OBSBOT webcams on Linux,
Windows, and macOS: gimbal, zoom, presets, sleep/wake, and more. Written in
Rust with egui.

**Unofficial.** Gimbly is not made, approved, or supported by OBSBOT or Remo
Tech.

<p align="center">
  <img src="docs/images/console.png" alt="Console tab with high-fps recording and AI tracking controls" width="240">
  <img src="docs/images/gimbal.png" alt="Console tab with presets, the gimbal joystick, zoom and field of view" width="240">
  <img src="docs/images/image.png" alt="Image tab with HDR, focus and exposure controls" width="240">
</p>

<details>
<summary>Software Settings</summary>
<p align="center">
  <img src="docs/images/settings.png" alt="General page of the Software Settings window" width="640">
</p>
</details>

## Supported webcams

| Camera | 🪟 Windows | 🐧 Linux | 🍎 macOS |
| :--- | :---: | :---: | :---: |
| 📷 **OBSBOT Tiny 3 Lite** | ✅ | ✅ | ❔ |
| 📷 Other OBSBOT models | ❔ | ❔ | ❔ |

### 📷 OBSBOT Tiny 3 Lite

| Feature | 🪟 Windows | 🐧 Linux | 🍎 macOS |
| :--- | :---: | :---: | :---: |
| 🕹️ Gimbal joystick and drag-to-turn | ✅ | ✅ | ❔ |
| 🎯 Gimbal reset | ✅ | ✅ | ❔ |
| 🔍 Zoom 1×–4× | ✅ | ✅ | ❔ |
| 🖼️ Field of view (Wide / Medium / Narrow) | ✅ | ✅ | ❔ |
| 📌 Presets | ✅ | ✅ | ❔ |
| 💤 Sleep / wake | ✅ | ✅ | ❔ |
| 🎥 Virtual camera | ✅ | ✅ | ❔ |
| 🤖 AI tracking (human, object, zone, sound) | ✅ | ❔ | ❔ |
| 🎨 Image settings (HDR, focus, exposure, white balance, image) | ✅ | ❔ | ❔ |
| ✋ Gesture and voice control, audio | ✅ | ❔ | ❔ |
| ⏺️ High-fps recording | ✅ | ❔ | ❔ |
| ⌨️ Global hotkeys | ✅ | ❔ | ❔ |

✅ tested on real hardware · ❔ not tested yet

### 🍎 macOS: help wanted

macOS support is **unfinished**. The code is written and builds in CI, but
nobody has run it on a Mac yet, so expect to find things that need fixing.
The maintainer has no Mac, so this part needs contributors.

If you have a Mac, you can help with any of these:

- Build Gimbly from source, start it, and report what works and what breaks.
- Check the preview, gimbal, zoom, and image controls with a real camera.
- Fix what you find and open a pull request.
- Test the virtual camera. It needs a signed system extension, which
  requires an Apple Developer account. The rest of the app does not.

Start with the [macOS build steps](CONTRIBUTING.md#macos), then open an
[issue](https://github.com/auuruum/Gimbly/issues) or a pull request.

Full test results are in [docs/devices.md](docs/devices.md). Tried another
camera? See [CONTRIBUTING.md](CONTRIBUTING.md#tested-a-camera). To add
support for your model, follow [docs/adding-a-camera.md](docs/adding-a-camera.md).

## Install

Gimbly is source code only: there are no ready-made downloads. Building it
needs [Git](https://git-scm.com) and stable [Rust](https://rustup.rs) 1.95 or
newer. On Windows, Rust also needs the Visual Studio C++ Build Tools, which
its installer offers to set up. On Linux, first install the
[Wayland development libraries](CONTRIBUTING.md#linux-wayland-and-x11).

```sh
git clone https://github.com/auuruum/Gimbly.git
cd Gimbly
cargo dev
```

`cargo dev` builds everything in release mode and starts Gimbly. The program
is then in `target/release`. Close OBSBOT Center and other apps that use the
camera first. Linux desktop integration and macOS steps are in
[CONTRIBUTING.md](CONTRIBUTING.md#build-and-run).

## Status

Capture backends use Media Foundation on Windows,
V4L2 on Linux and AVFoundation on macOS. Linux supports native Wayland
and X11. Virtual camera setup uses DirectShow on Windows, v4l2loopback on
Linux and a signed Core Media I/O system extension on macOS.

On Linux, click **Virtual Camera** and approve the first-time driver setup
when prompted. Once the icon lights up, choose **Gimbly Virtual Camera** in
your video app. See [Linux setup](CONTRIBUTING.md#linux-wayland-and-x11) for the driver and
terminal instructions. To see the tracking box in the preview, install the
udev rule described there so Gimbly can read the camera's serial port.

Live preview, rotate and mirror, snapshots, camera controls and Software
Settings share the same app interface. Buttons that are greyed out in the
app are not implemented yet. See [CONTRIBUTING.md](CONTRIBUTING.md#build-and-run)
for setup and [docs/devices.md](docs/devices.md) for hardware verification.

## How it is built

Gimbly is a clean-room implementation: we observe how the official app and the
camera behave, write that down in our own words in
[docs/clean-room](docs/clean-room/README.md), and implement it from scratch.
No OBSBOT code, SDK, assets, or documentation are used, and no OBSBOT software
is decompiled. This lowers the risk of copying; it is not a legal guarantee.

## Contributing

Build instructions and the contributor guide are in
[CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT — see [LICENSE](LICENSE).
