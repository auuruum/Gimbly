# Camera settings on Linux

## Source and method

2026-12-22. Black-box run of Gimbly's own probe
(`gimbly --probe --gimbal DIR STEP ...`) on the owner's camera, with
`v4l2-ctl` reading the standard controls from a second process. Gimbly was
the only app using the camera. The snapshots stayed outside the repository
and were deleted.

## Setup

- Camera: OBSBOT Tiny 3 Lite, USB `3564:ff04`, firmware `6.5.11.1` (read by
  the probe).
- OS: CachyOS Linux 7.3.9, 1080p30 MJPEG. The probe has no window, so this
  says nothing about Wayland or X11. The virtual camera was not running.

## Observed

- Every step below finished without an error and the status showed the new
  value: HDR; Focus (auto, Global/Face, manual 10 and 90); Exposure (auto,
  Global/Face, 1/240 and 1/2000 s, ISO 800 and 6400, compensation, ISO
  limits, curve); Anti-Flicker 50/60 Hz; White Balance (3000 K, 5000 K, R/B
  gains, shift); Image; Human Tracking Single/Group; Auto Zoom; Tracking
  Speed; Zone Tracking switch; Voice and Hand modes with their range and
  hand; Sound Source; Device Sleep; Voice Control (language, locator, one
  command); Audio Mode; microphone during sleep; Mirror; Reversed; Status
  Light; Reset.
- Frame averages changed as expected: darker at ISO 800 than at 6400, bluer
  at 3000 K, redder with R gain 200, no color at Saturation 0.
- With the camera asleep, `v4l2-ctl` read 25536 (`0x63c0`) for brightness,
  contrast, saturation, hue and sharpness. After the camera woke and
  streamed, Gimbly could still not read the four Image values, and
  brightness still read 25536.
- After Gimbly wrote the four Image values they read back correctly, also
  while the camera slept. Brightness, never written, stayed at 25536.
- One of seven probe runs that ended with `sleep` got no snapshot of the
  sleep picture within two seconds. The other six did.

## Inferred

- Linux's `uvcvideo` keeps the first answer to a control read and repeats
  it until the control is written or the device is attached again. One read
  from a sleeping camera therefore left the Image section without values.
  Gimbly now reads the Image values only while the camera reports awake.

## Unknown

- Whether another app that reads the controls of a sleeping camera can still
  cause this. Gimbly cannot clear the kernel's value without writing.
- Whether the camera can answer with garbage just after it reports awake.
- Why the one sleep snapshot was missing.

## Tests

- `camera::control::tests::sleeping_camera_is_not_asked_for_image_values`
  uses a fake camera that repeats its first answer.
- Still to check on hardware: replug the camera, let it sleep, start Gimbly,
  resume, and see that the Image section shows values.
