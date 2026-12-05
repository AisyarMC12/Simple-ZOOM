use horizon_mod_sdk::{
    Mod, Registration,
    input::{self, Event},
    render::{self, Zoom},
};

const KEY: &str = "zoom";

struct SimpleZoom {
    held: bool,
    toggled: bool,
    factor: f32,
}

impl SimpleZoom {
    fn active(&self) -> bool {
        self.held || self.toggled
    }

    fn apply(&self) {
        let active = self.active();
        input::claim_wheel(active);
        render::set_zoom(Zoom {
            factor: if active { self.factor } else { 1.0 },
            smooth: true,
            turn: 0.5,
        });
    }
}

impl Mod for SimpleZoom {
    fn init() -> Result<(Self, Registration), String> {
        input::register_key(KEY, "Zoom (hold Z)", "key.keyboard.z")?;
        let this = Self {
            held: false,
            toggled: false,
            factor: 4.0,
        };
        this.apply();
        Ok((this, Registration::new().on_frame().command("zoom")))
    }

    fn frame(&mut self, _seconds: f32) {
        for event in input::poll() {
            match event {
                Event::KeyDown(name) if name == KEY => self.held = true,
                Event::KeyUp(name) if name == KEY => self.held = false,
                Event::Wheel(steps) if self.active() => {
                    // Positive wheel steps move away from the player (zoom out).
                    self.factor = (self.factor / 1.25_f32.powf(steps))
                        .clamp(1.25, 10.0);
                }
                _ => {}
            }
        }
        self.apply();
    }

    fn command(&mut self, _name: &str, args: &str) -> Result<Option<String>, String> {
        match args.trim().to_ascii_lowercase().as_str() {
            "" | "toggle" => self.toggled = !self.toggled,
            "on" => self.toggled = true,
            "off" => self.toggled = false,
            "4" => self.factor = 4.0,
            "2" => self.factor = 2.0,
            "6" => self.factor = 6.0,
            "8" => self.factor = 8.0,
            "10" => self.factor = 10.0,
            other => return Err(format!("Use /zoom [on|off|toggle|2|4|6|8|10], not '{other}'")),
        }
        self.apply();
        Ok(Some(format!(
            "Zoom {} ({:.2}x)",
            if self.active() { "ON" } else { "OFF" },
            self.factor
        )))
    }
}

horizon_mod_sdk::export_mod!(SimpleZoom);
