# Firmware images

Seven prebuilt Raspberry Pi Pico 2 W images, one per exercise. Each is a
self-contained firmware: the model runs as a 50 Hz clocked partition with no
numerical solver on the microcontroller, reading the board's sensors into its
inputs and driving its actuators from its outputs.

| File | Exercise |
|---|---|
| `wolfleds_se_pico2w.uf2` | WolfLeds |
| `wolffan_se_pico2w.uf2` | WolfFan |
| `wolfservos_se_pico2w.uf2` | WolfServos |
| `wolfdimmer_se_pico2w.uf2` | WolfDimmer |
| `wolfclima_se_pico2w.uf2` | WolfClima |
| `wolfradar_se_pico2w.uf2` | WolfRadar |
| `wolfnivel_se_pico2w.uf2` | WolfNivel |

See [`docs/exercises.md`](../docs/exercises.md) for what each one does and
[`docs/wiring.md`](../docs/wiring.md) for the board pin mapping.

## Flashing

**One click, from MathCore SeRo-Studio** (recommended): open the app, pick the
exercise, press "Flash & run". It reboots the Pico over USB, loads the image,
and reconnects the live dashboard automatically — no BOOTSEL button.

**Manual fallback**: hold BOOTSEL while plugging in the Pico (it appears as a
USB drive), then copy the corresponding `.uf2` file onto it. The board reboots
on its own and starts running the exercise — standalone, with no PC attached.

Once flashed, the board keeps running the exercise at 50 Hz on its own; the PC
connection is only needed for the live dashboard, recording, or a manual
reset.
