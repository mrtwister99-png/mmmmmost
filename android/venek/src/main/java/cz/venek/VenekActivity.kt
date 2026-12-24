package cz.venek

import android.Manifest
import android.app.Activity
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.Gravity
import android.widget.Button
import android.widget.Chronometer
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView

/**
 * Hotová obrazovka appky: ukáže totéž, co je vidět venku.
 * Díky ní nemusí appka psát žádný Kotlin.
 */
class VenekActivity : Activity() {
    private var shown: Long? = null
    private val handler = Handler(Looper.getMainLooper())

    /** Sleduje, jestli se stav nezměnil zvenku nebo uplynulým časem. */
    private val tick = object : Runnable {
        override fun run() {
            apply("sync")
            handler.postDelayed(this, 500)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
        }
    }

    override fun onResume() {
        super.onResume()
        shown = null // po návratu (i po udělení oprávnění) vše překreslit
        tick.run()
    }

    override fun onPause() {
        handler.removeCallbacks(tick)
        super.onPause()
    }

    private fun apply(action: String, seen: Long = -1) {
        val frame = Venek.run(this, action, seen, shown) ?: return
        if (frame.revision != shown) {
            shown = frame.revision
            show(frame)
        }
    }

    private fun show(frame: Frame) {
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
        }
        fun text(value: String, size: Float) = TextView(this).apply {
            text = value
            textSize = size
            gravity = Gravity.CENTER
        }

        layout.addView(text(frame.title, 24f))
        val countdown = frame.countdownTo
        if (countdown != null) {
            layout.addView(Chronometer(this).apply {
                textSize = 56f
                gravity = Gravity.CENTER
                isCountDown = true
                base = SystemClock.elapsedRealtime() + countdown - System.currentTimeMillis()
                start()
            })
        } else {
            layout.addView(text(frame.text.orEmpty(), 56f))
        }
        frame.progress?.let {
            layout.addView(ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
                max = it.total
                progress = it.done
            })
        }

        fun button(label: String, onClick: () -> Unit) {
            layout.addView(Button(this).apply {
                text = label
                setOnClickListener { onClick() }
            })
        }
        frame.buttons.forEach { button(it.label) { apply(it.action, frame.revision) } }
        button("Přidat widget na plochu") { VenekWidget.pin(this) }
        setContentView(layout)
    }
}
