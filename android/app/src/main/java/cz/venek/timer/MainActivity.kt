package cz.venek.timer

import android.Manifest
import android.app.Activity
import android.appwidget.AppWidgetManager
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var status: TextView
    private var state: State? = null
    private val handler = Handler(Looper.getMainLooper())

    /** Jen překresluje text a po uplynutí času nebo změně zvenku si sáhne pro stav. */
    private val tick = object : Runnable {
        override fun run() {
            apply("sync", state?.revision)
            handler.postDelayed(this, 500)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        status = TextView(this).apply {
            textSize = 40f
            gravity = Gravity.CENTER
        }
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            addView(status)
        }
        listOf(
            "25 minut" to "start:25",
            "1 minuta" to "start:1",
            "Pauza" to "pause",
            "Pokračovat" to "resume",
            "Stop" to "stop",
        ).forEach { (label, action) ->
            layout.addView(Button(this).apply {
                text = label
                setOnClickListener { apply(action) }
            })
        }
        layout.addView(Button(this).apply {
            text = "Přidat widget na plochu"
            setOnClickListener {
                getSystemService(AppWidgetManager::class.java)
                    .requestPinAppWidget(TimerWidget.component(context), null, null)
            }
        })
        setContentView(layout)

        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
        }
    }

    override fun onResume() {
        super.onResume()
        state = null // po návratu (i po udělení oprávnění) vše překreslit
        tick.run()
    }

    override fun onPause() {
        handler.removeCallbacks(tick)
        super.onPause()
    }

    private fun apply(action: String, shown: Long? = null) {
        state = Core.run(this, action, shown = shown) ?: return
        val current = state ?: return
        status.text = when (current.status) {
            "running" -> Surfaces.clock((current.endsAt - System.currentTimeMillis()).coerceAtLeast(0))
            "paused" -> "Pauza ${Surfaces.clock(current.remaining)}"
            "finished" -> "Hotovo"
            else -> "Připraven"
        }
    }
}
