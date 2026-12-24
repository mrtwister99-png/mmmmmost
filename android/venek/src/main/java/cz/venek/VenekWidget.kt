package cz.venek

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.os.SystemClock
import android.view.View
import android.widget.RemoteViews

/** Widget na ploše. Stejný stav a stejné akce jako notifikace. */
class VenekWidget : AppWidgetProvider() {
    /** Po přidání widgetu a po restartu telefonu. */
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        Venek.run(context, "sync")
    }

    companion object {
        private val SLOTS = intArrayOf(R.id.venek_first, R.id.venek_second)

        /** Nabídne uživateli přidání widgetu na plochu. */
        fun pin(context: Context) {
            context.getSystemService(AppWidgetManager::class.java)
                .requestPinAppWidget(component(context), null, null)
        }

        private fun component(context: Context) = ComponentName(context, VenekWidget::class.java)

        internal fun render(context: Context, frame: Frame) {
            val views = RemoteViews(context.packageName, R.layout.venek_widget)
            val countdown = frame.countdownTo

            views.setTextViewText(R.id.venek_title, frame.title)
            views.setViewVisibility(R.id.venek_countdown, if (countdown != null) View.VISIBLE else View.GONE)
            views.setViewVisibility(R.id.venek_time, if (countdown != null) View.GONE else View.VISIBLE)
            views.setTextViewText(R.id.venek_time, frame.text.orEmpty())
            if (countdown != null) {
                // Chronometer počítá od startu telefonu, ne od roku 1970.
                val base = SystemClock.elapsedRealtime() + countdown - System.currentTimeMillis()
                views.setChronometerCountDown(R.id.venek_countdown, true)
                views.setChronometer(R.id.venek_countdown, base, null, true)
            }

            val progress = frame.progress
            views.setViewVisibility(R.id.venek_progress, if (progress != null) View.VISIBLE else View.GONE)
            if (progress != null) views.setProgressBar(R.id.venek_progress, progress.total, progress.done, false)

            SLOTS.forEachIndexed { index, id ->
                val button = frame.buttons.getOrNull(index)
                views.setViewVisibility(id, if (button == null) View.GONE else View.VISIBLE)
                if (button != null) {
                    views.setTextViewText(id, button.label)
                    views.setOnClickPendingIntent(
                        id,
                        Surfaces.broadcast(context, "button$index", button.action, frame.revision),
                    )
                }
            }

            AppWidgetManager.getInstance(context).updateAppWidget(component(context), views)
        }
    }
}
