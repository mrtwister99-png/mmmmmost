package cz.venek

import android.content.Context
import android.util.Log
import org.json.JSONObject

data class Button(val label: String, val action: String)

data class Wake(val at: Long, val action: String)

/** Co má být vidět venku. Popisuje to Rust, tady se to jen kreslí. */
data class Frame(
    val revision: Long,
    val title: String,
    val text: String?,
    val countdownTo: Long?,
    /** `hidden`, `ongoing` nebo `alert`. */
    val notification: String,
    val buttons: List<Button>,
    val wake: Wake?,
)

/** Most do Rustu. Logika appky je celá tam. */
object Venek {
    private const val TAG = "venek"

    init {
        // Knihovna appky: její Rust se `venek::export!`.
        System.loadLibrary("venek_app")
    }

    @JvmStatic
    private external fun dispatch(dir: String, action: String, seen: Long, now: Long): String

    /**
     * Provede akci v Rustu a překreslí všechno venku podle nového stavu.
     * S `shown` překreslí jen tehdy, když se revize od té zobrazené liší.
     */
    fun run(context: Context, action: String, seen: Long = -1, shown: Long? = null): Frame? {
        val json = dispatch(context.filesDir.path, action, seen, System.currentTimeMillis())
        val o = JSONObject(json)
        if (o.has("error")) {
            Log.e(TAG, "akce $action selhala: ${o.getString("error")}")
            return null
        }
        val frame = parse(o)
        if (frame.revision != shown) {
            Log.i(TAG, "akce $action (viděná revize $seen) -> $json")
            Surfaces.render(context, frame)
        }
        return frame
    }

    private fun parse(o: JSONObject): Frame {
        val view = o.getJSONObject("view")
        val buttons = view.getJSONArray("buttons")
        return Frame(
            revision = o.getLong("revision"),
            title = view.getString("title"),
            text = if (view.isNull("text")) null else view.getString("text"),
            countdownTo = if (view.isNull("countdown_to")) null else view.getLong("countdown_to"),
            notification = view.getString("notification"),
            buttons = List(buttons.length()) {
                val button = buttons.getJSONObject(it)
                Button(button.getString("label"), button.getString("action"))
            },
            wake = view.optJSONObject("wake")?.let { Wake(it.getLong("at"), it.getString("action")) },
        )
    }
}
