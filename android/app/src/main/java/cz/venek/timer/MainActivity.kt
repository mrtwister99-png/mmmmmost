package cz.venek.timer

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import cz.venek.Frame
import cz.venek.Venek
import cz.venek.VenekWidget

class MainActivity : Activity() {
    private lateinit var status: TextView
    private var frame: Frame? = null
    private val handler = Handler(Looper.getMainLooper())

    /** Jen překresluje text a po uplynutí času nebo změně zvenku si sáhne pro stav. */
    private val tick = object : Runnable {
        override fun run() {
            apply("sync", frame?.revision)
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
        fun button(label: String, onClick: () -> Unit) {
            layout.addView(Button(this).apply {
                text = label
                setOnClickListener { onClick() }
            })
        }
        button("25 minut") { apply("start:25") }
        button("1 minuta") { apply("start:1") }
        button("Pauza") { apply("pause") }
        button("Pokračovat") { apply("resume") }
        button("Stop") { apply("stop") }
        button("Přidat widget na plochu") { VenekWidget.pin(this) }
        setContentView(layout)

        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
        }
    }

    override fun onResume() {
        super.onResume()
        frame = null // po návratu (i po udělení oprávnění) vše překreslit
        tick.run()
    }

    override fun onPause() {
        handler.removeCallbacks(tick)
        super.onPause()
    }

    private fun apply(action: String, shown: Long? = null) {
        val current = Venek.run(this, action, shown = shown) ?: return
        frame = current
        val countdown = current.countdownTo
        status.text = if (countdown != null) {
            val seconds = ((countdown - System.currentTimeMillis()).coerceAtLeast(0) + 999) / 1000
            "%d:%02d".format(seconds / 60, seconds % 60)
        } else {
            "${current.title}\n${current.text.orEmpty()}"
        }
    }
}
