package cz.venek.timer

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri

/**
 * Promítne stav ven: notifikace, widget a budík. Vždy se kreslí celé ze stavu,
 * takže opakované volání ničemu nevadí.
 */
object Surfaces {
    private const val CHANNEL = "timer"
    private const val DONE_CHANNEL = "done"
    private const val ID = 1

    fun render(context: Context, state: State) {
        val notifications = context.getSystemService(NotificationManager::class.java)
        notifications.createNotificationChannel(
            NotificationChannel(CHANNEL, "Běžící timer", NotificationManager.IMPORTANCE_LOW),
        )
        notifications.createNotificationChannel(
            NotificationChannel(DONE_CHANNEL, "Konec timeru", NotificationManager.IMPORTANCE_HIGH),
        )

        schedule(context, state)
        TimerWidget.render(context, state)

        val open = PendingIntent.getActivity(
            context, 0, Intent(context, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE,
        )
        fun builder(channel: String) = Notification.Builder(context, channel)
            .setSmallIcon(android.R.drawable.ic_lock_idle_alarm)
            .setContentIntent(open)
            .setOnlyAlertOnce(true)

        val notification = when (state.status) {
            "running" -> builder(CHANNEL)
                .setContentTitle("Soustředění běží")
                .setOngoing(true)
                .setWhen(state.endsAt)
                .setShowWhen(true)
                .setUsesChronometer(true)
                .setChronometerCountDown(true)
                .addAction(button(context, "Pauza", "pause", state))
                .addAction(button(context, "Stop", "stop", state))
            "paused" -> builder(CHANNEL)
                .setContentTitle("Pozastaveno")
                .setContentText("Zbývá ${clock(state.remaining)}")
                .setOngoing(true)
                .setShowWhen(false)
                .addAction(button(context, "Pokračovat", "resume", state))
                .addAction(button(context, "Stop", "stop", state))
            "finished" -> builder(DONE_CHANNEL)
                .setContentTitle("Hotovo")
                .addAction(button(context, "Ještě 5 minut", "start:5", state))
            else -> null
        }

        if (notification == null) notifications.cancel(ID)
        else notifications.notify(ID, notification.build())
    }

    fun clock(millis: Long): String {
        val seconds = (millis + 999) / 1000
        return "%d:%02d".format(seconds / 60, seconds % 60)
    }

    private fun schedule(context: Context, state: State) {
        val alarms = context.getSystemService(AlarmManager::class.java)
        val finish = broadcast(context, "finish", -1)
        if (state.status == "running") {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, state.endsAt, finish)
        } else {
            alarms.cancel(finish)
        }
    }

    private fun button(context: Context, label: String, action: String, state: State) =
        Notification.Action.Builder(null, label, broadcast(context, action, state.revision)).build()

    /** Akce v datové URI, aby každé tlačítko mělo vlastní PendingIntent. */
    fun broadcast(context: Context, action: String, seen: Long): PendingIntent {
        val intent = Intent(context, ActionReceiver::class.java)
            .setData(Uri.fromParts("venek", action, null))
            .putExtra(ActionReceiver.SEEN, seen)
        return PendingIntent.getBroadcast(
            context, 0, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
