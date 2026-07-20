//! MathCore SeRo-Studio — dedicated control center for the Wolfram MathCore
//! board (Raspberry Pi Pico 2 W). Bilingual ES/EN (toggle button or `--lang en`).
//!
//! One window for the whole board cycle:
//!   1. CATALOG: the seven exercises (block-diagram models, already converted
//!      to firmware — see the repository root for the full walkthrough).
//!   2. ⚡ FLASH & RUN: sends the .uf2 to the Pico WITHOUT touching BOOTSEL
//!      (picotool reboots the board over USB, loads it and starts it). The
//!      board also prints the exercise's name on its 0.91" OLED.
//!   3. LIVE PANEL tailored to each exercise: virtual LEDs, servo gauges,
//!      bars, engineering-unit readouts, rolling plot, console, CSV recording.
//!
//! Run from the repository root (so it finds ../firmware/*.uf2):
//!   cargo run --release --manifest-path sero-studio/Cargo.toml
//! (append `-- --lang en` to start in English)
//!
//! Replay mode (review a recorded session without the board attached):
//!   mathcore_studio --replay ../sessions/mathcore_wolfclima_175923.csv \
//!                    --demo WolfClima --window 60

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write as _};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use crossbeam_channel::{bounded, Receiver};
use eframe::egui::{self, Color32, Pos2, RichText, Stroke, Vec2};

// ── SeRo palette ────────────────────────────────────────────────────────────
fn c_bg() -> Color32 { Color32::from_rgb(0x0d, 0x11, 0x17) }
fn c_panel() -> Color32 { Color32::from_rgb(0x16, 0x1b, 0x22) }
fn c_card() -> Color32 { Color32::from_rgb(0x21, 0x26, 0x2d) }
fn c_border() -> Color32 { Color32::from_rgb(0x30, 0x36, 0x3d) }
fn c_fg() -> Color32 { Color32::from_rgb(0xe6, 0xed, 0xf3) }
fn c_dim() -> Color32 { Color32::from_rgb(0x8b, 0x94, 0x9e) }
fn c_accent() -> Color32 { Color32::from_rgb(0x2f, 0x81, 0xf7) }
fn c_ok() -> Color32 { Color32::from_rgb(0x3f, 0xb9, 0x50) }
fn c_warn() -> Color32 { Color32::from_rgb(0xd2, 0x99, 0x22) }
fn c_err() -> Color32 { Color32::from_rgb(0xf8, 0x51, 0x49) }
const PLOT_COLORS: [Color32; 8] = [
    Color32::from_rgb(0x2f, 0x81, 0xf7), Color32::from_rgb(0x3f, 0xb9, 0x50),
    Color32::from_rgb(0xd2, 0x99, 0x22), Color32::from_rgb(0xf8, 0x51, 0x49),
    Color32::from_rgb(0x1b, 0xaf, 0x7a), Color32::from_rgb(0xdb, 0x6d, 0xdb),
    Color32::from_rgb(0xeb, 0x68, 0x34), Color32::from_rgb(0x8b, 0x94, 0x9e),
];

// ── Language ────────────────────────────────────────────────────────────────
// All UI strings as [ES, EN] pairs; indexed with `lang as usize`.

#[derive(Clone, Copy, PartialEq)]
enum Lang { Es = 0, En = 1 }

