package io.github.gbrielgustavo.tiketto

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.Binder
import android.os.IBinder
import android.os.PowerManager
import android.os.SystemClock
import android.support.v4.media.MediaMetadataCompat
import android.support.v4.media.session.MediaSessionCompat
import android.support.v4.media.session.PlaybackStateCompat
import androidx.core.app.NotificationCompat
import androidx.media.app.NotificationCompat.MediaStyle
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.util.Locale

class PomodoroService : Service() {
    companion object {
        const val CHANNEL_TIMER = "pomodoro_timer"
        const val CHANNEL_ALERT = "pomodoro_alert"
        const val NOTIF_ID_ONGOING = 1001
        const val NOTIF_ID_ALERT = 1002

        const val ACTION_TOGGLE = "io.github.gbrielgustavo.tiketto.ACTION_TOGGLE"
        const val ACTION_SKIP = "io.github.gbrielgustavo.tiketto.ACTION_SKIP"
        const val ACTION_RESET = "io.github.gbrielgustavo.tiketto.ACTION_RESET"
        private const val WIDGET_RING_INTERVAL_MS = 15_000L
    }

    inner class LocalBinder : Binder() {
        fun service(): PomodoroService = this@PomodoroService
    }

    private val binder = LocalBinder()
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private var tickJob: Job? = null
    private lateinit var audio: AudioPlayer
    private lateinit var mediaSession: MediaSessionCompat
    private var wakeLock: PowerManager.WakeLock? = null
    private var lastWidgetUpdateMs: Long = 0L

    private val _snapshot = MutableStateFlow(TimerSnapshot())
    val snapshot: StateFlow<TimerSnapshot> = _snapshot.asStateFlow()

    override fun onCreate() {
        super.onCreate()
        createChannels()
        audio = AudioPlayer(this)

        mediaSession = MediaSessionCompat(this, "PomodoroSession").apply {
            setCallback(object : MediaSessionCompat.Callback() {
                override fun onPlay() = toggleRunPause()
                override fun onPause() = toggleRunPause()
                override fun onSkipToNext() = skip()
            })
            isActive = true
        }

        val sysLang = Locale.getDefault().language ?: "en"
        val initial = TimerSnapshot.fromJson(RustCore.init(filesDir.absolutePath, sysLang))
        _snapshot.value = initial
        updateMediaSession(initial)

        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "Pomodoro::TimerWakeLock")

