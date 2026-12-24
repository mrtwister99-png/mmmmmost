//! {{label}}: celá appka. Uprav stav, akce a to, co je vidět venku.

use serde::{Deserialize, Serialize};
use venek::{Button, Millis, Notification, Surface, View, Wake};

venek::export!(App);

/// Celý stav appky. Ukládá se sám.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum App {
    #[default]
    Idle,
    /// Ukládej čas konce, ne zbývající sekundy: odpočet kreslí systém.
    Running { ends_at: Millis },
    Done,
}

/// Co jde udělat tlačítkem nebo budíkem.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    Start,
    Stop,
    Finish,
}

impl std::str::FromStr for Action {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "start" => Ok(Action::Start),
            "stop" => Ok(Action::Stop),
            "finish" => Ok(Action::Finish),
            other => Err(format!("neznámá akce: {other}")),
        }
    }
}

impl Surface for App {
    type Action = Action;

    fn reduce(&self, action: Action, now: Millis) -> Self {
        match (*self, action) {
            (_, Action::Start) => App::Running { ends_at: now + 30_000 },
            (_, Action::Stop) => App::Idle,
            (App::Running { ends_at }, Action::Finish) if ends_at <= now => App::Done,
            (unchanged, _) => unchanged,
        }
    }

    /// Appka se otevřela nebo telefon restartoval: dožeň uplynulý čas.
    fn sync(&self, now: Millis) -> Self {
        self.reduce(Action::Finish, now)
    }

    fn view(&self) -> View {
        match *self {
            App::Idle => View {
                title: "{{label}}".into(),
                text: Some("0:30".into()),
                buttons: vec![Button::new("Start", "start")],
                ..View::default()
            },
            App::Running { ends_at } => View {
                title: "{{label}} běží".into(),
                countdown_to: Some(ends_at),
                notification: Notification::Ongoing,
                buttons: vec![Button::new("Stop", "stop")],
                wake: Some(Wake {
                    at: ends_at,
                    action: "finish".into(),
                }),
                ..View::default()
            },
            App::Done => View {
                title: "Hotovo".into(),
                text: Some("0:00".into()),
                notification: Notification::Alert,
                buttons: vec![
                    Button::new("Znovu", "start"),
                    Button::new("Zavřít", "stop"),
                ],
                ..View::default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rings_after_time_is_up() {
        let running = App::Idle.reduce(Action::Start, 0);
        assert_eq!(running.sync(1_000), running);
        assert_eq!(running.sync(30_000), App::Done);
    }
}
