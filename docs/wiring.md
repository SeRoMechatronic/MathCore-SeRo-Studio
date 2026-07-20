# Board wiring

All seven exercises use the Raspberry Pi Pico 2 W socket on the Wolfram MathCore
board. The table below is the exact pin mapping baked into the firmware images
in [`firmware/`](../firmware/).

| Resource | Pico pin | Used as |
|---|---|---|
| Potentiometer A0 (D26) | GP26 / ADC0 | analog input `pot`, normalized to 0..1 |
| Push-buttons D7, D8 | GP7, GP8 | digital inputs (up / down) |
| LEDs D3, D6, D9, D10 | GP3, GP6, GP9, GP10 | 4-level bar indicator |
| Motor header (D5) | GP5 (PWM, 2N2222 driver) | Grove mini-fan v1.1, duty 0..1 |
| Servo headers | GP11 / GP12 / GP13 | command 0..1 mapped to 0–180° |
| I2C header | SDA GP20, SCL GP21 | AHT10 (temperature/humidity) and BMI160 (6-axis IMU) |
| 0.91" OLED (SSD1306) | shared I2C bus | shows the running exercise's name at boot |
| HC-SR04 | TRIG GP4, ECHO GP17 | ultrasonic distance; **ECHO needs a 5 V → 3.3 V divider** |

Two notes worth calling out explicitly:

- The HC-SR04's ECHO line is a 5 V signal. It must go through a resistive
  divider before reaching the Pico's 3.3 V-rated GPIO.
- The OLED and both I2C sensors share the same two-wire bus on GP20/GP21. At
  boot, the firmware scans that bus and prints every device it finds to the
  console (visible in MathCore SeRo-Studio) — a one-glance way to catch a
  wiring mistake before it becomes a debugging session.

Not every exercise uses every resource — see [`docs/exercises.md`](exercises.md)
for the wiring note of each individual exercise.
