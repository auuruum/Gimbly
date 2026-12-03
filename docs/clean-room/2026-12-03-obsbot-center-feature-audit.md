# OBSBOT Center feature audit (whole UI walk-through)

- **Source and method:** observation of the official app's UI only. Every
  window, toolbar button, settings page, dropdown and `?` help icon was
  clicked or hovered with Computer Use and the result was written down in our
  own words. No USB capture was taken in this session; nothing below
  describes wire traffic. No OBSBOT file or process was inspected.
- **Date:** 2026-12-03.
- **Setup:** OBSBOT Tiny 3 Lite (device model string `OAB-2305-CW`), firmware
  6.5.11.1, UVC connection. OBSBOT Center v2.0.17.532 on Windows 10 Pro
  22H2 (19045). Pro Mode, and Lite Mode for one restart.
- **Not clicked on purpose:** *Update* / *Software Update!* banner, *Manual
  Upgrade*, *Restore Factory Settings* / *Factory Reset*, account sign-in,
  *Get Started* on cloud services, *Activate* in RTC. These either write
  firmware, wipe the camera or need an account.
- **Side effects left behind:** one 4 s test recording
  (`%USERPROFILE%\Videos\2026-12-03 23-10-28.mkv`, made by the toolbar Record
  button). Everything else that was switched on (Lite Mode, mirror, rotation,
  Coarse/Fine, OSC, an Overlay clock, a PiP draft, Beauty mode) was switched
  back.

The gap list against Gimbly is in [feature-gaps.md](../feature-gaps.md).

## Main window, Pro Mode

### Title bar

Observed, left to right after the title:

| Icon (tooltip) | What it does |
| --- | --- |
| Digital Exhibition | Opens an OBSBOT web page in the default browser. |
| Explore | Opens an OBSBOT web page in the default browser. |
| Set | Opens *Software Settings* (see below). |
| Sticky on Top | Keeps the main window above others. |
| Minimize, Close | Standard. |

### Device area

- Account avatar ("Please log in" when signed out, name and a membership
  offer when signed in).
- Device slots **1 2 3 4**; slot 1 shows the camera name as tooltip, empty
  slots do nothing.
- **Add PiP1 / Add PiP2** open *PIP Editing*: a canvas with the camera picture
  and a captured desktop or window; right panel *Camera Output Selection*
  (slots 1–4) and *Screen Output Selection* (thumbnails of every monitor and
  open window). The canvas toolbar has fit/fill, align, flip, layer order,
  undo and delete. *Cancel* asks "Discard added content and exit?".
- A scrolling *Software Update!* banner with a close button.

### Toolbar, first row

| Tooltip | Observed |
| --- | --- |
| Video Preview | Opens the separate *Video Preview* window. |
| Sleep/Resume | Sleeps or wakes the camera. |
| Record (with ▾) | Starts a recording of the processed preview immediately. While recording the button turns into a red timer with pause and stop. The file went to the *Media File Location* as `YYYY-MM-DD HH-MM-SS.mkv`. The ▾ showed nothing in this session. |
| Virtual Camera | Opens the *Output* window (below). |
| Beauty | Opens the *Beauty* window (below). |
| Cloud Storage | Advert/onboarding for a paid cloud backup service. |
| Overlay | Opens the *Overlay* window (below). |
| More (▾/▴) | Shows or hides the second row. |

### Toolbar, second row (More)

| Tooltip | Observed |
| --- | --- |
| AI Magic Notes | Window with *Start Recording* (system audio + mic), *Screenshot Annotation* switch and *Audio Selection* (Audio Mixing). Recordings are uploaded to an OBSBOT cloud service for transcription and summaries. |
| Loop | Records a short clip and then plays it back in a loop as the camera feed; tips say it searches for similar start and end frames. |
| Avatar | Full-window AI avatar that replaces the person (Beta). |
| Teleprompter | Floating text window: save/open text, text colour, highlight, alignment, font, *Font Size*, *Background* opacity, *Countdown*, play and speed controls, always-on-top pin. |
| RTC Remote Interaction | Paid remote-control session service (trial timer, *Join Session*, *Create Session*). Closing asks "Exit RTC Remote Interaction?". |
| Remote Controller | Turns support for the OBSBOT hardware remote on or off (same as the switch in General Settings). |
| Global Hotkeys | Opens the hotkeys page. |
| OSC | Turns the OSC server on or off; the icon turns red while it is on. |

### Console tab

Already covered by earlier notes (high-fps recording, AI tracking, auto zoom,
zone tracking, sound source, object tracking, tracking speed, AI Mode,
presets, view and gimbal). New in this pass:

- **View and Gimbal** header has a **Coarse / Fine** button; it toggles the
  joystick between full and reduced speed.
- A **›** tab on the left of the joystick slides out a **Gimbal Speed**
  slider (Slow … Fast). Lite Mode shows the same slider with three marks:
  Slow, Med., Fast.
- Under the joystick: zoom slider with a number box (`1.00 x`),
  Wide / Medium / Narrow, Reset.

### Image tab

