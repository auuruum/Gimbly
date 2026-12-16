# What OBSBOT Center has and Gimbly does not

Comparison of OBSBOT Center v2.0.17.532 (Tiny 3 Lite, firmware 6.5.11.1)
with Gimbly `main` on 2026-12-03. The observations are in
[clean-room/2026-12-03-obsbot-center-feature-audit.md](clean-room/2026-12-03-obsbot-center-feature-audit.md).
Every camera-side item still needs its own USB capture and clean-room note
before it is built.

## Already in Gimbly

Gimbal joystick with Coarse/Fine and Gimbal Speed, preview drag, zoom, field
of view, Reset, presets, sleep/wake, Human Tracking (Single/Group), Auto Zoom,
Zone Tracking, Sound Source, Object Tracking, Tracking Speed, AI composition
lines, Voice and Hand Tracking, HDR, Focus, Exposure with ISO limits,
Anti-Flicker, White Balance, Image, Device Sleep with sleep pictures, Gesture
Control, Voice Control, Audio, Mirror, View and Gimbal Reversed, Indicator
Status, high-fps recording, snapshot, preview window with rotation and mirror,
virtual camera, Software Settings (Device Management, Output, Global Hotkeys,
General), Close the Software, Starts Automatically, Sticky on Top.

## Missing: talks to the camera (worth doing)

| # | Feature | Where in OBSBOT Center | Gimbly today | Notes |
| --- | --- | --- | --- | --- |
| 1 | **Firmware version and device info** (model, firmware; serial optional) | Device Management `…`, More tab → Firmware Version | firmware shown on the More tab since 2026-12-16; model string and serial not shown | Read-only. The model string and serial were not found in the start-up capture yet. |
| 2 | **Device Initial State** (power-on gimbal position and zoom, Zero button, optional power-on tracking, AI mode, focus, exposure, WB, image values) | More tab, top | missing | Needs captures of *Done* with each checkbox. Probably stored on the camera. |
| 3 | **Direct Phone Connection** switch | More tab | missing | Changes how the camera presents itself; capture and test carefully (camera may re-enumerate). |
| 4 | **Lock: disable all gestures and voice at once** | Lite Mode preview bar | missing | Probably several existing writes in a row; check with a capture whether it is one message. |
| 5 | **Hotkeys that are listed but disabled** | Settings → Global Hotkeys | 15 of 30 work | Not working yet: PiP1/2, Gimbal up/down/left/right, AI lock, Upper Body, Close-up, Headless, Lower Body, Group, Hand Tracking, Desk Mode, Whiteboard. The camera commands for most already exist in Gimbly. |
| 6 | **Hotkeys Gimbly does not list** | same | missing | Device Status, View 65°/78°/86°, Full Body, Voice Tracking, Tracking Speed Slow/Standard/Fast, Single Subject, Start/Stop Preview / ISO / High Frame Rate Recording. Gimbly's list also has Snapshot, Desk Mode and Whiteboard, which this OBSBOT Center version does not show for the Tiny 3 Lite. |
| 7 | **Feedback / Export Log** | More tab, General Settings | Software Log disabled | Gimbly-side log file and an "open folder" button are enough; no OBSBOT service. |

## Missing: app-only, reasonable for Gimbly

| # | Feature | Gimbly today | Notes |
| --- | --- | --- | --- |
| 8 | **Normal (preview) recording** with Video Encoding, Recording Bitrate, Recording Format | buttons drawn, disabled | High-fps recording already writes files; extend it to the normal mode. Format list in OBSBOT: mp4, mov, flv, mkv. |
| 9 | **ISO Recording** (no effects, no re-encode, audio as separate WAV) | missing | Close to what Gimbly's high-fps path does. |
| 10 | **Microphone menu** in the preview bar | disabled | Mic selection and mute. |
| 11 | **OSC remote control** (UDP server, port 16284) | page drawn, disabled | Needs our own message list; do not copy OBSBOT's protocol document. |
| 12 | **Media Window Capture** switch | disabled | Windows `SetWindowDisplayAffinity`; macOS `sharingType`; on Wayland/X11 there is no equivalent, report that in the UI. |
| 13 | **Language** choice | English only | Russian first, since the owner uses it. |
| 14 | **Lite Mode** (single window: preview plus Image/More) | card drawn, disabled | Pure layout work over existing views. |
| 15 | **Product Tutorial** | disabled | A short in-app guide or a link to the README. |
| 16 | **Virtual Tracking** (send gimbal pose over UDP: target IP/port, position X/Y/Z, pan/tilt offset and reverse) | missing | Needs a gimbal angle read from the camera. Our own packet format, documented by us. |
| 17 | **Preview `ME` button** | disabled | Unknown function; find out first. |

## Missing: needs extra hardware or services (low priority)

| Feature | Why low |
| --- | --- |
| PiP (camera plus captured screen or window, two slots) | Large compositing feature, overlaps with OBS. |
| Remote Controller (OBSBOT hardware remote) | Needs the remote to test. |
| Add Device over Wi-Fi/hotspot, NDI/RTSP | Network camera models only. |
| Device slots 2–4 in daily use | Needs a second camera to test. |

## Not planned (OBSBOT services or heavy video effects)

Beauty (background blur and replacement, green screen, retouch, filters, eye
tracking), Overlay (image, video, clock), Loop, Avatar, Teleprompter, AI
Magic Notes, Cloud Storage, RTC Remote Interaction, Digital Exhibition,
Explore, account sign-in, in-app software update. Manual firmware upgrade and
factory reset stay out of Gimbly: they can brick or wipe the camera.

If any of these should still come, decide it separately; most are GPU video
effects or paid OBSBOT services and conflict with "stay light".

## Suggested order

1 → 5 → 8 → 2 → 4 → 3 → 6 → 13 → 14, then the rest. Items 1, 5 and 8 need no
new camera research or only a short capture; 2, 3 and 4 need a full
research loop.
