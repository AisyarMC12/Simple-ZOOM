use horizon_mod_sdk::{
    Mod, Registration,
    render,
    storage,
    ui::{self, ButtonWidget, SliderWidget, WidgetV2 as Widget},
};

const FILE: &str = "force_slim_settings.txt";
const ENABLED: u32 = 1;
const SIZE: u32 = 2;
const RESET: u32 = 3;
const MAX: u32 = 100;

#[derive(Clone, Copy)]
struct Settings {
    enabled: bool,
    size: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { enabled: true, size: 75 }
    }
}

impl Settings {
    fn load() -> Self {
        let mut out = Self::default();
        let Some(text) = storage::get(FILE).and_then(|v| String::from_utf8(v).ok()) else {
            return out;
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key.trim() {
                "enabled" => out.enabled = value.trim() == "1",
                "size" => out.size = value.trim().parse::<u32>().unwrap_or(out.size).clamp(25, MAX),
                _ => {}
            }
        }
        out
    }

    fn save(self) {
        let text = format!("enabled={}\nsize={}\n", u32::from(self.enabled), self.size);
        let _ = storage::set(FILE, text.as_bytes());
    }

    fn apply(self) {
        // API level 19: this affects first-person arms only.
        render::set_hand_size(if self.enabled { self.size as f32 / 100.0 } else { 1.0 });
    }

    fn page(self) {
        ui::set_settings_v2(&[
            Widget::Button(ButtonWidget {
                id: ENABLED,
                label: format!("Force Slim (first-person): {}", if self.enabled { "On" } else { "Off" }),
            }),
            Widget::Slider(SliderWidget {
                id: SIZE,
                label: format!("Arm size: {}%", self.size),
                steps: MAX,
                position: self.size,
            }),
            Widget::Button(ButtonWidget { id: RESET, label: "Reset to defaults".into() }),
        ]);
        ui::set_resets(&[ENABLED, SIZE]);
    }
}

struct ForceSlim {
    settings: Settings,
}

impl ForceSlim {
    fn changed(&self) {
        self.settings.save();
        self.settings.apply();
        self.settings.page();
    }
}

impl Mod for ForceSlim {
    fn init() -> Result<(Self, Registration), String> {
        let settings = Settings::load();
        settings.apply();
        settings.page();
        Ok((Self { settings }, Registration::new()))
    }

    fn ui_select(&mut self, id: u32, row: u32) {
        if row == u32::MAX {
            match id {
                ENABLED => self.settings.enabled = Settings::default().enabled,
                SIZE => self.settings.size = Settings::default().size,
                _ => return,
            }
            self.changed();
            return;
        }

        match id {
            ENABLED => self.settings.enabled = !self.settings.enabled,
            SIZE => self.settings.size = row.clamp(25, MAX),
            RESET => self.settings = Settings::default(),
            _ => return,
        }
        self.changed();
    }

    fn ui_settings_opened(&mut self) {
        self.settings.page();
    }
}

horizon_mod_sdk::export_mod!(ForceSlim);
