package com.logosforgestudios.diamond.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.os.SystemClock
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import com.logosforgestudios.diamond.MainActivity
import com.logosforgestudios.diamond.R
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong

/**
 * Keeps Minecraft asset/version downloads alive when the user switches apps or turns off
 * the screen, using a `dataSync` foreground service, partial WakeLock, and WifiLock.
 */
class DownloadForegroundService : Service() {

    private var wakeLock: PowerManager.WakeLock? = null
    private var wifiLock: WifiManager.WifiLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            releaseLocks()
            stopForegroundCompat()
            stopSelf()
            return START_NOT_STICKY
        }

        val title = intent?.getStringExtra(EXTRA_TITLE) ?: "Downloading Minecraft"
        val subtitle = intent?.getStringExtra(EXTRA_SUBTITLE) ?: "Preparing files..."
        val percent = intent?.getIntExtra(EXTRA_PERCENT, -1) ?: -1

        ensureChannel(this)
        val notification = buildNotification(this, title, subtitle, percent)

        val startedForeground = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                startForeground(
                    NOTIFICATION_ID,
                    notification,
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
                )
            } else {
                startForeground(NOTIFICATION_ID, notification)
            }
            true
        }.getOrDefault(false)

        if (!startedForeground) {
            stopSelf(startId)
            return START_NOT_STICKY
        }

        running.set(true)
        acquireLocks()
        return START_NOT_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        releaseLocks()
        stopForegroundCompat()
        stopSelf(startId)
    }

    override fun onDestroy() {
        running.set(false)
        releaseLocks()
        stopForegroundCompat()
        super.onDestroy()
    }

    private fun stopForegroundCompat() {
        runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                stopForeground(STOP_FOREGROUND_REMOVE)
            } else {
                @Suppress("DEPRECATION")
                stopForeground(true)
            }
        }
    }

    private fun acquireLocks() {
        runCatching {
            if (wakeLock == null) {
                val pm = applicationContext.getSystemService(Context.POWER_SERVICE) as? PowerManager
                wakeLock = pm?.newWakeLock(
                    PowerManager.PARTIAL_WAKE_LOCK,
                    "DiamondLauncher::AssetDownloadWakeLock",
                )?.apply {
                    setReferenceCounted(false)
                }
            }
            if (wakeLock?.isHeld == false) {
                // 60-minute safety cap so the lock can never leak indefinitely.
                wakeLock?.acquire(60L * 60L * 1000L)
            }
        }
        runCatching {
            if (wifiLock == null) {
                val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
                val mode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    WifiManager.WIFI_MODE_FULL_LOW_LATENCY
                } else {
                    @Suppress("DEPRECATION")
                    WifiManager.WIFI_MODE_FULL_HIGH_PERF
                }
                wifiLock = wm?.createWifiLock(mode, "DiamondLauncher::AssetDownloadWifiLock")?.apply {
                    setReferenceCounted(false)
                }
            }
            if (wifiLock?.isHeld == false) {
                wifiLock?.acquire()
            }
        }
    }

    private fun releaseLocks() {
        runCatching {
            if (wakeLock?.isHeld == true) wakeLock?.release()
        }
        wakeLock = null
        runCatching {
            if (wifiLock?.isHeld == true) wifiLock?.release()
        }
        wifiLock = null
    }

    companion object {
        private const val CHANNEL_ID = "diamond_downloads"
        private const val NOTIFICATION_ID = 4102
        private const val ACTION_START = "com.logosforgestudios.diamond.action.DOWNLOAD_START"
        private const val ACTION_STOP = "com.logosforgestudios.diamond.action.DOWNLOAD_STOP"
        private const val EXTRA_TITLE = "extra_title"
        private const val EXTRA_SUBTITLE = "extra_subtitle"
        private const val EXTRA_PERCENT = "extra_percent"

        private val running = AtomicBoolean(false)
        private val lastNotifyMs = AtomicLong(0L)

        fun start(context: Context, title: String, subtitle: String) {
            val appCtx = context.applicationContext
            lastNotifyMs.set(0L)
            val intent = Intent(appCtx, DownloadForegroundService::class.java).apply {
                action = ACTION_START
                putExtra(EXTRA_TITLE, title)
                putExtra(EXTRA_SUBTITLE, subtitle)
                putExtra(EXTRA_PERCENT, -1)
            }
            runCatching {
                ContextCompat.startForegroundService(appCtx, intent)
            }
        }

        fun updateProgress(context: Context, title: String, subtitle: String, percent: Int) {
            if (!running.get()) return
            val now = SystemClock.uptimeMillis()
            val prev = lastNotifyMs.get()
            if (percent in 1..99 && now - prev < 350L) return
            if (!lastNotifyMs.compareAndSet(prev, now)) return

            val appCtx = context.applicationContext
            runCatching {
                ensureChannel(appCtx)
                val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
                nm?.notify(NOTIFICATION_ID, buildNotification(appCtx, title, subtitle, percent))
            }
        }

        fun stop(context: Context) {
            running.set(false)
            lastNotifyMs.set(0L)
            val appCtx = context.applicationContext
            runCatching {
                appCtx.stopService(Intent(appCtx, DownloadForegroundService::class.java))
            }
            runCatching {
                val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
                nm?.cancel(NOTIFICATION_ID)
            }
        }

        private fun ensureChannel(context: Context) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
                if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                    val channel = NotificationChannel(
                        CHANNEL_ID,
                        "Minecraft Downloads",
                        NotificationManager.IMPORTANCE_LOW,
                    ).apply {
                        description = "Keeps Minecraft asset downloads running in the background."
                        setShowBadge(false)
                        enableVibration(false)
                        setSound(null, null)
                    }
                    nm.createNotificationChannel(channel)
                }
            }
        }

        private fun buildNotification(
            context: Context,
            title: String,
            subtitle: String,
            percent: Int,
        ): Notification {
            val openIntent = Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            }
            val pendingFlags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            val pendingIntent = PendingIntent.getActivity(context, 0, openIntent, pendingFlags)

            val clamped = percent.coerceIn(0, 100)
            val indeterminate = percent < 0

            return NotificationCompat.Builder(context, CHANNEL_ID)
                .setSmallIcon(R.mipmap.ic_launcher)
                .setContentTitle(title)
                .setContentText(subtitle)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setSilent(true)
                .setCategory(NotificationCompat.CATEGORY_PROGRESS)
                .setPriority(NotificationCompat.PRIORITY_LOW)
                .setContentIntent(pendingIntent)
                .setProgress(100, clamped, indeterminate)
                .build()
        }
    }
}
