package com.appelstudio.appel_studio

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.MediaRecorder
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import java.io.File
import kotlin.math.log10

/**
 * Screen capture, with the microphone if asked, into an MP4 file.
 * Android only allows it from a foreground service of type mediaProjection,
 * started after the user accepted the system dialog. Dart stays in charge:
 * the notification buttons and the end of the projection are only forwarded.
 */
class ScreenService : Service() {
    companion object {
        const val START = "start"
        private const val PAUSE_BUTTON = "button-pause"
        private const val STOP_BUTTON = "button-stop"
        private const val CHANNEL = "screen"
        private const val ID = 4207

        /** Set by MainActivity: forwards "pause", "stop" and "ended" to Dart. */
        var listener: ((String) -> Unit)? = null

        /** Called once the capture runs (null) or failed (the reason). */
        var onStarted: ((String?) -> Unit)? = null

        /** The capture in progress, if any. */
        var current: ScreenService? = null
            private set
    }

    private var projection: MediaProjection? = null
    private var display: VirtualDisplay? = null
    private var recorder: MediaRecorder? = null
    private var path: String? = null
    private var title = ""
    private var mic = true
    var paused = false
        private set

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            START -> start(intent)
            PAUSE_BUTTON -> listener?.invoke("pause")
            STOP_BUTTON -> listener?.invoke("stop")
        }
        return START_NOT_STICKY
    }

    private fun start(intent: Intent) {
        mic = intent.getBooleanExtra("mic", true)
        path = intent.getStringExtra("path")
        title = intent.getStringExtra("title") ?: "Capture de l’écran"
        // Android 14 refuses the projection before the service is in the foreground.
        val type = when {
            Build.VERSION.SDK_INT >= 30 && mic ->
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION or ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
            Build.VERSION.SDK_INT >= 29 -> ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION
            else -> 0
        }
        try {
            if (Build.VERSION.SDK_INT >= 29) startForeground(ID, notification(), type) else startForeground(ID, notification())
            record(intent)
            current = this
            onStarted?.invoke(null)
        } catch (e: Exception) {
            release()
            path?.let { File(it).delete() }
            onStarted?.invoke(e.message ?: e.javaClass.simpleName)
            stopForeground(STOP_FOREGROUND_REMOVE)
            stopSelf()
        }
        onStarted = null
    }

    private fun record(intent: Intent) {
        val width = intent.getIntExtra("width", 720)
        val height = intent.getIntExtra("height", 1280)
        val dpi = intent.getIntExtra("dpi", 320)
        val data: Intent = (if (Build.VERSION.SDK_INT >= 33) {
            intent.getParcelableExtra("data", Intent::class.java)
        } else {
            @Suppress("DEPRECATION") intent.getParcelableExtra("data")
        }) ?: error("autorisation absente")
        val r = if (Build.VERSION.SDK_INT >= 31) MediaRecorder(this) else @Suppress("DEPRECATION") MediaRecorder()
        recorder = r
        if (mic) r.setAudioSource(MediaRecorder.AudioSource.MIC)
        r.setVideoSource(MediaRecorder.VideoSource.SURFACE)
        r.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
        r.setVideoEncoder(MediaRecorder.VideoEncoder.H264)
        r.setVideoSize(width, height)
        r.setVideoFrameRate(30)
        r.setVideoEncodingBitRate((width * height * 4).coerceIn(2_000_000, 8_000_000))
        if (mic) {
            r.setAudioEncoder(MediaRecorder.AudioEncoder.AAC)
            r.setAudioSamplingRate(44100)
            r.setAudioEncodingBitRate(128_000)
            r.setAudioChannels(1)
        }
        r.setOutputFile(path)
        r.prepare()
        val manager = getSystemService(MEDIA_PROJECTION_SERVICE) as MediaProjectionManager
        val p = manager.getMediaProjection(intent.getIntExtra("code", 0), data) ?: error("partage d’écran refusé")
        projection = p
        // The user can end the sharing from the status bar: Dart then saves the capture.
        p.registerCallback(object : MediaProjection.Callback() {
            override fun onStop() {
                if (current == this@ScreenService) listener?.invoke("ended")
            }
        }, Handler(Looper.getMainLooper()))
        display = p.createVirtualDisplay(
            "Appel Studio", width, height, dpi,
            DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR, r.surface, null, null,
        )
        r.start()
    }

    fun pause(on: Boolean): Boolean {
        val r = recorder ?: return false
        if (Build.VERSION.SDK_INT < 24 || on == paused) return false
        if (on) r.pause() else r.resume()
        paused = on
        getSystemService(NotificationManager::class.java).notify(ID, notification())
        return true
    }

    /** Microphone level from 0 to 1, as the island bars show it. */
    fun level(): Double {
        val r = recorder ?: return 0.0
        if (!mic || paused) return 0.0
        val amplitude = try { r.maxAmplitude } catch (_: Exception) { 0 }
        if (amplitude <= 0) return 0.0
        val db = 20 * log10(amplitude / 32767.0)
        return ((db + 48) / 48).coerceIn(0.0, 1.0)
    }

    /** Ends the capture; returns the file, or null when [keep] is false or nothing was written. */
    fun finish(keep: Boolean): String? {
        current = null
        var written = true
        try {
            recorder?.stop()
        } catch (_: RuntimeException) {
            // Stopped before the first frame: the file is not playable.
            written = false
        }
        release()
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
        val file = path?.let { File(it) } ?: return null
        if (!keep || !written || file.length() == 0L) {
            file.delete()
            return null
        }
        return file.path
    }

    private fun release() {
        recorder?.release()
        recorder = null
        display?.release()
        display = null
        projection?.stop()
        projection = null
    }

    // Swiping the app away still closes the file properly; it is recovered at the next launch.
    override fun onTaskRemoved(rootIntent: Intent?) {
        if (current == this) finish(true)
        super.onTaskRemoved(rootIntent)
    }

    override fun onDestroy() {
        if (current == this) finish(true)
        super.onDestroy()
    }

    private fun notification(): Notification {
        val manager = getSystemService(NotificationManager::class.java)
        if (Build.VERSION.SDK_INT >= 26 && manager.getNotificationChannel(CHANNEL) == null) {
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL, "Capture de l’écran", NotificationManager.IMPORTANCE_LOW).apply {
                    description = "Affichée pendant une capture de l’écran."
                },
            )
        }
        val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        fun button(action: String, code: Int) =
            PendingIntent.getService(this, code, Intent(this, ScreenService::class.java).setAction(action), flags)
        val open = packageManager.getLaunchIntentForPackage(packageName)?.let {
            PendingIntent.getActivity(this, 0, it, flags)
        }
        val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CHANNEL) else @Suppress("DEPRECATION") Notification.Builder(this)
        builder
            .setSmallIcon(R.drawable.ic_stat_capture)
            .setContentTitle(if (paused) "Capture en pause" else "Appel Studio enregistre l’écran")
            .setContentText(title)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setShowWhen(true)
            .setContentIntent(open)
        if (Build.VERSION.SDK_INT >= 24) {
            builder.addAction(Notification.Action.Builder(null, if (paused) "Reprendre" else "Pause", button(PAUSE_BUTTON, 1)).build())
        }
        builder.addAction(Notification.Action.Builder(null, "Arrêter et enregistrer", button(STOP_BUTTON, 2)).build())
        return builder.build()
    }
}