struct Ui2 {
    subtitle: [&'static str; 2],
    hint_start: [&'static str; 2],
    hint_selected: [&'static str; 2],  // with {} for the exercise name
    flash_btn: [&'static str; 2],
    connect_btn: [&'static str; 2],
    disconnect_btn: [&'static str; 2],
    disconnected: [&'static str; 2],
    window_s: [&'static str; 2],
    console: [&'static str; 2],
    no_pico: [&'static str; 2],
    live_on: [&'static str; 2],        // "{demo} live on {port}"
    flashing: [&'static str; 2],
    flashed: [&'static str; 2],
    picotool_err: [&'static str; 2],
    no_picotool: [&'static str; 2],
    no_uf2_dir: [&'static str; 2],
    missing: [&'static str; 2],
    recorded: [&'static str; 2],
}

const T: Ui2 = Ui2 {
    subtitle: ["Wolfram MathCore · Raspberry Pi Pico 2 W"; 2],
    hint_start: ["Selecciona un ejercicio y pulsa ⚡ Flashear y ejecutar",
                 "Select an exercise and press ⚡ Flash & run"],
    hint_selected: ["Ejercicio {} seleccionado — ⚡ para flashear y ver",
                    "Exercise {} selected — ⚡ to flash and watch"],
    flash_btn: ["⚡ Flashear y ejecutar", "⚡ Flash & run"],
    connect_btn: ["🔌 Conectar (ya flasheado)", "🔌 Connect (already flashed)"],
    disconnect_btn: ["⏹ Desconectar", "⏹ Disconnect"],
    disconnected: ["Desconectado", "Disconnected"],
    window_s: ["ventana (s)", "window (s)"],
    console: ["Consola de la placa", "Board console"],
    no_pico: ["✕ No veo la Pico por USB (VID 2E8A). ¿Conectada?",
              "✕ Can't see the Pico over USB (VID 2E8A). Is it plugged in?"],
    live_on: ["● {} en vivo por {}", "● {} live on {}"],
    flashing: ["⚡ Flasheando {}…", "⚡ Flashing {}…"],
    flashed: ["✅ Flasheado — la placa arranca; conectando…",
              "✅ Flashed — board is booting; connecting…"],
    picotool_err: ["✕ picotool: {} — alternativa: BOOTSEL + copiar el .uf2",
                   "✕ picotool: {} — fallback: BOOTSEL + copy the .uf2"],
    no_picotool: ["✕ picotool no encontrado en ~/.pico-sdk (instala la extensión Pico de VS Code o el Pico SDK)",
                  "✕ picotool not found in ~/.pico-sdk (install the Pico VS Code extension or the Pico SDK)"],
    no_uf2_dir: ["✕ No encuentro la carpeta firmware/ — ejecuta desde la raíz del repositorio",
                 "✕ Can't find the firmware/ folder — run from the repository root"],
    missing: ["✕ Falta {}", "✕ Missing {}"],
    recorded: ["● {} · sesión grabada — {}", "● {} · recorded session — {}"],
};

fn fill1(tpl: &str, a: &str) -> String { tpl.replacen("{}", a, 1) }
fn fill2(tpl: &str, a: &str, b: &str) -> String { fill1(&fill1(tpl, a), b) }

// ── Exercise catalog (metadata matches the generated firmware exactly) ──────

#[derive(Clone, Copy, PartialEq)]
enum Widget {
    Led,               // 0/1 → lit/unlit circle
    Bar,               // 0..1 → bar (pot, fan, level)
    Gauge,             // 0..1 → servo needle (0..180°)
    Value(&'static str, usize), // value with unit and decimals (°C, cm, g)
}

struct Signal {
    label: [&'static str; 2],
    widget: Widget,
}

struct Demo {
    name: &'static str,
    uf2: &'static str,
    emoji: &'static str,
    desc: [&'static str; 2],
    wiring: [&'static str; 2],
    signals: &'static [Signal],
}

const DEMOS: &[Demo] = &[
    Demo { name: "WolfLeds", uf2: "wolfleds_se_pico2w.uf2", emoji: "💡",
        desc: ["El potenciómetro enciende la barra de 4 LEDs por umbrales (0.2/0.4/0.6/0.8).",
               "The potentiometer lights the 4-LED bar through thresholds (0.2/0.4/0.6/0.8)."],
        wiring: ["Pot A0 (GP26) · LEDs GP3/6/9/10"; 2],
        signals: &[
            Signal { label: ["pot"; 2], widget: Widget::Bar },
            Signal { label: ["led1"; 2], widget: Widget::Led },
            Signal { label: ["led2"; 2], widget: Widget::Led },
            Signal { label: ["led3"; 2], widget: Widget::Led },
            Signal { label: ["led4"; 2], widget: Widget::Led },
        ]},
    Demo { name: "WolfFan", uf2: "wolffan_se_pico2w.uf2", emoji: "🌀",
        desc: ["El pot manda el ventilador con arranque suave (rampa 0.5/s); los LEDs físicos marcan la potencia.",
               "The pot drives the fan with a soft-start ramp (0.5/s); the on-board LEDs show delivered power."],
        wiring: ["Pot A0 (GP26) · Fan GP5 (2N2222) · LEDs GP3/6/9/10"; 2],
        signals: &[
            Signal { label: ["pot"; 2], widget: Widget::Bar },
            Signal { label: ["fan"; 2], widget: Widget::Bar },
        ]},
    Demo { name: "WolfServos", uf2: "wolfservos_se_pico2w.uf2", emoji: "⚙",
        desc: ["Un pot, tres dinámicas: servo1 directo, servo2 filtrado lento (τ≈0.5 s), servo3 invertido.",
               "One pot, three dynamics: servo1 direct, servo2 slow low-pass (τ≈0.5 s), servo3 mirrored."],
        wiring: ["Pot A0 (GP26) · Servos GP11/12/13 (5 V externos)",
                 "Pot A0 (GP26) · Servos GP11/12/13 (external 5 V)"],
        signals: &[
            Signal { label: ["pot"; 2], widget: Widget::Bar },
            Signal { label: ["servo1"; 2], widget: Widget::Gauge },
            Signal { label: ["servo2"; 2], widget: Widget::Gauge },
            Signal { label: ["servo3"; 2], widget: Widget::Gauge },
        ]},
    Demo { name: "WolfDimmer", uf2: "wolfdimmer_se_pico2w.uf2", emoji: "☀",
        desc: ["Los 2 pulsadores suben/bajan un nivel (integrador discreto) que mueve ventilador y LEDs.",
               "The 2 push-buttons raise/lower a level (discrete integrator) driving fan and LEDs."],
        wiring: ["Botones GP7 (subir) / GP8 (bajar) · Fan GP5 · LEDs GP3/6/9/10",
                 "Buttons GP7 (up) / GP8 (down) · Fan GP5 · LEDs GP3/6/9/10"],
        signals: &[
            Signal { label: ["subir", "up"], widget: Widget::Led },
            Signal { label: ["bajar", "down"], widget: Widget::Led },
            Signal { label: ["fan"; 2], widget: Widget::Bar },
            Signal { label: ["nivel", "level"], widget: Widget::Bar },
        ]},
    Demo { name: "WolfClima", uf2: "wolfclima_se_pico2w.uf2", emoji: "♨",
        desc: ["Termostato real: el AHT10 mide la temperatura, el pot fija la consigna (20-40 °C) y el ventilador enfría en proporción.",
               "A real thermostat: the AHT10 measures temperature, the pot sets the setpoint (20-40 °C) and the fan cools proportionally."],
        wiring: ["AHT10 SDA GP20 / SCL GP21 · Pot A0 · Fan GP5 · LEDs = termómetro 22/25/28/31 °C",
                 "AHT10 SDA GP20 / SCL GP21 · Pot A0 · Fan GP5 · LEDs = thermometer 22/25/28/31 °C"],
        signals: &[
            Signal { label: ["temp"; 2], widget: Widget::Value("°C", 2) },
            Signal { label: ["pot"; 2], widget: Widget::Bar },
            Signal { label: ["fan"; 2], widget: Widget::Bar },
            Signal { label: ["consigna", "setpoint"], widget: Widget::Value("°C", 1) },
        ]},
    Demo { name: "WolfRadar", uf2: "wolfradar_se_pico2w.uf2", emoji: "📡",
        desc: ["Radar de aparcamiento: el HC-SR04 mide distancia, el servo es la aguja y los LEDs avisan a 40/30/20/10 cm.",
               "Parking radar: the HC-SR04 measures distance, the servo is the needle and the LEDs warn at 40/30/20/10 cm."],
        wiring: ["HC-SR04 TRIG GP4 / ECHO GP17 (¡divisor 5V→3.3V!) · Servo GP11 · LEDs",
                 "HC-SR04 TRIG GP4 / ECHO GP17 (5V→3.3V divider!) · Servo GP11 · LEDs"],
        signals: &[
            Signal { label: ["distancia", "distance"], widget: Widget::Value("cm", 1) },
            Signal { label: ["servo"; 2], widget: Widget::Gauge },
        ]},
    Demo { name: "WolfNivel", uf2: "wolfnivel_se_pico2w.uf2", emoji: "📐",
        desc: ["Nivel electrónico: el BMI160 mide la inclinación y el servo la compensa (gimbal de 1 eje).",
               "Electronic level: the BMI160 senses tilt and the servo compensates (1-axis gimbal)."],
        wiring: ["BMI160 SDA GP20 / SCL GP21 · Servo GP11 · LEDs = magnitud de inclinación",
                 "BMI160 SDA GP20 / SCL GP21 · Servo GP11 · LEDs = tilt magnitude"],
        signals: &[
            Signal { label: ["acel_x", "accel_x"], widget: Widget::Value("g", 3) },
            Signal { label: ["servo"; 2], widget: Widget::Gauge },
        ]},
];

// ── System utilities ─────────────────────────────────────────────────────────

/// Looks for picotool under ~/.pico-sdk/picotool/<version>/picotool/picotool.exe
fn find_picotool() -> Option<std::path::PathBuf> {
    let home = std::env::var("USERPROFILE").ok()?;
    let base = std::path::Path::new(&home).join(".pico-sdk").join("picotool");
    for e in std::fs::read_dir(base).ok()?.flatten() {
        let p = e.path().join("picotool").join("picotool.exe");
        if p.exists() { return Some(p); }
    }
    None
}

/// Locates the firmware/ folder that ships next to this repository, trying
/// (in order): the current working directory, one level up from a
/// `sero-studio/target/{debug,release}/` build output, and the folder next
/// to the executable (a portable, unzipped release layout).
fn uf2_dir() -> Option<std::path::PathBuf> {
    let candidates = [
        std::path::PathBuf::from("firmware"),
        std::path::PathBuf::from("../firmware"),
    ];
    for c in &candidates {
        if c.is_dir() { return Some(c.clone()); }
    }
    let exe = std::env::current_exe().ok()?;
    for ancestor in exe.ancestors().skip(1).take(4) {
        let p = ancestor.join("firmware");
        if p.is_dir() { return Some(p); }
    }
    None
}

/// Pico's COM port (VID 0x2E8A) if it is plugged in.
fn pico_port() -> Option<String> {
    for p in serialport::available_ports().ok()? {
        if let serialport::SerialPortType::UsbPort(u) = &p.port_type {
            if u.vid == 0x2E8A { return Some(p.port_name.clone()); }
        }
    }
    None
}

// ── Serial reader ─────────────────────────────────────────────────────────────

enum Ev { Row(f64, Vec<f64>), Text(String), Err(String) }

struct Link {
    rx: Receiver<Ev>,
    stop: Arc<AtomicBool>,
    port: String,
}

impl Link {
    fn open(port: &str, n: usize) -> anyhow::Result<Self> {
        let mut p = serialport::new(port, 115_200)
            .timeout(std::time::Duration::from_millis(200)).open()?;
        let _ = p.write_data_terminal_ready(true);   // the firmware waits for the master
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = bounded::<Ev>(4096);
        let stop2 = stop.clone();
        std::thread::spawn(move || {
            let t0 = Instant::now();
            let mut r = BufReader::new(p);
            let mut acc: Vec<f64> = Vec::new();
            let mut line = String::new();
            while !stop2.load(Ordering::Relaxed) {
                line.clear();
                match r.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        let s = line.trim();
                        if s.is_empty() { continue; }
                        if let Ok(v) = s.parse::<f64>() {
                            acc.push(v);
                            if acc.len() >= n.max(1) {
                                let _ = tx.send(Ev::Row(t0.elapsed().as_secs_f64(),
                                                        std::mem::take(&mut acc)));
                            }
                        } else {
                            let _ = tx.send(Ev::Text(s.into()));
                            acc.clear();
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::TimedOut => continue,
                    Err(e) => { let _ = tx.send(Ev::Err(e.to_string())); break; }
                }
            }
        });
        Ok(Link { rx, stop, port: port.into() })
    }
}

impl Drop for Link {
    fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); }
}

// ── The application ───────────────────────────────────────────────────────────

struct Chan { last: f64, data: VecDeque<[f64; 2]> }

struct Studio {
    lang: Lang,
    sel: usize,
    link: Option<Link>,
    chans: Vec<Chan>,
    console: VecDeque<String>,
    status: String,
    status_col: Color32,
    // flashing runs on its own thread
    flash_rx: Option<Receiver<Result<String, String>>>,
    // reconnect after flashing
    reconnect_at: Option<Instant>,
    // recording
    rec: Option<std::io::BufWriter<std::fs::File>>,
    rec_path: String,
    window_s: f32,
}

impl Studio {
    fn new(lang: Lang) -> Self {
        Studio { lang, sel: 0, link: None, chans: Vec::new(),
                 console: VecDeque::with_capacity(120),
                 status: T.hint_start[lang as usize].to_string(),
                 status_col: c_dim(), flash_rx: None, reconnect_at: None,
                 rec: None, rec_path: String::new(), window_s: 30.0 }
    }

    /// Loads a recorded session (this app's own CSV format) into the panel/plot.
    fn new_replay(lang: Lang, sel: usize, csv: &str, window_s: f32, tmax: f64) -> Self {
        let mut s = Studio::new(lang);
        s.sel = sel;
        s.window_s = window_s;
        s.chans = DEMOS[sel].signals.iter()
            .map(|_| Chan { last: 0.0, data: VecDeque::with_capacity(20_000) })
            .collect();
        let mut rows = 0usize;
        let (mut t_first, mut t_last) = (f64::NAN, 0.0f64);
        if let Ok(txt) = std::fs::read_to_string(csv) {
            for line in txt.lines().skip(1) {
                let mut it = line.split(',');
                let Some(t) = it.next().and_then(|v| v.trim().parse::<f64>().ok()) else { continue };
                if t_first.is_nan() { t_first = t; }
                if t - t_first > tmax { break; }     // show only up to --tmax
                for c in s.chans.iter_mut() {
                    let Some(v) = it.next().and_then(|v| v.trim().parse::<f64>().ok()) else { break };
                    c.last = v;
                    c.data.push_back([t - t_first, v]);   // time axis relative to start
                }
                rows += 1;
                t_last = t;
            }
        }
        let span = if t_first.is_nan() { 0.0 } else { t_last - t_first };
        let base = std::path::Path::new(csv).file_name()
            .map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| csv.into());
        s.status = fill2(T.recorded[lang as usize], DEMOS[sel].name, &base);
        s.status_col = c_ok();
        s.console.push_back(format!("[replay] {base}: {rows} rows · {span:.1} s · {:.0} Hz",
                                    if span > 0.0 { (rows as f64 - 1.0) / span } else { 0.0 }));
        s
    }

    fn demo(&self) -> &'static Demo { &DEMOS[self.sel] }
    fn l(&self) -> usize { self.lang as usize }

    fn connect(&mut self) {
        let l = self.l();
        let Some(port) = pico_port() else {
            self.status = T.no_pico[l].to_string();
            self.status_col = c_err();
            return;
        };
        match Link::open(&port, self.demo().signals.len()) {
            Ok(lk) => {
                self.chans = self.demo().signals.iter()
                    .map(|_| Chan { last: 0.0, data: VecDeque::with_capacity(20_000) })
                    .collect();
                self.status = fill2(T.live_on[l], self.demo().name, &lk.port);
                self.status_col = c_ok();
                self.link = Some(lk);
            }
            Err(e) => { self.status = format!("✕ {e}"); self.status_col = c_err(); }
        }
    }

    fn flash(&mut self) {
        let l = self.l();
        self.link = None;   // release the port before picotool reboots the board
        self.chans.clear();
        let Some(pt) = find_picotool() else {
            self.status = T.no_picotool[l].to_string();
            self.status_col = c_err();
            return;
        };
        let Some(dir) = uf2_dir() else {
            self.status = T.no_uf2_dir[l].to_string();
            self.status_col = c_err();
            return;
        };
        let uf2 = dir.join(self.demo().uf2);
        if !uf2.exists() {
            self.status = fill1(T.missing[l], &uf2.display().to_string());
            self.status_col = c_err();
            return;
        }
        self.status = fill1(T.flashing[l], self.demo().name);
        self.status_col = c_warn();
        let (tx, rx) = bounded(1);
        self.flash_rx = Some(rx);
        std::thread::spawn(move || {
            // -f: reboot the board to BOOTSEL over USB · -x: execute on completion
            let out = std::process::Command::new(&pt)
                .args(["load", "-f", "-x"]).arg(&uf2).output();
            let _ = tx.send(match out {
                Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).into()),
                Ok(o) => Err(format!("{}{}", String::from_utf8_lossy(&o.stdout),
                                     String::from_utf8_lossy(&o.stderr))),
                Err(e) => Err(e.to_string()),
            });
        });
    }

    fn poll(&mut self) {
        let l = self.l();
        // flashing result
        if let Some(rx) = &self.flash_rx {
            if let Ok(res) = rx.try_recv() {
                self.flash_rx = None;
                match res {
                    Ok(_) => {
                        self.status = T.flashed[l].to_string();
                        self.status_col = c_ok();
                        // give the USB re-enumeration time before connecting
                        self.reconnect_at = Some(Instant::now() + std::time::Duration::from_secs(3));
                    }
                    Err(e) => {
                        self.status = fill1(T.picotool_err[l], e.lines().last().unwrap_or("error"));
                        self.status_col = c_err();
                    }
                }
            }
        }
        if let Some(at) = self.reconnect_at {
            if Instant::now() >= at {
                self.reconnect_at = None;
                self.connect();
                if self.link.is_none() {
                    // second chance: re-enumeration can take a bit longer
                    self.reconnect_at = Some(Instant::now() + std::time::Duration::from_secs(2));
                }
            }
        }
        // link data
        let mut drop_link = false;
        if let Some(lk) = &self.link {
            loop {
                match lk.rx.try_recv() {
                    Ok(Ev::Row(t, vals)) => {
                        for (i, v) in vals.iter().enumerate() {
                            if let Some(c) = self.chans.get_mut(i) {
                                c.last = *v;
                                if c.data.len() >= 20_000 { c.data.pop_front(); }
                                c.data.push_back([t, *v]);
                            }
                        }
                        if let Some(w) = &mut self.rec {
                            let vs: Vec<String> = vals.iter().map(|v| format!("{v:.6}")).collect();
                            let _ = writeln!(w, "{t:.3},{}", vs.join(","));
                        }
                    }
                    Ok(Ev::Text(s)) => {
                        if self.console.len() >= 120 { self.console.pop_front(); }
                        self.console.push_back(s);
                    }
                    Ok(Ev::Err(e)) => { self.status = format!("✕ {e}"); self.status_col = c_err(); drop_link = true; break; }
                    Err(_) => break,
                }
            }
        }
        if drop_link { self.link = None; }
    }
}

// ── Panel widgets ─────────────────────────────────────────────────────────────

fn draw_led(ui: &mut egui::Ui, label: &str, on: bool) {
    ui.vertical(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
        let c = rect.center();
        if on {
            ui.painter().circle_filled(c, 19.0, Color32::from_rgb(0xff, 0x45, 0x40).gamma_multiply(0.35));
            ui.painter().circle_filled(c, 14.0, Color32::from_rgb(0xff, 0x52, 0x49));
        } else {
            ui.painter().circle_filled(c, 14.0, Color32::from_rgb(0x3a, 0x22, 0x22));
        }
        ui.painter().circle_stroke(c, 14.0, Stroke::new(1.5, c_border()));
        ui.label(RichText::new(label).size(10.5).color(c_dim()));
    });
}

fn draw_gauge(ui: &mut egui::Ui, label: &str, v01: f64) {
    ui.vertical(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(96.0, 58.0), egui::Sense::hover());
        let c = Pos2::new(rect.center().x, rect.bottom() - 6.0);
        let r = 40.0f32;
        // background arc (dotted semicircle)
        for k in 0..=20 {
            let a = std::f32::consts::PI * (1.0 - k as f32 / 20.0);
            let p = c + Vec2::new(a.cos() * r, -a.sin() * r);
            ui.painter().circle_filled(p, 1.4, c_border());
        }
        // needle
        let ang = std::f32::consts::PI * (1.0 - v01.clamp(0.0, 1.0) as f32);
        let tip = c + Vec2::new(ang.cos() * (r - 4.0), -ang.sin() * (r - 4.0));
        ui.painter().line_segment([c, tip], Stroke::new(3.0, c_accent()));
        ui.painter().circle_filled(c, 4.0, c_fg());
        ui.painter().text(Pos2::new(c.x, rect.top() + 4.0), egui::Align2::CENTER_TOP,
                          format!("{:.0}°", v01.clamp(0.0, 1.0) * 180.0),
                          egui::FontId::proportional(12.0), c_fg());
        ui.label(RichText::new(label).size(10.5).color(c_dim()));
    });
}

fn draw_bar(ui: &mut egui::Ui, label: &str, v01: f64) {
    ui.vertical(|ui| {
        ui.set_min_width(120.0);
        ui.label(RichText::new(format!("{label}  {:.0}%", v01.clamp(0.0, 1.0) * 100.0))
            .size(11.0).color(c_fg()));
        let pb = egui::ProgressBar::new(v01.clamp(0.0, 1.0) as f32).desired_width(120.0);
        ui.add(pb);
    });
}

fn draw_value(ui: &mut egui::Ui, label: &str, v: f64, unit: &str, dec: usize) {
    egui::Frame::default().fill(c_card()).rounding(6.0)
        .stroke(Stroke::new(1.0, c_border()))
        .inner_margin(egui::Margin::same(8.0)).show(ui, |ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(10.5).color(c_dim()));
            ui.label(RichText::new(format!("{v:.dec$} {unit}"))
                .size(24.0).strong().color(c_fg()));
        });
    });
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _f: &mut eframe::Frame) {
        self.poll();
        if self.link.is_some() || self.flash_rx.is_some() || self.reconnect_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        let l = self.l();

        // ── LEFT: catalog ──────────────────────────────────────────────────
        egui::SidePanel::left("catalog").exact_width(295.0)
            .frame(egui::Frame::default().fill(c_bg()).inner_margin(egui::Margin::same(10.0)))
            .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("MathCore").strong().size(16.5).color(c_accent()));
                ui.label(RichText::new("SeRo-Studio").size(16.5).color(c_fg()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // language switch
                    let mut mk = |ui: &mut egui::Ui, lab: &str, lg: Lang| {
                        let sel = self.lang == lg;
                        let txt = RichText::new(lab).size(11.0)
                            .color(if sel { Color32::WHITE } else { c_dim() });
                        let b = egui::Button::new(txt)
                            .fill(if sel { c_accent() } else { c_card() })
                            .min_size(Vec2::new(30.0, 20.0));
                        if ui.add(b).clicked() && !sel {
                            self.lang = lg;
                            self.status = T.hint_start[lg as usize].to_string();
                            self.status_col = c_dim();
                        }
                    };
                    mk(ui, "EN", Lang::En);
                    mk(ui, "ES", Lang::Es);
                });
            });
            ui.label(RichText::new(T.subtitle[l]).size(10.0).color(c_dim()));
            ui.add_space(8.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, d) in DEMOS.iter().enumerate() {
                    let selected = i == self.sel;
                    let fill = if selected { Color32::from_rgb(0x1d, 0x3a, 0x66) } else { c_card() };
                    let stroke = if selected { c_accent() } else { c_border() };
                    let resp = egui::Frame::default().fill(fill).rounding(7.0)
                        .stroke(Stroke::new(1.2, stroke))
                        .inner_margin(egui::Margin::same(9.0))
                        .show(ui, |ui| {
                            ui.set_min_width(250.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(d.emoji).size(19.0));
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(d.name).strong().size(13.0).color(c_fg()));
                                    ui.label(RichText::new(d.desc[l]).size(9.8).color(c_dim()));
                                });
                            });
                        }).response.interact(egui::Sense::click());
                    if resp.clicked() && !selected {
                        self.sel = i;
                        self.link = None;
                        self.chans.clear();
                        self.status = fill1(T.hint_selected[l], d.name);
                        self.status_col = c_dim();
                    }
                    ui.add_space(5.0);
                }
            });
        });

        // ── BOTTOM: status ──────────────────────────────────────────────────
        egui::TopBottomPanel::bottom("st").frame(egui::Frame::default()
            .fill(c_bg()).inner_margin(egui::Margin::symmetric(10.0, 5.0))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.status).color(self.status_col).size(11.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(T.window_s[l]).color(c_dim()).size(10.5));
                    ui.add(egui::Slider::new(&mut self.window_s, 5.0..=180.0));
                });
            });
        });

        // ── CENTER: actions + exercise panel ────────────────────────────────
        egui::CentralPanel::default().frame(egui::Frame::default()
            .fill(c_panel()).inner_margin(egui::Margin::same(12.0))).show(ctx, |ui| {
            let d = self.demo();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} {}", d.emoji, d.name)).strong().size(19.0).color(c_fg()));
                ui.add_space(10.0);
                let flashing = self.flash_rx.is_some();
                if ui.add_enabled(!flashing, egui::Button::new(
                        RichText::new(T.flash_btn[l]).color(Color32::WHITE).size(13.0))
                        .fill(c_accent()).min_size(Vec2::new(160.0, 30.0))).clicked() {
                    self.flash();
                }
                if self.link.is_none() {
                    if ui.button(T.connect_btn[l]).clicked() { self.connect(); }
                } else if ui.button(T.disconnect_btn[l]).clicked() {
                    self.link = None;
                    self.status = T.disconnected[l].to_string();
                    self.status_col = c_dim();
                }
                if self.rec.is_none() {
                    if ui.add_enabled(self.link.is_some(), egui::Button::new("⏺ CSV")).clicked() {
                        let path = format!("mathcore_{}_{}.csv", d.name.to_lowercase(),
                                           chrono::Local::now().format("%H%M%S"));
                        if let Ok(f) = std::fs::File::create(&path) {
                            let mut w = std::io::BufWriter::new(f);
                            let labels: Vec<&str> = d.signals.iter().map(|s| s.label[l]).collect();
                            let _ = writeln!(w, "t,{}", labels.join(","));
                            self.rec = Some(w); self.rec_path = path;
                        }
                    }
                } else if ui.add(egui::Button::new(
                        RichText::new(format!("⏹ {}", self.rec_path)).color(Color32::WHITE))
                        .fill(c_err())).clicked() {
                    self.rec = None;
                }
            });
            ui.label(RichText::new(format!("🔌 {}", d.wiring[l])).size(10.5).color(c_dim()));
            ui.add_space(10.0);

            // exercise instrument panel
            egui::Frame::default().fill(c_card()).rounding(8.0)
                .stroke(Stroke::new(1.0, c_border()))
                .inner_margin(egui::Margin::same(12.0)).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(18.0, 8.0);
                    for (i, s) in d.signals.iter().enumerate() {
                        let v = self.chans.get(i).map(|c| c.last).unwrap_or(0.0);
                        match s.widget {
                            Widget::Led => draw_led(ui, s.label[l], v > 0.5),
                            Widget::Bar => draw_bar(ui, s.label[l], v),
                            Widget::Gauge => draw_gauge(ui, s.label[l], v),
                            Widget::Value(u, dec) => draw_value(ui, s.label[l], v, u, dec),
                        }
                    }
                });
            });
            ui.add_space(8.0);

            // plot
            let t_max = self.chans.iter().filter_map(|c| c.data.back().map(|p| p[0]))
                .fold(0.0f64, f64::max);
            let t_min = (t_max - self.window_s as f64).max(0.0);
            egui_plot::Plot::new("plot")
                .legend(egui_plot::Legend::default())
                .include_x(t_min).include_x(t_max.max(1.0))
                .height((ui.available_height() - 108.0).max(120.0))
                .show(ui, |plot| {
                    for (i, s) in d.signals.iter().enumerate() {
                        if let Some(c) = self.chans.get(i) {
                            let pts: egui_plot::PlotPoints =
                                c.data.iter().filter(|p| p[0] >= t_min).copied().collect();
                            plot.line(egui_plot::Line::new(pts).name(s.label[l])
                                .width(1.8).color(PLOT_COLORS[i % PLOT_COLORS.len()]));
                        }
                    }
                });
            ui.add_space(4.0);
            ui.label(RichText::new(T.console[l]).color(c_dim()).size(10.0));
            egui::ScrollArea::vertical().max_height(58.0).stick_to_bottom(true).show(ui, |ui| {
                for line in &self.console {
                    ui.label(RichText::new(line).monospace().size(9.5).color(c_fg()));
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    // flags: --lang en|es · --replay <csv> --demo <Name> · --window <s>
    let args: Vec<String> = std::env::args().collect();
    let mut lang = Lang::Es;
    let mut replay: Option<String> = None;
    let mut demo: Option<String> = None;
    let mut window_s = 30.0f32;
    let mut tmax = f64::INFINITY;
    for w in args.windows(2) {
        match w[0].as_str() {
            "--lang" if w[1].eq_ignore_ascii_case("en") => lang = Lang::En,
            "--replay" => replay = Some(w[1].clone()),
            "--demo" => demo = Some(w[1].clone()),
            "--window" => window_s = w[1].parse().unwrap_or(30.0),
            "--tmax" => tmax = w[1].parse().unwrap_or(f64::INFINITY),
            _ => {}
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MathCore SeRo-Studio — Wolfram MathCore · SeRo")
            .with_inner_size([1120.0, 700.0])
            .with_min_inner_size([900.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native("MathCore SeRo-Studio", options, Box::new(move |cc| {
        let mut v = egui::Visuals::dark();
        v.panel_fill = c_panel(); v.extreme_bg_color = c_bg();
        v.widgets.inactive.bg_fill = c_card();
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c_border());
        v.selection.bg_fill = Color32::from_rgb(0x1d, 0x3a, 0x66);
        cc.egui_ctx.set_visuals(v);
        let app = match (&replay, &demo) {
            (Some(csv), Some(name)) => {
                let sel = DEMOS.iter().position(|d| d.name.eq_ignore_ascii_case(name)).unwrap_or(0);
                Studio::new_replay(lang, sel, csv, window_s, tmax)
            }
            _ => Studio::new(lang),
        };
        Ok(Box::new(app))
    }))
}
