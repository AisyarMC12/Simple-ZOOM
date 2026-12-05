use horizon_mod_sdk::{
    Mod, Registration,
    input::{self, Event},
    render::{self, Zoom},
    storage,
    ui::{self, ButtonWidget, ItemWidget, SliderWidget, TextWidget, WidgetV2 as Widget},
};

const KEY: &str = "zoom";
const FACTOR_SLIDER: u32 = 10;
const MODE_BUTTON: u32 = 11;
const RESET_BUTTON: u32 = 12;
const CONFIG_FILE: &str = "simple_zoom_settings.txt";

struct SimpleZoom {
    held: bool,
    toggled: bool,
    toggle_mode: bool,
    factor: u32,
}

impl SimpleZoom {
    fn active(&self) -> bool {
        self.held || self.toggled
    }

    fn apply(&self) {
        let active = self.active();
        input::claim_wheel(active);
        render::set_zoom(Zoom {
            factor: if active { self.factor as f32 } else { 1.0 },
            smooth: true,
            turn: 0.5,
        });
    }

    fn page(&self) {
        let mode = if self.toggle_mode { "Toggle" } else { "Hold" };
        ui::set_settings_v2(&[
            Widget::Item(ItemWidget {
                id: 1,
                item: "minecraft:spyglass".into(),
                name: "Simple Zoom".into(),
            }),
            Widget::Text(TextWidget {
                id: 2,
                text: "Atur pembesaran dan cara mengaktifkan zoom.".into(),
                color: 0xB8DFF5,
            }),
            Widget::Slider(SliderWidget {
                id: FACTOR_SLIDER,
                label: format!("Zoom: {}x", self.factor),
                steps: 8,
                position: self.factor - 2,
            }),
            Widget::Button(ButtonWidget {
                id: MODE_BUTTON,
                label: format!("Mode: {mode}"),
            }),
            Widget::Button(ButtonWidget {
                id: RESET_BUTTON,
                label: "Reset pengaturan".into(),
            }),
            Widget::Text(TextWidget {
                id: 3,
                text: "Default: tahan Z. Scroll saat zoom untuk mengubah pembesaran.".into(),
                color: 0xA0A0A0,
            }),
        ]);
    }

    fn save(&self) {
        let data = format!("factor={}\ntoggle_mode={}\n", self.factor, u8::from(self.toggle_mode));
        let _ = storage::set(CONFIG_FILE, data.as_bytes());
    }

    fn load() -> (u32, bool) {
        let Some(data) = storage::get(CONFIG_FILE).and_then(|v| String::from_utf8(v).ok()) else {
            return (4, false);
        };
        let mut factor = 4;
        let mut toggle_mode = false;
        for line in data.lines() {
            if let Some((key, value)) = line.split_once('=') {
                match key.trim() {
                    "factor" => factor = value.trim().parse::<u32>().unwrap_or(4).clamp(2, 10),
                    "toggle_mode" => toggle_mode = value.trim() == "1",
                    _ => {}
                }
            }
        }
        (factor, toggle_mode)
    }
}

impl Mod for SimpleZoom {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key(KEY, "Zoom", "key.keyboard.z")?;
        let (factor, toggle_mode) = Self::load();
        let this = Self {
            held: false,
            toggled: false,
            toggle_mode,
            factor,
        };
        this.apply();
        this.page();
        Ok((this, Registration::new().on_frame()))
    }

    fn frame(&mut self, _seconds: f32) {
        for event in input::poll() {
            match event {
                Event::KeyDown(name) if name == KEY => {
                    if self.toggle_mode {
                        self.toggled = !self.toggled;
                    } else {
                        self.held = true;
                    }
                }
                Event::KeyUp(name) if name == KEY => {
                    if !self.toggle_mode {
                        self.held = false;
                    }
                }
                Event::Wheel(steps) if self.active() => {
                    let next = self.factor as f32 / 1.25_f32.powf(steps);
                    self.factor = next.round().clamp(2.0, 10.0) as u32;
                    self.save();
                }
                _ => {}
            }
        }
        self.apply();
    }

    fn ui_select(&mut self, id: u32, row: u32) {
        match id {
            FACTOR_SLIDER if row <= 8 => {
                self.factor = 2 + row;
                self.save();
                self.page();
            }
            MODE_BUTTON => {
                self.toggle_mode = !self.toggle_mode;
                self.held = false;
                self.toggled = false;
                self.save();
                self.apply();
                self.page();
            }
            RESET_BUTTON => {
                self.factor = 4;
                self.toggle_mode = false;
                self.held = false;
                self.toggled = false;
                self.save();
                self.apply();
                self.page();
            }
            _ => {}
        }
    }

    fn ui_settings_opened(&mut self) {
        self.page();
    }
}

horizon_mod_sdk::export_mod!(SimpleZoom);
