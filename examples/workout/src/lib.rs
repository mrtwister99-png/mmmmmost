//! Trénink: série a pauzy mezi nimi. Celá appka je tenhle soubor,
//! Kotlin žádný.

use serde::{Deserialize, Serialize};
use venek::{Button, Millis, Notification, Progress, Surface, View, Wake};

venek::export!(Workout);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    sets: u32,
    rest_seconds: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Workout {
    #[default]
    Idle,
    /// Cvičí se. `rested` znamená, že právě doběhla pauza a má se ozvat.
    Set { plan: Plan, done: u32, rested: bool },
    Rest { plan: Plan, done: u32, ends_at: Millis },
    Finished { plan: Plan },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start(Plan),
    SetDone,
    Skip,
    /// Zazvonil budík na konci pauzy.
    RestOver,
    Stop,
}

impl std::str::FromStr for Action {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let unknown = || format!("neznámá akce: {text}");
        Ok(match text {
            "done" => Action::SetDone,
            "skip" => Action::Skip,
            "rest_over" => Action::RestOver,
            "stop" => Action::Stop,
            // start:<počet sérií>:<pauza v sekundách>
            other => {
                let (sets, rest) = other
                    .strip_prefix("start:")
                    .and_then(|plan| plan.split_once(':'))
                    .ok_or_else(unknown)?;
                let plan = Plan {
                    sets: sets.parse().map_err(|_| unknown())?,
                    rest_seconds: rest.parse().map_err(|_| unknown())?,
                };
                if plan.sets == 0 {
                    return Err(unknown());
                }
                Action::Start(plan)
            }
        })
    }
}

impl Surface for Workout {
    type Action = Action;

    fn reduce(&self, action: Action, now: Millis) -> Self {
        use Workout::*;
        match (*self, action) {
            (_, Action::Start(plan)) => Set {
                plan,
                done: 0,
                rested: false,
            },
            (_, Action::Stop) => Idle,
            (Set { plan, done, .. }, Action::SetDone) if done + 1 >= plan.sets => Finished { plan },
            (Set { plan, done, .. }, Action::SetDone) => Rest {
                plan,
                done: done + 1,
                ends_at: now + Millis::from(plan.rest_seconds) * 1000,
            },
            (Rest { plan, done, .. }, Action::Skip) => Set {
                plan,
                done,
                rested: false,
            },
            (Rest { plan, done, ends_at }, Action::RestOver) if ends_at <= now => Set {
                plan,
                done,
                rested: true,
            },
            (unchanged, _) => unchanged,
        }
    }

    fn sync(&self, now: Millis) -> Self {
        self.reduce(Action::RestOver, now)
    }

    fn view(&self) -> View {
        let stop = || Button::new("Konec", "stop");
        match *self {
            Workout::Idle => View {
                title: "Trénink".into(),
                text: Some("Připraven".into()),
                buttons: vec![
                    Button::new("5 sérií", "start:5:90"),
                    Button::new("Zkouška", "start:3:10"),
                ],
                ..View::default()
            },
            Workout::Set { plan, done, rested } => View {
                title: format!("Série {} z {}", done + 1, plan.sets),
                text: Some("Cvič".into()),
                progress: Some(Progress {
                    done,
                    total: plan.sets,
                }),
                notification: if rested {
                    Notification::Alert
                } else {
                    Notification::Ongoing
                },
                buttons: vec![Button::new("Odcvičeno", "done"), stop()],
                ..View::default()
            },
            Workout::Rest { plan, done, ends_at } => View {
                title: "Pauza".into(),
                countdown_to: Some(ends_at),
                progress: Some(Progress {
                    done,
                    total: plan.sets,
                }),
                notification: Notification::Ongoing,
                buttons: vec![Button::new("Přeskočit", "skip"), stop()],
                wake: Some(Wake {
                    at: ends_at,
                    action: "rest_over".into(),
                }),
                ..View::default()
            },
            Workout::Finished { plan } => View {
                title: "Trénink hotový".into(),
                text: Some(format!("Série: {}", plan.sets)),
                progress: Some(Progress {
                    done: plan.sets,
                    total: plan.sets,
                }),
                buttons: vec![Button::new("Zavřít", "stop")],
                ..View::default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(state: Workout, action: &str, now: Millis) -> Workout {
        state.reduce(action.parse().unwrap(), now)
    }

    #[test]
    fn whole_workout() {
        let set = act(Workout::default(), "start:2:10", 0);
        assert_eq!(set.view().title, "Série 1 z 2");

        let rest = act(set, "done", 1_000);
        assert_eq!(rest.view().wake.map(|w| w.at), Some(11_000));
        assert_eq!(rest.sync(5_000), rest);

        let next = rest.sync(11_000);
        assert_eq!(next.view().notification, Notification::Alert);
        assert_eq!(next.view().title, "Série 2 z 2");

        let finished = act(next, "done", 20_000);
        assert_eq!(finished.view().title, "Trénink hotový");
        assert_eq!(act(finished, "stop", 0), Workout::Idle);
    }

    #[test]
    fn skipped_rest_does_not_ring() {
        let rest = act(act(Workout::default(), "start:3:60", 0), "done", 0);
        assert_eq!(
            act(rest, "skip", 1_000).view().notification,
            Notification::Ongoing
        );
    }

    #[test]
    fn every_button_is_a_valid_action() {
        let set = act(Workout::default(), "start:3:10", 0);
        let states = [Workout::Idle, set, act(set, "done", 0)];
        for button in states.iter().flat_map(|state| state.view().buttons) {
            assert!(button.action.parse::<Action>().is_ok(), "{}", button.action);
        }
        assert!("start:0:10".parse::<Action>().is_err());
    }
}
