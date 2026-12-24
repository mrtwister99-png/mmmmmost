package cz.venek

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Tlačítka venku a budík. Android kvůli němu nastartuje proces bez okna,
 * takže Rust běží i se zavřenou appkou.
 */
class ActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.getStringExtra(ACTION) ?: return
        Venek.run(context, action, intent.getLongExtra(SEEN, -1))
    }

    internal companion object {
        const val ACTION = "action"
        const val SEEN = "seen"
    }
}

/** Restart telefonu maže budíky i notifikace, obnoví se ze stavu. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Venek.run(context, "sync")
    }
}
