//! JNI vrstva. Jediná funkce: proveď akci a vrať stav jako JSON.

use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jlong, jstring};
use std::path::Path;

/// `Core.dispatch` v Kotlinu. `seen < 0` znamená „bez revize“.
/// Při chybě vrací `{"error": "..."}`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_cz_venek_timer_Core_dispatch<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    dir: JString<'local>,
    action: JString<'local>,
    seen: jlong,
    now: jlong,
) -> jstring {
    let result = (|| -> Result<String, Box<dyn std::error::Error>> {
        let dir: String = env.get_string(&dir)?.into();
        let action: String = env.get_string(&action)?.into();
        let state = venek_core::dispatch(
            Path::new(&dir),
            action.parse()?,
            u64::try_from(seen).ok(),
            u64::try_from(now)?,
        )?;
        Ok(serde_json::to_string(&state)?)
    })();

    let json = result
        .unwrap_or_else(|error| serde_json::json!({ "error": error.to_string() }).to_string());
    env.new_string(json)
        .map_or(std::ptr::null_mut(), |text| text.into_raw())
}
