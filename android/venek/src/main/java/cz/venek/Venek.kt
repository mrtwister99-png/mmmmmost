package cz.venek

import android.content.Context
import android.content.pm.PackageManager
import android.util.Log
import org.json.JSONObject

data class Button(val label: String, val action: String)

data class Wake(val at: Long, val action: String)

data class Progress(val done: Int, val total: Int)

/** Co má být vidět venku. Popisuje to Rust, tady se to jen kreslí. */
data class Frame(
    val revision: Long,
    val title: String,
    val text: String?,
    val countdownTo: Long?,
    val progress: Progress?,
    /** `hidden`, `ongoing` nebo `alert`. */
    val notification: String,
    val buttons: List<Button>,
    val wake: Wake?,
)

/** Most do Rustu. Logika appky je celá tam. */
object Venek {
    private const val TAG = "venek"

    private var loaded = false

    /** Jméno Rust knihovny appky je v manifestu pod `venek.library`. */
    @Synchronized
    private fun load(context: Context) {
        if (loaded) return
        val info = context.packageManager.getApplicationInfo(context.packageName, PackageManager.GET_META_DATA)
        System.loadLibrary(
            requireNotNull(info.metaData?.getString("venek.library")) { "V manifestu chybí venek.library" },
        )
        loaded = true
    }

    @JvmStatic
    private external fun dispatch(dir: String, action: String, seen: Long, now: Long): String

    /**
     * Provede akci v Rustu a překreslí všechno venku podle nového stavu.
     * S `shown` překreslí jen tehdy, když se revize od té zobrazené liší.
     */
    fun run(context: Context, action: String, seen: Long = -1, shown: Long? = null): Frame? {
        load(context)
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
            progress = view.optJSONObject("progress")?.let { Progress(it.getInt("done"), it.getInt("total")) },
            notification = view.getString("notification"),
            buttons = List(buttons.length()) {
                val button = buttons.getJSONObject(it)
                Button(button.getString("label"), button.getString("action"))
            },
            wake = view.optJSONObject("wake")?.let { Wake(it.getLong("at"), it.getString("action")) },
        )
    }
}
