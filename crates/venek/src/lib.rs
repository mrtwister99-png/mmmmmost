//! Venek: tvoje Rust appka, i když neběží.
//!
//! Appka napíše stav, akce a to, co má být vidět venku ([`Surface`]).
//! Notifikaci, widget a budík z toho udělá androidí část knihovny.

#[cfg(target_os = "android")]
pub mod android;
mod store;

pub use store::dispatch;

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::str::FromStr;

/// Čas v milisekundách od 1. 1. 1970.
pub type Millis = u64;

/// Vystaví typ se [`Surface`] pro `cz.venek.Venek` v Kotlinu.
/// Jméno sestavené knihovny patří v manifestu do `venek.library`.
#[macro_export]
macro_rules! export {
    ($surface:ty) => {
        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        pub extern "system" fn Java_cz_venek_Venek_dispatch<'local>(
            env: $crate::android::JNIEnv<'local>,
            _class: $crate::android::JClass<'local>,
            dir: $crate::android::JString<'local>,
            action: $crate::android::JString<'local>,
            seen: $crate::android::sys::jlong,
            now: $crate::android::sys::jlong,
        ) -> $crate::android::sys::jstring {
            $crate::android::dispatch::<$surface>(env, dir, action, seen, now)
        }
    };
}

/// Co musí appka dodat. Hodnota typu je celý její stav.
pub trait Surface: Sized + Clone + PartialEq + Default + Serialize + DeserializeOwned {
    /// Akce, kterou jde poslat z tlačítka venku: data, ne closure.
    type Action: FromStr<Err: std::fmt::Display>;

    /// Čistá funkce: nový stav po akci.
    fn reduce(&self, action: Self::Action, now: Millis) -> Self;

    /// Stav se čte bez akce (otevření appky, restart telefonu).
    /// Tady se dožene, co mezitím uplynulo.
    fn sync(&self, _now: Millis) -> Self {
        self.clone()
    }

    /// Co ukázat venku.
    fn view(&self) -> View;
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct View {
    pub title: String,
    pub text: Option<String>,
    /// Odpočet do tohoto času kreslí systém, místo `text`.
    pub countdown_to: Option<Millis>,
    pub progress: Option<Progress>,
    pub notification: Notification,
    /// Notifikace ukáže nejvýš tři, widget dvě.
    pub buttons: Vec<Button>,
    pub wake: Option<Wake>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Notification {
    #[default]
    Hidden,
    /// Tichá, drží se, dokud se stav nezmění.
    Ongoing,
    /// Zazvoní jednou pro každou změnu stavu.
    Alert,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Button {
    pub label: String,
    pub action: String,
}

impl Button {
    pub fn new(label: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            action: action.into(),
        }
    }
}

/// Kolik z celku je hotovo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub done: u32,
    pub total: u32,
}

/// Budík: v daný čas pošli akci.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Wake {
    pub at: Millis,
    pub action: String,
}

/// Výsledek jedné akce.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Frame {
    /// Zvyšuje se při každé změně stavu. Tlačítko venku si nese revizi,
    /// se kterou bylo nakresleno.
    pub revision: u64,
    pub view: View,
}
