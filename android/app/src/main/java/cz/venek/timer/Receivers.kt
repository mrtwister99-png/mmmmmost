package cz.venek.timer

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Tlačítka venku a budík. Android kvůli němu nastartuje proces bez okna,
 * takže Rust běží i se zavřenou appkou.
 */
class ActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.data?.schemeSpecificPart ?: return
        Core.run(context, action, intent.getLongExtra(SEEN, -1))
    }

    companion object {
        const val SEEN = "seen"
    }
}

/** Restart telefonu maže budíky i notifikace, obnoví se ze stavu. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Core.run(context, "sync")
    }
}
