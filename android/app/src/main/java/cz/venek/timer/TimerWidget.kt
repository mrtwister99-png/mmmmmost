package cz.venek.timer

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.os.SystemClock
import android.view.View
import android.widget.RemoteViews

/** Widget na ploše. Stejný stav a stejné akce jako notifikace. */
class TimerWidget : AppWidgetProvider() {
    /** Po přidání widgetu a po restartu telefonu. */
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        Core.run(context, "sync")
    }

    companion object {
        fun component(context: Context) = ComponentName(context, TimerWidget::class.java)

        fun render(context: Context, state: State) {
            val views = RemoteViews(context.packageName, R.layout.timer_widget)
            val running = state.status == "running"

            views.setViewVisibility(R.id.widget_countdown, if (running) View.VISIBLE else View.GONE)
            views.setViewVisibility(R.id.widget_time, if (running) View.GONE else View.VISIBLE)
            // Chronometer počítá od startu telefonu, ne od roku 1970.
            val base = SystemClock.elapsedRealtime() + state.endsAt - System.currentTimeMillis()
            views.setChronometerCountDown(R.id.widget_countdown, true)
            views.setChronometer(R.id.widget_countdown, base, null, running)

            fun button(id: Int, label: String?, action: String = "") {
                views.setViewVisibility(id, if (label == null) View.GONE else View.VISIBLE)
                if (label == null) return
                views.setTextViewText(id, label)
                views.setOnClickPendingIntent(id, Surfaces.broadcast(context, action, state.revision))
            }

            val (title, time) = when (state.status) {
                "running" -> "Soustředění běží" to ""
                "paused" -> "Pozastaveno" to Surfaces.clock(state.remaining)
                "finished" -> "Hotovo" to "0:00"
                else -> "Připraven" to "25:00"
            }
            views.setTextViewText(R.id.widget_title, title)
            views.setTextViewText(R.id.widget_time, time)

            when (state.status) {
                "running" -> {
                    button(R.id.widget_first, "Pauza", "pause")
                    button(R.id.widget_second, "Stop", "stop")
                }
                "paused" -> {
                    button(R.id.widget_first, "Pokračovat", "resume")
                    button(R.id.widget_second, "Stop", "stop")
                }
                "finished" -> {
                    button(R.id.widget_first, "Ještě 5 minut", "start:5")
                    button(R.id.widget_second, "Zavřít", "stop")
                }
                else -> {
                    button(R.id.widget_first, "Start", "start:25")
                    button(R.id.widget_second, null)
                }
            }

            AppWidgetManager.getInstance(context).updateAppWidget(component(context), views)
        }
    }
}