HDR, Focus, Exposure (with ISO upper and lower limit), Anti-Flicker,
White Balance (colour field with B-A and G-M), Image (Contrast, Saturation,
Sharpness, Hue). All already in Gimbly's notes.

### More tab

Top to bottom:

1. **Device Initial State** (new, see below).
2. Device Sleep, Gesture Control, Voice Control, Audio, Mirror Image,
   View and Gimbal Reversed, Indicator Status (all in earlier notes).
3. **Virtual Tracking** (new, see below).
4. **Direct Phone Connection** switch (on). Help text, paraphrased: if a
   computer or third-party app has trouble recognising the camera, turn this
   off so the camera uses the plain UVC protocol; with it off, phones may not
   be able to connect.
5. **Firmware Version** `v6.5.11.1` with *Vers. Info* and *Upgrade Guide*
   links.
6. **Feedback**, **Export Log**, **Manual Upgrade**, **Restore Factory
   Settings** (the last two not clicked).

#### Device Initial State

A dialog titled *Initial State* with a reset icon and a `?`:

- `?` text, paraphrased: the *zero position* is the gimbal's centre; the
  *initial position* is where the camera points at power-on, the zero position
  unless changed here.
- *Initial Position*: a joystick and a **Zero** button.
- *Zoom Initial…*: zoom slider with number box.
- *More Settings* (collapsed by default), each row with a checkbox that
  decides whether that value is applied at power-on: AI Human Tracking
  (Group/Single) with Auto Framing and Tracking Speed, AI Mode (Voice
  Tracking/…), Auto Focus and its mode, Auto Exposure with mode,
  compensation and ISO limits, Auto WB with the colour field, Contrast,
  Saturation, Sharpness, Hue.
- *Cancel* / *Done*. Cancelled in this session, nothing stored.

#### Virtual Tracking

A separate window: *Target IP Address* (`127.0.0.1`), *UDP Port* (`7001`),
*Virtual Camera Position (cm)* X / Y / Z, *Angle offset* Pan and Tilt each
with *Reverse*, reset icons and *Apply*.
Inferred: it streams the gimbal pose over UDP to a virtual-production tool.
Unknown: the packet format (nothing was sent with Apply in this session).

## Video Preview window

Title bar: `?`, Sticky on Top, full screen, minimise, maximise, close.

Bottom bar, left (tooltips appear on click, not on hover):

| Control | Observed |
| --- | --- |
| `16:9` | Opens *Software Settings → Output*. |
| `1080P 60 ▾` | Resolution. |
| CCW Rotate 90° / CW Rotate 90° | Rotates the preview picture. |
| Mirror Image | Mirrors the picture. |
| AI (frame) | Arms *Select object for tracking*; a banner with × appears at the top. |
| Grid | AI composition lines; without Human Tracking it shows "Enable Human Tracking first". |
| ME | Toggles red/grey. No visible change and no tooltip in this session. **Unknown** what it does. |

Bottom bar, right: record ▾, virtual camera, snapshot, open folder, beauty,
avatar, loop, overlay, microphone ▾ (same tools as the main toolbar).

## Output window

Two tabs:

- **Preview**: output picture, *Record* timer with folder button, *Start
  Virtual Camera*. Tip, paraphrased: beauty and overlay effects only reach
  other apps through the virtual camera.
- **ISO Recording**: *Resolution* (1080P 30 here), *Effect* Slow Motion /
  Normal (only during high frame rate), *Record*. Tip, paraphrased: no
  effects, no re-encoding; audio goes to a separate WAV, video to MP4.

## Beauty window

- *Mode Selection*: **Picture Quality Priority** / **Smoothness Priority**.
- *Background* tab: *Blur/Replace* (Blur switch, Blur Effect Native/Advanced
  — advanced needs an NVIDIA RTX 20-series GPU — Blur Level, Background
  Replacement) and *Remove Background* (Green Screen Enhancement: none, green,
  blue; tip says it is meant for PiP or virtual camera output).
- *Retouch*: No, Custom, Native, Classic, MAN presets.
- *Filters*: No, Nature, Fresh, Clear, Crystal, Film, Sheer, Pure, B&W, Soda.
- *More*: **Eye Tracking** (needs the NVIDIA AR SDK installed).

## Overlay window

Overlay preview, *Asset Management* switch, asset list with show/hide and
delete (delete asks to confirm), *Add Asset*: **Image**, **Video**, **Clock**.

## Software Settings

### Device Management

Device List (`?`), *Add Device*, table with lock column, No. 1–4, Device,
Name, Connection (`UVC`), IP, More `…`. The `…` popover shows *Device
Model*, *Serial Number* (with copy) and *Firmware Version*, plus *Manual
Upgrade* (not clicked). *Add Device* opens a wireless wizard: Wi-Fi or
Hotspot, with a Bluetooth reminder (for network models).

### Output

| Setting | Options seen |
| --- | --- |
| Resolution (recording / default virtual camera) | 4K 30, 1080P 60, 1080P 30, 720P 60, 720P 30 |
| Preview Mode | Landscape, Portrait |
| Video Encoding | Software Encoding, Hardware Encoding |
| Recording Bitrate | Low, High |
| Recording Format | mp4, mov, flv, mkv |
| Media File Location | folder picker |
| AI Notes File Cache Location | folder picker |

