package com.appelstudio.appel_studio

import android.content.Intent
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.util.DisplayMetrics
import android.widget.Toast
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import kotlin.math.max
import kotlin.math.min

/** Bridge to Dart for what Flutter has no plugin for: screen capture and the floating island. */
class MainActivity : FlutterActivity() {
    private companion object {
        const val CONSENT = 4207
    }

    private var channel: MethodChannel? = null
    private var waiting: Pair<MethodChannel.Result, Intent>? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        val ch = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "appel.studio/native")
        channel = ch
        val send: (String) -> Unit = { event -> runOnUiThread { channel?.invokeMethod("event", event) } }
        ScreenService.listener = send
        Bubble.listener = send
        ch.setMethodCallHandler(::handle)
    }

    override fun cleanUpFlutterEngine(flutterEngine: FlutterEngine) {
        channel?.setMethodCallHandler(null)
        channel = null
        super.cleanUpFlutterEngine(flutterEngine)
    }

    private fun handle(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "screenStart" -> screenStart(call, result)
            "screenPause" -> result.success(ScreenService.current?.pause(call.argument<Boolean>("on") == true) ?: false)
            "screenStop" -> result.success(ScreenService.current?.finish(call.argument<Boolean>("keep") != false))
            "screenLevel" -> result.success(ScreenService.current?.level() ?: 0.0)
            "overlayAllowed" -> result.success(Bubble.allowed(this))
            "overlayAsk" -> {
                Bubble.ask(this)
                result.success(null)
            }
            "overlayShow" -> {
                Bubble.show(
                    applicationContext,
                    (call.argument<Number>("elapsed") ?: 0).toLong(),
                    call.argument<Boolean>("paused") == true,
                    call.argument<String>("source") ?: "",
                )
                result.success(null)
            }
            "overlayHide" -> {
                Bubble.hide()
                result.success(null)
            }
            "toast" -> {
                Toast.makeText(this, call.argument<String>("text") ?: "", Toast.LENGTH_SHORT).show()
                result.success(null)
            }
            else -> result.notImplemented()
        }
    }

    /** Asks Android for the screen, then starts the service; true once it records. */
    private fun screenStart(call: MethodCall, result: MethodChannel.Result) {
        if (waiting != null || ScreenService.current != null) {
            result.success(false)
            return
        }
        // Real size of the screen, scaled to what video encoders accept (1080p at most).
        val (w, h) = if (Build.VERSION.SDK_INT >= 30) {
            windowManager.currentWindowMetrics.bounds.let { it.width() to it.height() }
        } else {
            val m = DisplayMetrics()
            @Suppress("DEPRECATION") windowManager.defaultDisplay.getRealMetrics(m)
            m.widthPixels to m.heightPixels
        }
        val scale = min(1.0, min(1920.0 / max(w, h), 1080.0 / min(w, h)))
        val service = Intent(this, ScreenService::class.java)
            .setAction(ScreenService.START)
            .putExtra("path", call.argument<String>("path"))
            .putExtra("title", call.argument<String>("title"))
            .putExtra("mic", call.argument<Boolean>("mic") != false)
            .putExtra("width", (w * scale).toInt() / 16 * 16)
            .putExtra("height", (h * scale).toInt() / 16 * 16)
            .putExtra("dpi", resources.displayMetrics.densityDpi)
        waiting = result to service
        val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        @Suppress("DEPRECATION") startActivityForResult(manager.createScreenCaptureIntent(), CONSENT)
    }

    @Deprecated("Activity result of the screen consent")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION") super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != CONSENT) return
        val (result, service) = waiting ?: return
        waiting = null
        if (resultCode != RESULT_OK || data == null) {
            result.success(false)
            return
        }
        ScreenService.onStarted = { error ->
            runOnUiThread {
                if (error == null) result.success(true) else result.error("screen", error, null)
            }
        }
        service.putExtra("code", resultCode).putExtra("data", data)
        if (Build.VERSION.SDK_INT >= 26) startForegroundService(service) else startService(service)
    }
}
