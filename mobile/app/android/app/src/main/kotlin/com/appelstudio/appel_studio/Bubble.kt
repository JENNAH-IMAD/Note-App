package com.appelstudio.appel_studio

import android.animation.ObjectAnimator
import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.graphics.PixelFormat
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.hardware.display.DisplayManager
import android.net.Uri
import android.os.Build
import android.os.SystemClock
import android.provider.Settings
import android.view.Display
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.WindowManager
import android.view.animation.OvershootInterpolator
import android.widget.Chronometer
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.abs

/**
 * Floating island over the other apps while a capture runs, like the Mini
 * Studio of Windows: red dot, clock and source; a touch unfolds Pause,
 * Arrêter and Ouvrir. It can be dragged anywhere on the screen.
 */
object Bubble {
    /** Forwards "pause" and "stop" to Dart. */
    var listener: ((String) -> Unit)? = null

    private var window: WindowManager? = null
    private var root: LinearLayout? = null
    private var clock: Chronometer? = null
    private var dot: View? = null
    private var pulse: ObjectAnimator? = null
    private var label: TextView? = null
    private var pauseButton: TextView? = null

    private const val RED = 0xffff3b30.toInt()
    private const val ORANGE = 0xffff9f0a.toInt()
    private const val GREY = 0xffa1a1a6.toInt()

    fun allowed(c: Context) = Build.VERSION.SDK_INT < 23 || Settings.canDrawOverlays(c)

    /** Opens the system page where the user allows the display over other apps. */
    fun ask(c: Context) {
        if (Build.VERSION.SDK_INT < 23) return
        c.startActivity(
            Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:${c.packageName}"))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
    }

    fun show(app: Context, elapsed: Long, paused: Boolean, source: String) {
        if (!allowed(app)) return
        if (root == null) create(app)
        clock?.apply {
            base = SystemClock.elapsedRealtime() - elapsed
            if (paused) stop() else start()
        }
        dot?.background = circle(if (paused) ORANGE else RED)
        if (paused) pulse?.pause() else pulse?.resume()
        label?.text = if (paused) "En pause" else source
        pauseButton?.text = if (paused) "Reprendre" else "Pause"
    }

    fun hide() {
        pulse?.cancel()
        root?.let { runCatching { window?.removeView(it) } }
        root = null
        clock = null
        dot = null
        pulse = null
        label = null
        pauseButton = null
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun create(app: Context) {
        // A window context is the way Android 11+ expects overlays to be made.
        val context = if (Build.VERSION.SDK_INT >= 30) {
            val display = app.getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY)
            app.createDisplayContext(display).createWindowContext(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY, null)
        } else app
        val wm = context.getSystemService(Context.WINDOW_SERVICE) as WindowManager
        window = wm
        val density = context.resources.displayMetrics.density
        fun dp(v: Int) = (v * density).toInt()

        val panel = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), dp(10), dp(14), dp(10))
            background = GradientDrawable().apply {
                setColor(0xff000000.toInt())
                cornerRadius = dp(24).toFloat()
                setStroke(dp(1), 0xff2c2c2e.toInt())
            }
            elevation = dp(10).toFloat()
        }
        val row = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val red = View(context).apply { background = circle(RED) }
        row.addView(red, LinearLayout.LayoutParams(dp(10), dp(10)))
        val time = Chronometer(context).apply {
            setTextColor(0xffffffff.toInt())
            textSize = 16f
            typeface = Typeface.DEFAULT_BOLD
            fontFeatureSettings = "tnum"
        }
        row.addView(time, LinearLayout.LayoutParams(-2, -2).apply { marginStart = dp(9) })
        val source = TextView(context).apply {
            setTextColor(GREY)
            textSize = 13f
        }
        row.addView(source, LinearLayout.LayoutParams(-2, -2).apply { marginStart = dp(9) })
        panel.addView(row)

        val buttons = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            visibility = View.GONE
        }
        fun button(text: String, bg: Int, fg: Int, click: () -> Unit) = TextView(context).apply {
            this.text = text
            setTextColor(fg)
            textSize = 13f
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
            setPadding(dp(12), dp(8), dp(12), dp(8))
            background = GradientDrawable().apply {
                setColor(bg)
                cornerRadius = dp(999).toFloat()
            }
            setOnClickListener { click() }
        }
        val pause = button("Pause", 0xff2c2c2e.toInt(), 0xffffffff.toInt()) { listener?.invoke("pause") }
        val stop = button("Arrêter", 0xffffffff.toInt(), 0xff000000.toInt()) { listener?.invoke("stop") }
        val open = button("Ouvrir", 0xff2c2c2e.toInt(), 0xffffffff.toInt()) { openApp(app) }
        for ((i, b) in listOf(pause, stop, open).withIndex()) {
            buttons.addView(b, LinearLayout.LayoutParams(-2, -2).apply { if (i > 0) marginStart = dp(6) })
        }
        panel.addView(buttons, LinearLayout.LayoutParams(-2, -2).apply { topMargin = dp(10) })

        val p = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            if (Build.VERSION.SDK_INT >= 26) WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY
            else @Suppress("DEPRECATION") WindowManager.LayoutParams.TYPE_PHONE,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = dp(16)
            y = dp(96)
        }

        // Drag anywhere; a touch without movement unfolds or folds the buttons.
        val slop = ViewConfiguration.get(context).scaledTouchSlop
        var downX = 0f
        var downY = 0f
        var startX = 0
        var startY = 0
        var moved = false
        panel.setOnTouchListener { _, e ->
            when (e.action) {
                MotionEvent.ACTION_DOWN -> {
                    downX = e.rawX; downY = e.rawY; startX = p.x; startY = p.y; moved = false
                }
                MotionEvent.ACTION_MOVE -> {
                    val dx = e.rawX - downX
                    val dy = e.rawY - downY
                    if (moved || abs(dx) > slop || abs(dy) > slop) {
                        moved = true
                        p.x = startX + dx.toInt()
                        p.y = startY + dy.toInt()
                        runCatching { wm.updateViewLayout(panel, p) }
                    }
                }
                MotionEvent.ACTION_UP -> if (!moved) {
                    val opening = buttons.visibility != View.VISIBLE
                    buttons.visibility = if (opening) View.VISIBLE else View.GONE
                    if (opening) {
                        buttons.alpha = 0f
                        buttons.scaleX = 0.9f
                        buttons.animate().alpha(1f).scaleX(1f).setDuration(260).setInterpolator(OvershootInterpolator()).start()
                    }
                    runCatching { wm.updateViewLayout(panel, p) }
                }
            }
            true
        }

        wm.addView(panel, p)
        // Drops in like the island of the app.
        panel.translationY = -dp(24).toFloat()
        panel.alpha = 0f
        panel.animate().translationY(0f).alpha(1f).setDuration(320).setInterpolator(OvershootInterpolator()).start()
        pulse = ObjectAnimator.ofFloat(red, View.ALPHA, 1f, 0.35f).apply {
            duration = 900
            repeatMode = ValueAnimator.REVERSE
            repeatCount = ValueAnimator.INFINITE
            start()
        }
        root = panel
        clock = time
        dot = red
        label = source
        pauseButton = pause
    }

    private fun circle(color: Int) = GradientDrawable().apply {
        shape = GradientDrawable.OVAL
        setColor(color)
    }

    private fun openApp(c: Context) {
        val launch = c.packageManager.getLaunchIntentForPackage(c.packageName) ?: return
        c.startActivity(launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_REORDER_TO_FRONT))
    }
}
