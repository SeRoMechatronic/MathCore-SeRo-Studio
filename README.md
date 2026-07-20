<div align="center">

# MathCore SeRo-Studio

**A dedicated desktop control center for the Wolfram MathCore board.**
Pick an exercise, flash it over USB with one click, watch it run.

[![License: MIT](https://img.shields.io/badge/license-MIT-2a78d6.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-2a78d6.svg)
![Board](https://img.shields.io/badge/board-Raspberry%20Pi%20Pico%202%20W-2a78d6.svg)

</div>

<p align="center">
  <img src="figs/gui_mathcore_studio.png" width="760" alt="MathCore SeRo-Studio — exercise catalog and live dashboard">
</p>

## What this is

Seven small control exercises — from a four-LED "hello world" to closed-loop
temperature control — drawn as block diagrams, exported to the FMI 3.0
standard, and turned into ready-to-flash firmware for the Raspberry Pi
Pico 2 W socket on the [Wolfram MathCore](https://www.wolfram.com/mathcore/)
board. **MathCore SeRo-Studio** is the application that ties it together: it
finds the board over USB, flashes the selected exercise without touching the
BOOTSEL button, and shows a live dashboard built specifically for that
exercise — virtual LEDs, servo dials, bars, and engineering-unit readouts —
plus a rolling plot, the board's own console, and one-click CSV recording.

This repository is the self-contained demonstration package: the desktop
application (source included, MIT-licensed), the seven ready-to-flash
firmware images, and seven CSV sessions recorded from the physical board, so
every measured claim in the accompanying report can be independently
replayed. It does **not** include the block-diagram editor (openSeRo MBD) or
the firmware generator (SeRo_CoSim) that produced these exercises — those are
separate, internal tools; see [Scope](#scope) below.

**Full write-up:** the technology, the validation method, and the measured
evidence for all seven exercises are covered in [`docs/exercises.md`](docs/exercises.md)
and a companion PDF report (available on request).

## Try it in a minute

1. **Download** this repository (Code → Download ZIP, or `git clone`).
2. **Build** the application (see [Building](#building) — a normal Rust
   toolchain is all it takes) or use a prebuilt binary from
   [Releases](../../releases) if one is published.
3. **Plug in** the MathCore board over USB.
4. **Run** `mathcore_studio` from the repository root, pick an exercise from
   the catalog on the left, and press **⚡ Flash & run**.

About ten seconds later the board's OLED shows the exercise's name and the
dashboard on the right goes live. No terminal, no BOOTSEL button, no file
copying. The interface toggles between English and Spanish with one click
(top-right of the catalog panel).

Don't have the board handy? Every exercise ships with a recorded session —
replay any of them in the same dashboard:

```
mathcore_studio --replay sessions/mathcore_wolfclima_175923.csv --demo WolfClima --window 60
```

## The seven exercises

| # | Exercise | Idea |
|---|---|---|
| 1 | **WolfLeds** | A potentiometer lights a 4-LED bar through four thresholds — the simplest possible clocked model. |
| 2 | **WolfFan** | A slew-rate limiter gives the fan a soft start instead of an instant jump. |
| 3 | **WolfServos** | One knob, three servos: direct, filtered, and mirrored — three lessons on one wire. |
| 4 | **WolfDimmer** | Two buttons integrate into an internal level with no analog input at all. |
| 5 | **WolfClima** | A real thermostat: the AHT10 measures temperature, the fan cools proportionally. |
| 6 | **WolfRadar** | Ultrasonic distance drives a servo needle and an LED proximity alarm. |
| 7 | **WolfNivel** | A one-axis electronic level: the IMU senses tilt, a servo counter-rotates. |

Each one is documented in full in [`docs/exercises.md`](docs/exercises.md):
its block diagram, the model in the openSeRo editor, and the recorded
hardware session replayed in SeRo-Studio — with the measured numbers that
confirm the model's behaviour on the real board.

<p align="center">
  <img src="figs/studio_WolfClima.png" width="380" alt="WolfClima session replay">
  <img src="figs/studio_WolfNivel.png" width="380" alt="WolfNivel session replay">
</p>

## How it works

```
openSeRo MBD  →  FMI 3.0 SE FMU  →  SeRo_CoSim  →  Pico firmware  →  MathCore board  →  SeRo-Studio
 block diagram   self-contained     firmware       model + I/O       pots · LEDs ·      flash · dashboard
   (.json)       C model + clock    generator        harness         fan · servos      CSV + replay
                                     (Rust)           (.uf2)          · sensors
```

Every exercise is exported as an **FMI 3.0 Scheduled Execution** FMU — the
variant of the FMI standard built for microcontrollers: the model advances in
fixed 50 Hz ticks, one activation per tick, with no numerical solver on the
board. Same inputs, same tick, same outputs, every time. A generator wraps
the exported model with a small I/O harness (sensor reads in, actuator writes
out) and produces the `.uf2` images in [`firmware/`](firmware/). This
repository packages the last two links of that chain — the firmware images
and the desktop application that flashes and monitors them — as a
self-contained demonstration.

## Repository layout

```
MathCore-SeRo-Studio/
├── sero-studio/         Rust source for the desktop application (MIT)
├── firmware/            7 ready-to-flash Pico 2 W images (.uf2)
├── sessions/            7 recorded 50 Hz hardware sessions (.csv)
├── figs/                block diagrams, editor screenshots, dashboard captures
└── docs/
    ├── exercises.md     all 7 exercises: model, diagram, measured evidence
    └── wiring.md        board pin mapping
```

## Building

Requirements: a Rust toolchain ([rustup.rs](https://rustup.rs)) and, to flash
over USB, [picotool](https://github.com/raspberrypi/picotool) — installed
automatically by the
[Raspberry Pi Pico VS Code extension](https://marketplace.visualstudio.com/items?itemName=raspberry-pi.raspberry-pi-pico),
or standalone under `~/.pico-sdk/picotool/`.

```
git clone https://github.com/SeRoMechatronic/MathCore-SeRo-Studio.git
cd MathCore-SeRo-Studio
cargo build --release --manifest-path sero-studio/Cargo.toml
./sero-studio/target/release/mathcore_studio.exe
```

Run it from the repository root (or copy the executable next to the
`firmware/` folder) so it can find the images to flash.

## Hardware

All seven exercises use the Raspberry Pi Pico 2 W socket on the MathCore
board: a potentiometer, two buttons, four LEDs, a fan driver, three servo
headers, an AHT10 + BMI160 on the I2C bus, an HC-SR04 ultrasonic sensor, and
the 0.91" OLED. Full pin mapping in [`docs/wiring.md`](docs/wiring.md).

## Scope

This repository is intentionally centered on **SeRo-Studio for MathCore**. It
provides everything needed to inspect the desktop application, flash the
seven exercises, run them on the board, and replay the recorded sessions —
without sharing the openSeRo MBD editor or the SeRo_CoSim firmware generator,
which remain separate internal tools. The validation status of each exercise,
the methodology, and its limits (this evidence validates functional
behaviour and end-to-end deployment; it is not a real-time certification) are
described in full in the accompanying report.

## License

The application source in [`sero-studio/`](sero-studio/) is MIT-licensed —
see [`LICENSE`](LICENSE). The firmware images and recorded sessions are
provided as-is for demonstration and reproducibility.

## Contact

Sebastián Rojas Rodríguez — University of the Basque Country (UPV/EHU),
research stay at Universidad Politécnica de Madrid (UPM).
sebastian.rojas@eu4m.eu