### Global Hotkeys

Master switch, *Universal Shortcut Key* group (restore and clear-all icons),
per-row restore and clear, *Revert / Clear / Apply*. Defaults seen:

| Action | Default |
| --- | --- |
| Turn On/Off Shortcut Keys | Alt+Shift+Z |
| Enable/Disable Virtual Camera | Alt+X |
| Device #1 … #4 | Alt+1 … Alt+4 |
| PiP1, PiP2 | Alt+5, Alt+6 |
| Gimbal Reset | Alt+R |
| Gimbal/View move up, down, left, right | Alt+arrows |
| Device Status | Alt+T |
| Zoom in, out, max, min | Alt+I, Alt+O, Alt+J, Alt+K |
| Start/Stop Preview Recording | Alt+S |
| Start/Stop ISO Recording | Alt+U |

Per-device group *Shortcut Key Device: Tiny 3 Lite*:

| Action | Default |
| --- | --- |
| Trigger preset position 1, 2, 3 | Alt+Q, Alt+W, Alt+E |
| View 65°, 78°, 86° | Alt+D, Alt+F, Alt+G |
| Full Body / Upper Body / Close-up / Headless / Lower Body (each toggles) | Alt+', Alt+-, Alt+[, Alt+=, Alt+. |
| Hand Tracking/Cancel | Alt+] |
| Voice Tracking/Cancel | Alt+Y |
| Tracking Speed Slow / Standard / Fast | Shift+S / Shift+D / Shift+F |
| Single Subject Track/Cancel, Group Track/Cancel | Shift+C, Shift+G |
| Start/Stop High Frame Rate Recording | Alt+A |

### OSC

Connection Type (UDP Server), Host, Receive Port `16284`, *OBSBOT OSC
Protocol → View*, TouchOSC example links and two *Open Folder* buttons for
sample TCP/UDP layouts.

### General Settings

Software Version with *Vers. Info* and *Privacy Policy*, *Update*; Product
Tutorial (*Guide*, *View Tutorial*); Language (English, Simplified and
Traditional Chinese, Japanese, German, Spanish, Korean, French, Russian,
Arabic, …); Global Hotkeys; Remote Controller (`?`: only for the OBSBOT
hardware remotes, keys may clash with other apps' shortcuts); Media Window
Capture (`?`: lets preview, output, beauty and audio windows be captured);
Close the Software (Fully Closed / Minimize); Starts Automatically; Software
Log (*Open Folder*); Software Mode (Lite / Pro, switching asks to restart).

## Lite Mode

One window: preview on the left, *Image / More* tabs on the right.

- Header: camera picture and name with ▾, status icons (gesture, tracking,
  …), *Power Off* / *Sleep*, *Close Preview*, and a hint box "How do I use the
  current video in another app?" (close the preview, pick the camera in the
  other app).
- Preview bar: 16:9, resolution, rotate CCW/CW, mirror, `?`; centre: Human
  tracking button, Voice Tracking ▾, Hand Tracking ▾ and a **lock**; right:
  record ▾, snapshot, virtual camera, folder, mic ▾.
- The **lock** asks "Disable all Gesture Control and Voice Control features at
  the same time?". While locked, the AI buttons show "Please unlock first".
- Image tab: Preset (three dropdowns), View and Gimbal (Gimbal Speed Slow /
  Med. / Fast, joystick, Manual Zoom), Beauty (switch, mode, Background /
  Retouch / Filters / More, Blur, Background Replacement), Image Adj. with
  **Std. / Pro**, then HDR, focus, exposure, anti-flicker, auto WB, image.
- More tab: Audio (Audio Input, Audio Mode, Microphone Status During Sleep,
  Disable Microphone), Device Sleep, Indicator Status, More Settings (View and
  Gimbal Reversed, Direct Phone Connection, Feedback, Export Log, Factory
  Reset, Manual Upgrade), Firmware Version.
- Lite settings popover: Language, Close Panel, Launch Minimized, Media File
  Location, Log / Guide / Tutorial, *Switch to Pro Mode*.

## Observed / inferred / unknown

- **Observed:** everything in the tables above, by clicking in the UI.
- **Inferred:** Virtual Tracking streams the gimbal pose over UDP; Device
  Initial State is stored on the camera (it lives under the device's More
  tab), not on the PC.
- **Unknown:** the `ME` preview button; the USB traffic of Device Initial
  State, Direct Phone Connection, the firmware-version read and the Lite
  lock; whether Remote Controller and OSC talk to the camera or only to the
  app. Each needs a USB capture before Gimbly implements it.
- Lite Mode showed *View and Gimbal Reversed* **on** while Pro Mode showed it
  **off** in the same session. Unknown whether that is the same setting.

## Test

UI walk-through only; no Gimbly code changed, so no test. Each feature taken
from this list gets its own dated note with USB evidence and tests.
