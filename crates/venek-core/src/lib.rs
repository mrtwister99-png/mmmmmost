//! Stavový automat focus timeru. Stejný kód běží z appky i z receiveru,
//! když appka není spuštěná.

mod store;

pub use store::dispatch;

use serde::{Deserialize, Serialize};

/// Čas v milisekundách od 1. 1. 1970.
pub type Millis = u64;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct State {
    /// Zvyšuje se při každé změně. Tlačítko venku si nese revizi,
    /// se kterou bylo nakresleno.
    pub revision: u64,
    #[serde(flatten)]
    pub timer: Timer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start { minutes: u32 },
    Pause,
    Resume,
    Stop,
    /// Zazvonil budík.
    Finish,
    /// Nic nemění, jen vrátí aktuální stav (překreslení, restart telefonu).
    Sync,
}

impl std::str::FromStr for Action {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(match text {
            "pause" => Action::Pause,
            "resume" => Action::Resume,
            "stop" => Action::Stop,
            "finish" => Action::Finish,
            "sync" => Action::Sync,
            other => match other.strip_prefix("start:").map(str::parse) {
                Some(Ok(minutes)) if minutes > 0 => Action::Start { minutes },
                _ => return Err(format!("neznámá akce: {other}")),
            },
        })
    }
}

/// Čistá funkce. `seen` je revize, kterou uživatel viděl, když klepl;
/// `None` znamená, že akce na revizi nezávisí.
///
/// Zastaralé nebo nesmyslné klepnutí stav nezmění.
pub fn reduce(state: State, action: Action, seen: Option<u64>, now: Millis) -> State {
    if seen.is_some_and(|revision| revision != state.revision) {
        return state;
    }

    use Timer::*;
    let timer = match (state.timer, action) {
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
        (Running { ends_at }, Action::Pause | Action::Finish | Action::Sync) if ends_at <= now => {
            Finished
        }
        (_, Action::Stop) => Idle,
        (unchanged, _) => unchanged,
    };

    if timer == state.timer {
        state
    } else {
        State {
            revision: state.revision + 1,
            timer,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Millis = 60_000;

    fn running() -> State {
        reduce(State::default(), Action::Start { minutes: 25 }, None, 0)
    }

    #[test]
    fn pause_keeps_remaining_time_and_resume_moves_the_end() {
        let paused = reduce(running(), Action::Pause, Some(1), 10 * MIN);
        assert_eq!(paused.timer, Timer::Paused { remaining: 15 * MIN });

        let resumed = reduce(paused, Action::Resume, Some(2), 60 * MIN);
        assert_eq!(resumed.timer, Timer::Running { ends_at: 75 * MIN });
        assert_eq!(resumed.revision, 3);
    }

    #[test]
    fn same_button_twice_changes_nothing() {
        let once = reduce(running(), Action::Pause, Some(1), MIN);
        let twice = reduce(once, Action::Pause, Some(1), 2 * MIN);
        assert_eq!(once, twice);
    }

    #[test]
    fn stale_stop_button_does_not_kill_a_newer_timer() {
        let restarted = reduce(running(), Action::Start { minutes: 5 }, None, MIN);
        assert_eq!(reduce(restarted, Action::Stop, Some(1), MIN), restarted);
    }

    #[test]
    fn early_alarm_is_ignored() {
        assert_eq!(reduce(running(), Action::Finish, None, MIN), running());
    }

    #[test]
    fn alarm_or_late_pause_finishes() {
        for action in [Action::Finish, Action::Pause, Action::Sync] {
            assert_eq!(
                reduce(running(), action, None, 25 * MIN).timer,
                Timer::Finished
            );
        }
    }

    #[test]
    fn parses_actions() {
        assert_eq!("start:25".parse(), Ok(Action::Start { minutes: 25 }));
        assert_eq!("pause".parse(), Ok(Action::Pause));
        assert!("start:0".parse::<Action>().is_err());
        assert!("boom".parse::<Action>().is_err());
    }
}
