//! Focus timer: celá logika i to, co je vidět venku.

use serde::{Deserialize, Serialize};
use venek::{Button, Millis, Notification, Surface, View, Wake};

venek::export!(Timer);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Timer {
    #[default]
    Idle,
    /// Ukládá se čas konce, ne zbývající sekundy. Odpočet kreslí systém.
    Running { ends_at: Millis },
    Paused { remaining: Millis },
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start { minutes: u32 },
    Pause,
    Resume,
    Stop,
    /// Zazvonil budík.
    Finish,
}

impl std::str::FromStr for Action {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(match text {
            "pause" => Action::Pause,
            "resume" => Action::Resume,
            "stop" => Action::Stop,
            "finish" => Action::Finish,
            other => match other.strip_prefix("start:").map(str::parse) {
                Some(Ok(minutes)) if minutes > 0 => Action::Start { minutes },
                _ => return Err(format!("neznámá akce: {other}")),
            },
        })
    }
}

impl Surface for Timer {
    type Action = Action;

    fn reduce(&self, action: Action, now: Millis) -> Self {
        use Timer::*;
        match (*self, action) {
            (_, Action::Start { minutes }) => Running {
                ends_at: now + Millis::from(minutes) * 60_000,
            },
            (Running { ends_at }, Action::Pause) if ends_at > now => Paused {
                remaining: ends_at - now,
            },
            (Paused { remaining }, Action::Resume) => Running {
                ends_at: now + remaining,
            },
            // Pauza po uplynutí času i budík znamenají totéž: je hotovo.
            (Running { ends_at }, Action::Pause | Action::Finish) if ends_at <= now => Finished,
            (_, Action::Stop) => Idle,
            (unchanged, _) => unchanged,
        }
    }

    fn sync(&self, now: Millis) -> Self {
        self.reduce(Action::Finish, now)
    }

    fn view(&self) -> View {
        let stop = || Button::new("Stop", "stop");
        match *self {
            Timer::Idle => View {
                title: "Připraven".into(),
                text: Some("25:00".into()),
                buttons: vec![
                    Button::new("25 minut", "start:25"),
                    Button::new("1 minuta", "start:1"),
                ],
                ..View::default()
            },
            Timer::Running { ends_at } => View {
                title: "Soustředění běží".into(),
                countdown_to: Some(ends_at),
                notification: Notification::Ongoing,
                buttons: vec![Button::new("Pauza", "pause"), stop()],
                wake: Some(Wake {
                    at: ends_at,
                    action: "finish".into(),
                }),
                ..View::default()
            },
            Timer::Paused { remaining } => View {
                title: "Pozastaveno".into(),
                text: Some(clock(remaining)),
                notification: Notification::Ongoing,
                buttons: vec![Button::new("Pokračovat", "resume"), stop()],
                ..View::default()
            },
            Timer::Finished => View {
                title: "Hotovo".into(),
                text: Some("0:00".into()),
                notification: Notification::Alert,
                buttons: vec![
                    Button::new("Ještě 5 minut", "start:5"),
                    Button::new("Zavřít", "stop"),
                ],
                ..View::default()
            },
        }
    }
}

fn clock(millis: Millis) -> String {
    let seconds = millis.div_ceil(1000);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Millis = 60_000;

    fn running() -> Timer {
        Timer::default().reduce(Action::Start { minutes: 25 }, 0)
    }

    #[test]
    fn pause_keeps_remaining_time_and_resume_moves_the_end() {
        let paused = running().reduce(Action::Pause, 10 * MIN);
        assert_eq!(paused, Timer::Paused { remaining: 15 * MIN });
        assert_eq!(paused.view().text.as_deref(), Some("15:00"));
        assert_eq!(paused.view().wake, None);

        let resumed = paused.reduce(Action::Resume, 60 * MIN);
        assert_eq!(resumed, Timer::Running { ends_at: 75 * MIN });
        assert_eq!(resumed.view().wake.map(|w| w.at), Some(75 * MIN));
    }

    #[test]
    fn early_alarm_is_ignored() {
        assert_eq!(running().reduce(Action::Finish, MIN), running());
        assert_eq!(running().sync(MIN), running());
    }

    #[test]
    fn end_of_time_finishes_and_rings() {
        for timer in [
            running().reduce(Action::Finish, 25 * MIN),
            running().reduce(Action::Pause, 25 * MIN),
            running().sync(26 * MIN),
        ] {
            assert_eq!(timer, Timer::Finished);
            assert_eq!(timer.view().notification, Notification::Alert);
        }
    }

    #[test]
    fn every_button_is_a_valid_action() {
        let all = [
            Timer::Idle,
            running(),
            Timer::Paused { remaining: 1 },
            Timer::Finished,
        ];
        for button in all.iter().flat_map(|timer| timer.view().buttons) {
            assert!(button.action.parse::<Action>().is_ok(), "{}", button.action);
        }
    }
}
