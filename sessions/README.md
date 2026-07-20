# Recorded hardware sessions

Seven CSV files, one per exercise, captured from the physical Wolfram MathCore
board through MathCore SeRo-Studio at a 50 Hz telemetry rate. This is the
evidence behind the "measured evidence" paragraph of each exercise in
[`docs/exercises.md`](../docs/exercises.md) — not simulation output.

| File | Exercise | Samples | Duration |
|---|---|---|---|
| `mathcore_wolfleds_175207.csv` | WolfLeds | 1 810 | 36.2 s |
| `mathcore_wolffan_175304.csv` | WolfFan | 4 226 | 84.5 s |
| `mathcore_wolfservos_175455.csv` | WolfServos | 2 738 | 54.7 s |
| `mathcore_wolfdimmer_175601.csv` | WolfDimmer | 3 522 | 70.4 s |
| `mathcore_wolfclima_175923.csv` | WolfClima | 4 145 | 82.9 s |
| `mathcore_wolfradar_180212.csv` | WolfRadar | 3 205 | 64.1 s |
| `mathcore_wolfnivel_180500.csv` | WolfNivel | 3 379 | 67.6 s |

Format: a header row (`t,<signal1>,<signal2>,...`) followed by one row per
sample — a timestamp in seconds plus one column per signal, in the exercise's
publication order (see the per-exercise wiring note in
[`docs/exercises.md`](../docs/exercises.md)).

## Replaying a session

MathCore SeRo-Studio can reopen any of these files in the same dashboard used
for a live board, so a run can be reviewed without hardware attached:

```
mathcore_studio --replay sessions/mathcore_wolfclima_175923.csv --demo WolfClima --window 60
```

`--window` sets how many seconds are visible on the rolling plot;
`--tmax <seconds>` optionally clips the replay to a leading segment of the
recording. Run from the repository root, or adjust the path to the CSV
accordingly.
