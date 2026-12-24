package cz.venek.timer

import android.content.Context
import android.util.Log
import org.json.JSONObject

data class State(
    val revision: Long,
    val status: String,
    val endsAt: Long,
    val remaining: Long,
)

/** Most do Rustu. Logika timeru je celá tam. */
object Core {
    init {
        System.loadLibrary("venek")
    }

    @JvmStatic
    private external fun dispatch(dir: String, action: String, seen: Long, now: Long): String

    /**
     * Provede akci v Rustu a překreslí všechno venku podle nového stavu.
     * S `shown` překreslí jen tehdy, když se revize od té zobrazené liší.
     */
    fun run(context: Context, action: String, seen: Long = -1, shown: Long? = null): State? {
        val json = dispatch(context.filesDir.path, action, seen, System.currentTimeMillis())
        val o = JSONObject(json)
        if (o.has("error")) {
            Log.e("venek", "akce $action selhala: ${o.getString("error")}")
            return null
        }
        val state = State(
            o.getLong("revision"),
            o.getString("status"),
            o.optLong("ends_at"),
            o.optLong("remaining"),
        )
        if (state.revision != shown) {
            Log.i("venek", "akce $action (viděná revize $seen) -> $json")
            Surfaces.render(context, state)
        }
        return state
    }
}
