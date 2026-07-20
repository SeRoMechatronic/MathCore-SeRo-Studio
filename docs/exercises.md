# The seven exercises

A graded ladder: each exercise adds exactly one concept — thresholds, then
dynamics, then internal state, then real sensors and closed-loop control. All
seven were exported from a block-diagram model, converted to firmware with no
hand-written code, flashed onto the physical board, and exercised while
recording a 50 Hz session (see [`sessions/`](../sessions/)). For each one,
this page shows the model structure, the model in the openSeRo MBD editor, and
[MathCore SeRo-Studio](../sero-studio/) replaying the recorded hardware
session.

## 1. WolfLeds

*The potentiometer lights a 4-LED bar through four thresholds.*

| | |
|---|---|
| **Concept** | Inputs, outputs, comparators, and threshold logic |
| **Model** | `pot -> CompareToConst at 0.2 / 0.4 / 0.6 / 0.8 -> four LEDs` |
| **Hardware** | Potentiometer A0 and LEDs D3, D6, D9, D10 |

<img src="../figs/diagrama_WolfLeds.png" width="420"> <img src="../figs/gui_WolfLeds.png" width="420">
<img src="../figs/studio_WolfLeds.png" width="640">

**Measured evidence.** The knob was swept repeatedly across its range. LED
activation fractions were 0.57 / 0.44 / 0.32 / 0.16, preserving the expected
monotonic ordering as the thresholds increase.

`firmware/wolfleds_se_pico2w.uf2` · `sessions/mathcore_wolfleds_175207.csv`

---

## 2. WolfFan

*A rate-limited fan command demonstrates actuator shaping and soft-start behaviour.*

| | |
|---|---|
| **Concept** | Rate limiting, saturation, PWM, and transient response |
| **Model** | `pot -> RateLimiter (±0.5/s) -> Saturation [0,1] -> fan` |
| **Hardware** | Potentiometer, mini-fan, and four LED power indicators |

<img src="../figs/diagrama_WolfFan.png" width="420"> <img src="../figs/gui_WolfFan.png" width="420">
<img src="../figs/studio_WolfFan.png" width="640">

**Measured evidence.** The fan command follows the potentiometer through
visibly bounded ramps rather than instantaneous jumps. Session means agree to
three decimals: fan 0.580 and pot 0.579.

`firmware/wolffan_se_pico2w.uf2` · `sessions/mathcore_wolffan_175304.csv`

---

## 3. WolfServos

*One potentiometer produces three behaviours: direct, filtered, and mirrored servo motion.*

| | |
|---|---|
| **Concept** | Parallel signal paths, discrete filtering, and inversion |
| **Model** | `servo1 = pot;  servo2 = low-pass(pot);  servo3 = 1 - pot` |
| **Hardware** | Potentiometer and three servo outputs |

<img src="../figs/diagrama_WolfServos.png" width="420"> <img src="../figs/gui_WolfServos.png" width="420">
<img src="../figs/studio_WolfServos.png" width="640">

**Measured evidence.** The recorded paths show immediate, smoothed, and
inverted responses. At session level, mean(servo3) = 0.509 and
1 - mean(pot) = 0.509.

`firmware/wolfservos_se_pico2w.uf2` · `sessions/mathcore_wolfservos_175455.csv`

---

## 4. WolfDimmer

*Two buttons increment or decrement an internal state that drives the fan and LED bar.*

| | |
|---|---|
| **Concept** | Discrete state, accumulation, feedback, and saturation |
| **Model** | `buttons -> signed increment -> UnitDelay feedback -> Saturation [0,1]` |
| **Hardware** | Buttons D7/D8, fan, and four LEDs |

<img src="../figs/diagrama_WolfDimmer.png" width="420"> <img src="../figs/gui_WolfDimmer.png" width="420">
<img src="../figs/studio_WolfDimmer.png" width="640">

**Measured evidence.** Alternating button holds produce the expected ramps
and pauses. The recorded fan command lies on the internal level signal
throughout the session.

`firmware/wolfdimmer_se_pico2w.uf2` · `sessions/mathcore_wolfdimmer_175601.csv`

---

## 5. WolfClima

*A sensor-based thermostat structure maps a 20–40 °C setpoint to proportional fan action.*

| | |
|---|---|
| **Concept** | Sensing, setpoint generation, error, proportional action, and saturation |
| **Model** | `setpoint = 20 + 20*pot;  fan = clamp(0.2*(T - setpoint), 0, 1)` |
| **Hardware** | AHT10 temperature sensor, potentiometer, fan, and LEDs |

<img src="../figs/diagrama_WolfClima.png" width="420"> <img src="../figs/gui_WolfClima.png" width="420">
<img src="../figs/studio_WolfClima.png" width="640">

**Measured evidence.** At the final recorded sample, T = 33.9 °C and
setpoint = 30.4 °C. The recorded fan command is 0.69, within 0.01 of the 0.70
value obtained from the proportional law using the displayed rounded values.

`firmware/wolfclima_se_pico2w.uf2` · `sessions/mathcore_wolfclima_175923.csv`

---

## 6. WolfRadar

*Ultrasonic distance is mapped to a servo indicator while LEDs mark proximity bands.*

| | |
|---|---|
| **Concept** | Physical units, scaling, saturation, and less-than thresholds |
| **Model** | `servo = clamp(distance_cm / 100, 0, 1);  LED bands at 40 / 30 / 20 / 10 cm` |
| **Hardware** | HC-SR04, servo, and four LEDs |

<img src="../figs/diagrama_WolfRadar.png" width="420"> <img src="../figs/gui_WolfRadar.png" width="420">
<img src="../figs/studio_WolfRadar.png" width="640">

**Measured evidence.** Recorded distance spans 2.7 to 141 cm. At 8.5 cm, the
servo command is 0.085, matching the implemented distance-to-command mapping.

`firmware/wolfradar_se_pico2w.uf2` · `sessions/mathcore_wolfradar_180212.csv`

---

## 7. WolfNivel

*An IMU-to-servo demonstrator converts measured tilt into a normalized servo command.*

| | |
|---|---|
| **Concept** | Inertial sensing, affine conditioning, absolute value, and thresholds |
| **Model** | `servo = clamp((accel_x + 1) / 2, 0, 1);  LEDs indicate \|accel_x\|` |
| **Hardware** | BMI160 accelerometer, servo, and four LEDs |

<img src="../figs/diagrama_WolfNivel.png" width="420"> <img src="../figs/gui_WolfNivel.png" width="420">
<img src="../figs/studio_WolfNivel.png" width="640">

**Measured evidence.** The final recorded sample closes the affine mapping to
three decimals: x = −0.411 g gives servo = 0.294. This validates the mapping;
closed-loop stabilization is not claimed.

`firmware/wolfnivel_se_pico2w.uf2` · `sessions/mathcore_wolfnivel_180500.csv`

---

For the validation protocol behind these numbers and the full technical
write-up, see the companion PDF report (available on request).
