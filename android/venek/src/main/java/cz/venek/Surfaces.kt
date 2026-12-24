package cz.venek

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.app.Notification as SystemNotification

/**
 * Promítne stav ven: notifikace, widget a budík. Vždy se kreslí celé ze stavu,
 * takže opakované volání ničemu nevadí.
 */
internal object Surfaces {
    private const val QUIET_CHANNEL = "venek.ongoing"
    private const val ALERT_CHANNEL = "venek.alert"

    // Zvonící notifikace má vlastní ID: přepsání tiché by nezazvonilo.
    private const val QUIET_ID = 1
    private const val ALERT_ID = 2

    fun render(context: Context, frame: Frame) {
        schedule(context, frame)
        VenekWidget.render(context, frame)
        notify(context, frame)
    }

    private fun notify(context: Context, frame: Frame) {
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(
            NotificationChannel(QUIET_CHANNEL, "Průběh", NotificationManager.IMPORTANCE_LOW),
        )
        manager.createNotificationChannel(
            NotificationChannel(ALERT_CHANNEL, "Upozornění", NotificationManager.IMPORTANCE_HIGH)
                .apply { enableVibration(true) },
        )

        when (frame.notification) {
            "ongoing" -> {
                manager.cancel(ALERT_ID)
                manager.notify(
                    QUIET_ID,
                    build(context, frame, QUIET_CHANNEL).setOngoing(true).setOnlyAlertOnce(true).build(),
                )
            }
            "alert" -> {
                manager.cancel(QUIET_ID)
                // Zazvonit jen jednou pro jednu změnu stavu, ne při každém otevření appky.
                val seen = context.getSharedPreferences("venek", Context.MODE_PRIVATE)
                if (seen.getLong("alerted", -1) != frame.revision) {
                    manager.notify(ALERT_ID, build(context, frame, ALERT_CHANNEL).build())
                    seen.edit().putLong("alerted", frame.revision).apply()
                }
            }
            else -> {
                manager.cancel(QUIET_ID)
                manager.cancel(ALERT_ID)
            }
        }
    }

    private fun build(context: Context, frame: Frame, channel: String): SystemNotification.Builder {
        val open = PendingIntent.getActivity(
            context,
            0,
            context.packageManager.getLaunchIntentForPackage(context.packageName),
            PendingIntent.FLAG_IMMUTABLE,
        )
        val builder = SystemNotification.Builder(context, channel)
            .setSmallIcon(android.R.drawable.ic_lock_idle_alarm)
            .setContentIntent(open)
            .setContentTitle(frame.title)
        if (frame.countdownTo != null) {
            builder.setWhen(frame.countdownTo)
                .setShowWhen(true)
                .setUsesChronometer(true)
                .setChronometerCountDown(true)
        } else {
            builder.setContentText(frame.text).setShowWhen(false)
        }
        frame.progress?.let { builder.setProgress(it.total, it.done, false) }
        frame.buttons.take(3).forEachIndexed { index, button ->
            val intent = broadcast(context, "button$index", button.action, frame.revision)
            builder.addAction(SystemNotification.Action.Builder(null, button.label, intent).build())
        }
        return builder
    }

    private fun schedule(context: Context, frame: Frame) {
        val alarms = context.getSystemService(AlarmManager::class.java)
        val wake = frame.wake
        if (wake != null) {
            val intent = broadcast(context, "wake", wake.action, -1)
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, wake.at, intent)
        } else {
            alarms.cancel(broadcast(context, "wake", "", -1))
        }
    }

    /** `slot` odlišuje PendingIntenty od sebe, akce a revize jdou v datech navíc. */
    fun broadcast(context: Context, slot: String, action: String, seen: Long): PendingIntent {
        val intent = Intent(context, ActionReceiver::class.java)
            .setData(Uri.fromParts("venek", slot, null))
            .putExtra(ActionReceiver.ACTION, action)
            .putExtra(ActionReceiver.SEEN, seen)
        return PendingIntent.getBroadcast(
            context, 0, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
