# Global Hotkeys: what each shortcut does

## Source and method

2026-12-16, about 14:50-15:20. Claude Code turned on OBSBOT Center's Global
Hotkeys switch (it was off) and sent each default shortcut as synthetic key
presses (`keybd_event`). It watched the result in the official app's
Console tab (screenshots kept outside the repository) and in camera frames
grabbed with `ffmpeg` from the camera's DirectShow device. Each shortcut was
pressed twice: once to start and once to cancel or switch. For held keys
the hold time was varied (60 ms, 1 s, 1.5 s, 3 s, 4 s). Afterwards the
switch was turned off again. No OBSBOT file or process was inspected and no
USB capture was taken, so the messages behind each shortcut are the same
ones Gimbly already sends for the matching panel control.

15:25-15:40 Gimbly was checked the same way in the running app, using a
separate settings folder.

## Setup

- Camera: OBSBOT Tiny 3 Lite, USB `3564:ff04`, firmware `6.5.11.1`.
- Official app: OBSBOT Center `v2.0.17.532` (not reread).
- OS: Windows 10 Pro 19045.

## Observed

- The default bindings are the ones listed in
  [2026-12-03-obsbot-center-feature-audit.md](2026-12-03-obsbot-center-feature-audit.md#global-hotkeys).
  Five of them use punctuation keys (`'`, `-`, `[`, `=`, `.`, `]`). Five use
  Shift as the only modifier (Shift + S, D, F, C, G).
- **Zoom in / Zoom out** act while held. A 60 ms tap changed nothing that
  could be seen. A 1 s hold zoomed in from 1.0× to about 2×, a 3 s hold
  further, and a 4 s hold reached about maximum. The official app's zoom
  slider did not follow these changes. Only the frames showed them.
- **Zoom max / Zoom min** jump to 4.00× and 1.00× at once.
- **Gimbal move up / right** act while held. A 2 s Up hold turned the
  camera to the ceiling, and a 100 ms Right tap moved it only a little. The
  movement stopped when the key was released.
- **Gimbal Reset** returned the camera to its home view and zoomed out from
  4× to 1×.
- **View 65°** selected *Narrow*. The 78° and 86° keys were not pressed.
  They are taken to be *Medium* and *Wide*.
- **Device Status** puts the camera to sleep ("Device is sleeping"), and a
  second press resumes it. Nothing else is shown.
- **Full Body / Upper Body / …** select that Auto Zoom button. Pressing the
  same key again goes back to *Off*. Pressing another one switches straight
  to it (Full Body → Upper Body). Human Tracking does not turn on.
- **Single Subject Track/Cancel** and **Group Track/Cancel**: the first press
  selects the mode. Group switches directly from Single. A second press of
  the same key turns Human Tracking off. During Hand Tracking, Single
  Subject switches to Single Mode.
- **Hand Tracking/Cancel** and **Voice Tracking/Cancel** start that AI mode,
  and a second press stops it.
- **Tracking Speed - Slow / Standard** select that speed. Fast was not
  pressed.
- **Start/Stop High Frame Rate Recording** starts the High-fps recording
  (timer runs, controls greyed), and a second press stops it.
- **Start/Stop Preview Recording** starts the toolbar's preview recording
  (timer in the toolbar), and a second press stops it.
- **Turn On/Off Shortcut Keys** showed no visible message.

## Inferred

- The held keys behave like holding the joystick or the zoom buttons. Gimbly
  sends the joystick's speed messages at full pull for the Gimbal Speed and
  Coarse/Fine setting. While a zoom key is held, the ratio changes by 1.0×
  per second.
- A shortcut toggles the same state as clicking the matching panel button.
  The Single/Group/Hand/Voice cancel rules match the Console tab's buttons.

## Unknown

- The exact gimbal speed and zoom rate of the official shortcuts. The frames
  were 2-4 per second and the camera was not read back.
- Whether the Close-up, Headless or Lower Body shortcuts do anything in
  Group Mode, where the panel disables those buttons. Gimbly shows a notice
  instead.
- What the "View move" half of the arrow shortcuts does on cameras without
  a gimbal.
- Start/Stop ISO Recording, PiP1/PiP2 and Enable/Disable Virtual Camera
  were not pressed. Gimbly has no Preview or ISO recording yet, so those
  rows stay disabled.

## Gimbly check (Windows 10 Pro 19045, same camera)

- Full Body, Single, Group, Hand Tracking and their cancels changed the
  Console tab the same way as in OBSBOT Center.
- Holding Zoom in for 1 s went from 1.00× to 2.01×. Holding Zoom out for
  0.5 s went to 1.48×.
- View 65° selected Narrow, and Zoom max went to 4.00×.
- Gimbal up/left/down moved the camera while the keys were held and
  stopped on release (frames from Gimbly's virtual camera). Reset returned
  it to the home view.
- Another app on this PC already owned Alt + R. Gimbly showed "Alt + R
  (Gimbal Reset) is already used by another app", so Reset was checked
  with Ctrl + Alt + R.

## Test

`settings::tests::defaults_match_the_observed_settings_page`,
`settings::tests::parses_and_prints_key_combos`,
`app::tests::held_gimbal_shortcuts_combine_into_one_direction`,
`app::tests::cancel_shortcuts_toggle_or_switch`, and on Linux
`hotkeys::imp::tests::uses_xdg_keysyms_instead_of_display_labels`.