        startForeground(NOTIF_ID_ONGOING, buildOngoingNotification(initial))
        PomodoroWidgetUpdater.updateAll(this, initial)
        lastWidgetUpdateMs = SystemClock.elapsedRealtime()
        startTickLoop()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_TOGGLE -> toggleRunPause()
            ACTION_SKIP -> skip()
            ACTION_RESET -> reset()
        }
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder = binder

    private fun startTickLoop() {
        tickJob?.cancel()
        tickJob = scope.launch {
            while (true) {
                val snap = TimerSnapshot.fromJson(RustCore.tick())
                handleSnapshotUpdate(snap, forceUpdate = false)
                delay(100L)
            }
        }
    }

    private fun handleSnapshotUpdate(snap: TimerSnapshot, forceUpdate: Boolean) {
        val prev = _snapshot.value
        val running = snap.status == 1
        val changed = forceUpdate ||
            prev.formatted != snap.formatted ||
            prev.status != snap.status ||
            prev.mode != snap.mode ||
            prev.cycles != snap.cycles ||
            prev.cyclesLong != snap.cyclesLong ||
            prev.totalSecs != snap.totalSecs ||
            prev.muted != snap.muted ||
            prev.theme != snap.theme ||
            prev.lang != snap.lang ||
            prev.tickSound != snap.tickSound ||
            prev.bellSound != snap.bellSound ||
            prev.visualAlert != snap.visualAlert ||
            prev.keepScreenOn != snap.keepScreenOn ||
            snap.completedMode >= 0

        if (changed) {
            _snapshot.value = snap
        }

        manageWakeLock(running)
        audio.syncLoop(running, snap.tickSound, snap.tickVol, snap.muted)

        if (snap.secondChanged) {
            audio.playTick(snap.tickSound, snap.evenSecond, snap.tickVol, snap.muted)
        }
        if (snap.completedMode >= 0) {
            audio.playBell(snap.bellSound, snap.bellVol, snap.muted)
            showCompletionNotification(snap)
        }

        // Update MediaStyle notification ONLY when state/mode/duration/cycles change (zero 1s flicker!)
        val stateChanged = prev.status != snap.status ||
            prev.mode != snap.mode ||
            prev.totalSecs != snap.totalSecs ||
            prev.cycles != snap.cycles ||
            prev.lang != snap.lang ||
            prev.theme != snap.theme

        if (forceUpdate || stateChanged) {
            updateMediaSession(snap)
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.notify(NOTIF_ID_ONGOING, buildOngoingNotification(snap))
        }

        val nowMs = SystemClock.elapsedRealtime()
        if (forceUpdate || stateChanged || (running && nowMs - lastWidgetUpdateMs >= WIDGET_RING_INTERVAL_MS)) {
            PomodoroWidgetUpdater.updateAll(this, snap)
            lastWidgetUpdateMs = nowMs
        }
    }

    private fun updateMediaSession(snap: TimerSnapshot) {
        val running = snap.status == 1
        val pbState = if (running) PlaybackStateCompat.STATE_PLAYING else PlaybackStateCompat.STATE_PAUSED
        val speed = if (running) 1f else 0f

        mediaSession.setPlaybackState(
            PlaybackStateCompat.Builder()
                .setActions(
                    PlaybackStateCompat.ACTION_PLAY_PAUSE or
                        PlaybackStateCompat.ACTION_PLAY or
                        PlaybackStateCompat.ACTION_PAUSE or
                        PlaybackStateCompat.ACTION_SKIP_TO_NEXT
                )
                .setState(pbState, snap.elapsedMs, speed)
                .build()
        )
        val totalMin = snap.totalSecs / 60
        mediaSession.setMetadata(
            MediaMetadataCompat.Builder()
                .putString(MediaMetadataCompat.METADATA_KEY_TITLE, "${modeTitle(snap.mode, snap.lang)} • ${totalMin}m")
                .putString(
                    MediaMetadataCompat.METADATA_KEY_ARTIST,
                    if (snap.lang == 1) "Cycles: ${snap.cycles}" else "Ciclos: ${snap.cycles}"
                )
                .putLong(MediaMetadataCompat.METADATA_KEY_DURATION, snap.totalSecs * 1000L)
                .build()
        )
    }

    private fun manageWakeLock(running: Boolean) {
        val wl = wakeLock ?: return
        if (running && !wl.isHeld) {
            wl.acquire(4 * 60 * 60 * 1000L)
        } else if (!running && wl.isHeld) {
            wl.release()
        }
    }

    fun toggleRunPause() {
        handleSnapshotUpdate(TimerSnapshot.fromJson(RustCore.toggleRunPause()), forceUpdate = true)
    }

    fun reset() {
        handleSnapshotUpdate(TimerSnapshot.fromJson(RustCore.reset()), forceUpdate = true)
    }

    fun skip() {
        handleSnapshotUpdate(TimerSnapshot.fromJson(RustCore.skip()), forceUpdate = true)
    }

    fun selectMode(mode: Int) {
        handleSnapshotUpdate(TimerSnapshot.fromJson(RustCore.selectMode(mode)), forceUpdate = true)
    }

    fun updateTimerConfig(
        focus: Int,
        shortBreak: Int,
        longBreak: Int,
        cyclesLong: Int,
        autoBreaks: Boolean,
        autoFocus: Boolean,
        countSkipped: Boolean,
    ) {
        val snap = TimerSnapshot.fromJson(
            RustCore.updateTimerConfig(focus, shortBreak, longBreak, cyclesLong, autoBreaks, autoFocus, countSkipped)
        )
        handleSnapshotUpdate(snap, forceUpdate = true)
    }

    fun updateAudioConfig(
        tickSound: String,
        bellSound: String,
        tickVol: Float,
        bellVol: Float,
        muted: Boolean,
    ) {
        val snap = TimerSnapshot.fromJson(
            RustCore.updateAudioConfig(tickSound, bellSound, tickVol, bellVol, muted)
        )
        handleSnapshotUpdate(snap, forceUpdate = true)
    }

    fun updateAppearance(themeIdx: Int, langIdx: Int, visualAlert: Boolean, keepScreenOn: Boolean) {
        val snap = TimerSnapshot.fromJson(
            RustCore.updateAppearance(themeIdx, langIdx, visualAlert, keepScreenOn)
        )
        handleSnapshotUpdate(snap, forceUpdate = true)
    }

    fun testTick(soundId: String, vol: Float) {
        audio.playTick(soundId, true, vol, false)
    }

    fun testBell(soundId: String, vol: Float) {
        audio.playBell(soundId, vol, false)
    }

    private fun modeTitle(mode: Int, lang: Int): String = when (lang) {
        1 -> when (mode) {
            1 -> "SHORT BREAK"
            2 -> "LONG BREAK"
            else -> "FOCUS"
        }
        else -> when (mode) {
            1 -> "DESCANSO"
            2 -> "DESCANSO LONGO"
            else -> "FOCO"
        }
    }

    private fun buildOngoingNotification(snap: TimerSnapshot): Notification {
        val openIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val toggleIntent = PendingIntent.getService(
            this,
            2,
            Intent(this, PomodoroService::class.java).apply { action = ACTION_TOGGLE },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val skipIntent = PendingIntent.getService(
            this,
            3,
            Intent(this, PomodoroService::class.java).apply { action = ACTION_SKIP },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val toggleIcon = if (snap.status == 1) R.drawable.ic_pause else R.drawable.ic_play
        val toggleLabel = if (snap.status == 1) {
            if (snap.lang == 1) "Pause" else "Pausar"
        } else {
            if (snap.lang == 1) "Start" else "Iniciar"
        }
        val skipLabel = if (snap.lang == 1) "Skip" else "Pular"

        return NotificationCompat.Builder(this, CHANNEL_TIMER)
            .setSmallIcon(R.drawable.ic_stat_tiketto)
            .setContentTitle("${modeTitle(snap.mode, snap.lang)} • ${snap.totalSecs / 60}m")
            .setContentText(
                if (snap.lang == 1) "Cycles: ${snap.cycles}"
                else "Ciclos: ${snap.cycles}"
            )
            .setContentIntent(openIntent)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .addAction(toggleIcon, toggleLabel, toggleIntent)
            .addAction(R.drawable.ic_skip, skipLabel, skipIntent)
            .setStyle(
                MediaStyle()
                    .setMediaSession(mediaSession.sessionToken)
                    .setShowActionsInCompactView(0, 1)
            )
            .build()
    }

    private fun showCompletionNotification(snap: TimerSnapshot) {
        val openIntent = PendingIntent.getActivity(
            this,
            4,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val title = if (snap.lang == 1) "Period finished!" else "Período concluído!"
        val body = "${modeTitle(snap.mode, snap.lang)} • ${snap.formatted}"
        val notif = NotificationCompat.Builder(this, CHANNEL_ALERT)
            .setSmallIcon(R.drawable.ic_stat_tiketto)
            .setContentTitle(title)
            .setContentText(body)
            .setContentIntent(openIntent)
            .setAutoCancel(true)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .build()

        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.notify(NOTIF_ID_ALERT, notif)
    }

    private fun createChannels() {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val timerCh = NotificationChannel(
            CHANNEL_TIMER,
            "Pomodoro Timer",
            NotificationManager.IMPORTANCE_LOW,
        )
        val alertCh = NotificationChannel(
            CHANNEL_ALERT,
            "Pomodoro Alerts",
            NotificationManager.IMPORTANCE_HIGH,
        )
        nm.createNotificationChannel(timerCh)
        nm.createNotificationChannel(alertCh)
    }

    override fun onDestroy() {
        tickJob?.cancel()
        scope.cancel()
        audio.release()
        mediaSession.release()
        manageWakeLock(false)
        super.onDestroy()
    }
}
