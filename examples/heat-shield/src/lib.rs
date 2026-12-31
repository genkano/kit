//! Ferme les volets les jours de forte chaleur, d'après la météo.

use genkano_kit::{
    Command, Device, Event, Extension, RequestFailure, Response, State, cards, extension, home, log, network, save,
    saved, wake_in,
};
use serde::Deserialize;

/// La journée est chaude à partir de ce maximum annoncé, en degrés.
const HOT: f64 = 28.0;
/// Fermer plus tôt priverait la maison de la fraîcheur du matin.
const WARM: f64 = 24.0;
/// Un reste d'ouverture laisse passer un peu de jour.
const SHADE: u8 = 10;
/// Au démarrage, les volets mettent un instant à annoncer leur position.
const SETTLING: u32 = 60;
const HALF_HOUR: u32 = 30 * 60;

struct HeatShield {
    /// Le dernier jour où les volets ont été fermés. Une personne peut les
    /// rouvrir : ils ne se referment pas avant le lendemain.
    done: String,
    /// La dernière météo reçue, ou pourquoi elle manque.
    weather: Result<Weather, &'static str>,
}

extension!(HeatShield, "manifest.json");

impl Extension for HeatShield {
    fn start() -> Result<Self, String> {
        let done = String::from_utf8(saved()).unwrap_or_default();
        wake_in(SETTLING);
        let started = Self { done, weather: Err("En attente") };
        started.show();
        Ok(started)
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Timer => {
                if let Err(missing) = ask() {
                    self.weather = Err(missing);
                }
            }
            Event::Answered(answer) => {
                self.weather = read(answer.response);
                self.follow();
            }
            Event::Tapped(_) => close(&covers()),
            _ => return,
        }
        self.show();
    }
}

/// Demande la météo, maintenant et dans une demi-heure.
fn ask() -> Result<(), &'static str> {
    wake_in(HALF_HOUR);
    let home::Coordinates { latitude, longitude } = home::place().ok_or("Règle l'endroit de la maison")?;
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={latitude:.1}&longitude={longitude:.1}\
         &current=temperature_2m,is_day&daily=temperature_2m_max&timezone=auto&forecast_days=1"
    );
    network::get(&url).map(drop).map_err(|refusal| {
        log::warning(&format!("Demande de météo refusée : {refusal:?}"));
        "Injoignable"
    })
}

fn read(response: Result<Response, RequestFailure>) -> Result<Weather, &'static str> {
    let response = response.map_err(|failure| {
        log::warning(&format!("Météo injoignable : {failure:?}"));
        "Injoignable"
    })?;
    if response.status != 200 {
        log::warning(&format!("Météo refusée, code {}", response.status));
        return Err("Refusée");
    }
    serde_json::from_slice(&response.body).map_err(|error| {
        log::warning(&format!("Météo illisible : {error}"));
        "Illisible"
    })
}

/// Les volets dont la position est connue.
fn covers() -> Vec<(u8, Device)> {
    home::devices().into_iter().filter_map(|cover| Some((position(&cover)?, cover))).collect()
}

fn close(covers: &[(u8, Device)]) {
    for (_, cover) in covers.iter().filter(|(position, _)| *position > SHADE) {
        if let Err(refusal) = home::send(&cover.id, Command::SetCoverPosition(SHADE)) {
            log::warning(&format!("{} : commande refusée, {refusal:?}", cover.name));
        }
    }
}

impl HeatShield {
    fn follow(&mut self) {
        let Ok(weather) = &self.weather else { return };
        let Some(today) = weather.hot_day().filter(|today| *today != self.done) else { return };
        let covers = covers();
        if covers.is_empty() {
            return log::warning("Aucun volet n'a encore annoncé sa position");
        }
        self.done = today.to_owned();
        if !save(self.done.as_bytes()) {
            log::error("La fermeture du jour n'a pas pu être notée");
        }
        log::info(&format!("Forte chaleur le {today} : fermeture des volets"));
        close(&covers);
    }

    fn show(&self) {
        let lines = match &self.weather {
            Ok(weather) => {
                let today = weather.daily.time.first();
                let max = weather.daily.temperature_2m_max.first();
                vec![
                    cards::line("Dehors", &format!("{:.0} °C", weather.current.temperature_2m)),
                    cards::line("Maximum du jour", &max.map_or("Inconnu".into(), |max| format!("{max:.0} °C"))),
                    cards::line(
                        "Volets",
                        if today == Some(&self.done) { "Fermés aujourd'hui" } else { "Pas de fermeture" },
                    ),
                ]
            }
            Err(missing) => vec![cards::line("Météo", missing)],
        };
        let button = cards::Button { id: "close".into(), label: "Fermer les volets".into() };
        let title = "Fraîcheur".into();
        let card = cards::Card { id: "covers".into(), title, lines, buttons: vec![button] };
        if let Err(refusal) = cards::show(&[card]) {
            log::warning(&format!("Carte refusée : {refusal:?}"));
        }
    }
}

/// La position d'un volet, si elle est connue.
fn position(cover: &Device) -> Option<u8> {
    home::states(&cover.id).into_iter().find_map(|state| match state {
        State::CoverPosition(position) => Some(position),
        _ => None,
    })
}

/// La part utile de la réponse d'Open-Meteo.
#[derive(Debug, Deserialize)]
struct Weather {
    current: Current,
    daily: Daily,
}

#[derive(Debug, Deserialize)]
struct Current {
    temperature_2m: f64,
    is_day: u8,
}

#[derive(Debug, Deserialize)]
struct Daily {
    time: Vec<String>,
    temperature_2m_max: Vec<f64>,
}

impl Weather {
    /// Le jour, si c'est le moment de fermer.
    fn hot_day(&self) -> Option<&str> {
        let max = *self.daily.temperature_2m_max.first()?;
        let now = self.current.temperature_2m;
        let hot = self.current.is_day == 1 && max >= HOT && now >= WARM;
        self.daily.time.first().map(String::as_str).filter(|_| hot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(now: f64, is_day: u8, max: f64) -> Option<String> {
        let written = format!(
            r#"{{"latitude":48.9,"current_units":{{"temperature_2m":"°C"}},
                "current":{{"time":"2027-07-14T11:30","interval":900,"temperature_2m":{now},"is_day":{is_day}}},
                "daily":{{"time":["2027-07-14"],"temperature_2m_max":[{max}]}}}}"#
        );
        serde_json::from_str::<Weather>(&written).unwrap().hot_day().map(str::to_owned)
    }

    #[test]
    fn only_a_hot_day_already_warm_closes() {
        assert_eq!(day(25.0, 1, 33.0).as_deref(), Some("2027-07-14"));
        assert_eq!(day(19.0, 1, 33.0), None);
        assert_eq!(day(25.0, 1, 27.0), None);
        assert_eq!(day(25.0, 0, 33.0), None);
    }
}
