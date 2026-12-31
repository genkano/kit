//! Allume les lampes quand quelqu'un passe.

use genkano_kit::{Capability, Command, Event, Extension, State, extension, home, log};

struct NightLight;

extension!(NightLight, "manifest.json");

impl Extension for NightLight {
    fn start() -> Result<Self, String> {
        Ok(Self)
    }

    fn handle(&mut self, event: Event) {
        let Event::StateChanged(change) = event else { return };
        if !matches!(change.state, State::Occupancy(true)) {
            return;
        }
        for device in home::devices() {
            if device.capabilities.contains(&Capability::Power)
                && let Err(refusal) = home::send(&device.id, Command::SetPower(true))
            {
                log::warning(&format!("{} : {refusal:?}", device.name));
            }
        }
    }
}
