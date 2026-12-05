use horizon_mod_sdk::{Mod, Registration, chat};

struct PunchyHorizon;

impl Mod for PunchyHorizon {
    fn init() -> Result<(Self, Registration), String> {
        Ok((PunchyHorizon, Registration::new().command("punchy")))
    }

    fn command(&mut self, _name: &str, _args: &str) -> Result<Option<String>, String> {
        chat::show("Punchy Horizon API 0.1 loaded. Animation hooks are the next step.");
        Ok(None)
    }
}

horizon_mod_sdk::export_mod!(PunchyHorizon);
