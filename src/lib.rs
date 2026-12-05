use horizon_mod_sdk::{
    Mod, Registration,
    render::{self, HandAnimations},
    storage,
    ui::{self, ButtonWidget, SliderWidget, WidgetV2 as Widget},
};

const FILE: &str = "punchy_horizon.txt";
const ENABLED: u32 = 1;
const ARM_HOLDS: u32 = 2;
const SWAY: u32 = 10;
const BOB: u32 = 11;
const BREATHE: u32 = 12;
const SWING: u32 = 13;
const EQUIP: u32 = 14;
const RESET: u32 = 20;
const MAX: u32 = 200;

#[derive(Clone, Copy)]
struct Settings {
    enabled: bool,
    arm_holds_items: bool,
    sway: u32,
    bob: u32,
    breathe: u32,
    swing: u32,
    equip: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            arm_holds_items: true,
            sway: 100,
            bob: 100,
            breathe: 35,
            swing: 100,
            equip: 100,
        }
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
            let value = value.trim();
            match key.trim() {
                "enabled" => out.enabled = value == "1",
                "arm_holds_items" => out.arm_holds_items = value == "1",
                "sway" => out.sway = parse(value, out.sway),
                "bob" => out.bob = parse(value, out.bob),
                "breathe" => out.breathe = parse(value, out.breathe),
                "swing" => out.swing = parse(value, out.swing),
                "equip" => out.equip = parse(value, out.equip),
                _ => {}
            }
        }
        out
    }

    fn save(self) {
        let text = format!(
            "enabled={}\narm_holds_items={}\nsway={}\nbob={}\nbreathe={}\nswing={}\nequip={}\n",
            u32::from(self.enabled),
            u32::from(self.arm_holds_items),
            self.sway, self.bob, self.breathe, self.swing, self.equip,
        );
        let _ = storage::set(FILE, text.as_bytes());
    }

    fn apply(self) {
        render::set_hand_animations(HandAnimations {
            enabled: self.enabled,
            arm_holds_items: self.arm_holds_items,
            sway: self.sway as f32 / 100.0,
            bob: self.bob as f32 / 100.0,
            breathe: self.breathe as f32 / 100.0,
            swing: self.swing as f32 / 100.0,
            equip: self.equip as f32 / 100.0,
        });
    }

    fn slider(id: u32, label: &str, value: u32) -> Widget {
        Widget::Slider(SliderWidget {
            id,
            label: format!("{label}: {:.2}x", value as f32 / 100.0),
            steps: MAX,
            position: value.min(MAX),
        })
    }

    fn page(self) {
        ui::set_settings_v2(&[
            Widget::Button(ButtonWidget {
                id: ENABLED,
                label: format!("Hand animations: {}", if self.enabled { "On" } else { "Off" }),
            }),
            Widget::Button(ButtonWidget {
                id: ARM_HOLDS,
                label: format!("Arm holds items: {}", if self.arm_holds_items { "On" } else { "Off" }),
            }),
            Self::slider(SWAY, "Camera sway", self.sway),
            Self::slider(BOB, "Walking bob", self.bob),
            Self::slider(BREATHE, "Idle breathing", self.breathe),
            Self::slider(SWING, "Attack swing", self.swing),
            Self::slider(EQUIP, "Item switch", self.equip),
            Widget::Button(ButtonWidget { id: RESET, label: "Reset to defaults".into() }),
        ]);
        ui::set_resets(&[ENABLED, ARM_HOLDS, SWAY, BOB, BREATHE, SWING, EQUIP]);
    }

    fn set_slider(&mut self, id: u32, value: u32) -> bool {
        let value = value.min(MAX);
        let target = match id {
            SWAY => &mut self.sway,
            BOB => &mut self.bob,
            BREATHE => &mut self.breathe,
            SWING => &mut self.swing,
            EQUIP => &mut self.equip,
            _ => return false,
        };
        *target = value;
        true
    }
}

fn parse(value: &str, default: u32) -> u32 {
    value.parse::<u32>().unwrap_or(default).min(MAX)
}

struct PunchyHorizon {
    settings: Settings,
}

impl PunchyHorizon {
    fn changed(&self) {
        self.settings.save();
        self.settings.apply();
        self.settings.page();
    }

    fn reset_one(&mut self, id: u32) {
        let defaults = Settings::default();
        match id {
            ENABLED => self.settings.enabled = defaults.enabled,
            ARM_HOLDS => self.settings.arm_holds_items = defaults.arm_holds_items,
            SWAY => self.settings.sway = defaults.sway,
            BOB => self.settings.bob = defaults.bob,
            BREATHE => self.settings.breathe = defaults.breathe,
            SWING => self.settings.swing = defaults.swing,
            EQUIP => self.settings.equip = defaults.equip,
            _ => return,
        }
        self.changed();
    }
}

impl Mod for PunchyHorizon {
    fn init() -> Result<(Self, Registration), String> {
        let settings = Settings::load();
        settings.apply();
        settings.page();
        Ok((Self { settings }, Registration::new()))
    }

    fn ui_select(&mut self, id: u32, row: u32) {
        if row == u32::MAX {
            self.reset_one(id);
            return;
        }

        if self.settings.set_slider(id, row) {
            let (label, value) = match id {
                SWAY => ("Camera sway", self.settings.sway),
                BOB => ("Walking bob", self.settings.bob),
                BREATHE => ("Idle breathing", self.settings.breathe),
                SWING => ("Attack swing", self.settings.swing),
                EQUIP => ("Item switch", self.settings.equip),
                _ => return,
            };
            ui::set_slider(id, value, &format!("{label}: {:.2}x", value as f32 / 100.0));
            self.settings.save();
            self.settings.apply();
            return;
        }

        match id {
            ENABLED => self.settings.enabled = !self.settings.enabled,
            ARM_HOLDS => self.settings.arm_holds_items = !self.settings.arm_holds_items,
            RESET => self.settings = Settings::default(),
            _ => return,
        }
        self.changed();
    }

    fn ui_settings_opened(&mut self) {
        self.settings.page();
    }
}

horizon_mod_sdk::export_mod!(PunchyHorizon);
