# Firmware Version (More tab)

## Source and method

2026-12-16, 14:40-14:41. Claude Code closed Gimbly and OBSBOT Center,
started a USB capture (USBPcap, snap length 512, camera at address 1 on
`\\.\USBPcap4`), then started OBSBOT Center, opened the More tab and
scrolled to the Firmware Version row. *Vers. Info* was clicked, the row was
right-clicked and hovered. *Update* and *Upgrade Guide* were not clicked:
Gimbly will not write firmware. The capture stays outside the repository
and was decoded with our own script. No OBSBOT file or process was
inspected.

14:42 Gimbly was checked in the running app, OBSBOT Center closed.

## Setup

- Camera: OBSBOT Tiny 3 Lite, USB `3564:ff04`, firmware `6.5.11.1` (shown
  on the More tab).
- Official app: OBSBOT Center `v2.0.17.532` (not reread).
- OS: Windows 10 Pro 19045.

## Observed: UI

- The last card of the More tab, above Feedback: *Firmware Version* on top,
  below it `v6.5.11.1`, *Vers. Info* and *Upgrade Guide* links, and an
  *Update* button on the right.
- *Vers. Info* opens a small dialog titled *update* with the release notes
  of the installed firmware ("1. Fixed known bugs") and an OK button. No
  camera traffic matched it, so the notes come from the app or the network,
  not from the camera.
- Right-click and hover on the row do nothing.

## Observed: USB

Right after OBSBOT Center starts, a framed read on selector 2:

- Request: flags `01`, destination `0d`, command `08 04`, no data.
- Reply: flags `29`, source `0d`, command `08 04`, 8 bytes of data
  `01 0b 05 06 00 00 00 00`.

The bytes `06 05 0b 01` are 6, 5, 11, 1: the version shown in the UI, last
part first. The same four bytes also appear inside the 34-byte reply to
command `48 19` to `0d`, read just after (`13 00 13 02 01 0b 05 06`, then
zeros).

Before it, OBSBOT Center reads command `08 18` from `0d` (24 bytes, all
zero) and afterwards writes `c8 18` to `0d` with no data.

## Inferred

- Destination `0d` is a system or device-info part of the camera.
- `08 04` is the firmware version read; the four trailing zero bytes are
  unused on this firmware.

## Unknown

- What `08 18`, `48 19` and `c8 18` mean, and where the model string
  (`OAB-2305-CW`) and serial number in the Device List come from: no
  ASCII of either appeared in this capture.
- Whether other models answer `08 04` the same way.

## Gimbly

Reads `08 04` from `0d` once when the camera connects (retried with the
other start-up reads if the camera does not answer) and shows
*Firmware Version* `v6.5.11.1` at the bottom of the More tab. No
*Update*, *Vers. Info* or *Upgrade Guide*: Gimbly does not write firmware
and has no release notes for it.

Checked 2026-12-16 in the running debug build on the Tiny 3 Lite: the
row showed `v6.5.11.1`, the same as OBSBOT Center.

## Test

`camera::vendor::tests::reads_firmware_version` decodes the captured reply.
