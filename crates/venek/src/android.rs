//! JNI vrstva. Appka ji zapojí makrem [`export!`](crate::export).

use crate::Surface;
use jni::sys::{jlong, jstring};
use std::path::Path;

pub use jni::JNIEnv;
pub use jni::objects::{JClass, JString};
pub use jni::sys;

/// Provede akci a vrátí `Frame` jako JSON, při chybě `{"error": "..."}`.
/// `seen < 0` znamená „bez revize“.
pub fn dispatch<'local, S: Surface>(
    mut env: JNIEnv<'local>,
    dir: JString<'local>,
    action: JString<'local>,
    seen: jlong,
    now: jlong,
) -> jstring {
    let result = (|| -> Result<String, Box<dyn std::error::Error>> {
        let dir: String = env.get_string(&dir)?.into();
        let action: String = env.get_string(&action)?.into();
        let frame = crate::dispatch::<S>(
            Path::new(&dir),
            &action,
            u64::try_from(seen).ok(),
            u64::try_from(now)?,
        )?;
        Ok(serde_json::to_string(&frame)?)
    })();

    let json = result
        .unwrap_or_else(|error| serde_json::json!({ "error": error.to_string() }).to_string());
    env.new_string(json)
        .map_or(std::ptr::null_mut(), |text| text.into_raw())
}
