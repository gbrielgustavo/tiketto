package io.github.gbrielgustavo.tiketto

import org.json.JSONObject

data class TimerSnapshot(
    val mode: Int = 0,          // 0=Focus, 1=ShortBreak, 2=LongBreak
    val status: Int = 0,        // 0=Idle, 1=Running, 2=Paused, 3=WaitingNext
    val remainingSecs: Long = 1500,
    val totalSecs: Long = 1500,
    val elapsedMs: Long = 0,
    val formatted: String = "25:00",
    val fraction: Float = 1f,
    val cycles: Int = 0,
    val cyclesLong: Int = 4,
    val secondChanged: Boolean = false,
    val evenSecond: Boolean = true,
    val completedMode: Int = -1,
    val focusMin: Int = 25,
    val shortMin: Int = 5,
    val longMin: Int = 15,
    val autoBreaks: Boolean = false,
    val autoFocus: Boolean = false,
    val countSkipped: Boolean = false,
    val visualAlert: Boolean = true,
    val keepScreenOn: Boolean = false,
    val tickSound: String = "builtin:mechanical",
    val bellSound: String = "builtin:classic",
    val tickVol: Float = 0.65f,
    val bellVol: Float = 0.85f,
    val muted: Boolean = false,
    val theme: Int = 0,
    val lang: Int = 0,
) {
    companion object {
        fun fromJson(raw: String): TimerSnapshot {
            if (raw.isBlank() || raw == "{}") return TimerSnapshot()
            val obj = JSONObject(raw)
            return TimerSnapshot(
                mode = obj.optInt("mode", 0),
                status = obj.optInt("status", 0),
                remainingSecs = obj.optLong("remaining_secs", 1500),
                totalSecs = obj.optLong("total_secs", 1500),
                elapsedMs = obj.optLong("elapsed_ms", 0),
                formatted = obj.optString("formatted", "25:00"),
                fraction = obj.optDouble("fraction", 1.0).toFloat(),
                cycles = obj.optInt("cycles", 0),
                cyclesLong = obj.optInt("cycles_long", 4),
                secondChanged = obj.optBoolean("second_changed", false),
                evenSecond = obj.optBoolean("even_second", true),
                completedMode = obj.optInt("completed_mode", -1),
                focusMin = obj.optInt("focus_min", 25),
                shortMin = obj.optInt("short_min", 5),
                longMin = obj.optInt("long_min", 15),
                autoBreaks = obj.optBoolean("auto_breaks", false),
                autoFocus = obj.optBoolean("auto_focus", false),
                countSkipped = obj.optBoolean("count_skipped", false),
                visualAlert = obj.optBoolean("visual_alert", true),
                keepScreenOn = obj.optBoolean("keep_screen_on", false),
                tickSound = obj.optString("tick_sound", "builtin:mechanical"),
                bellSound = obj.optString("bell_sound", "builtin:classic"),
                tickVol = obj.optDouble("tick_vol", 0.65).toFloat(),
                bellVol = obj.optDouble("bell_vol", 0.85).toFloat(),
                muted = obj.optBoolean("muted", false),
                theme = obj.optInt("theme", 0),
                lang = obj.optInt("lang", 0),
            )
        }
    }
}

object RustCore {
    init {
        System.loadLibrary("pomodoro_android")
    }

    external fun init(configDir: String, systemLang: String): String
    external fun tick(): String
    external fun toggleRunPause(): String
    external fun reset(): String
    external fun skip(): String
    external fun selectMode(mode: Int): String
    external fun updateTimerConfig(
        focus: Int,
        shortBreak: Int,
        longBreak: Int,
        cyclesLong: Int,
        autoBreaks: Boolean,
        autoFocus: Boolean,
        countSkipped: Boolean,
    ): String

    external fun updateAudioConfig(
        tickSound: String,
        bellSound: String,
        tickVol: Float,
        bellVol: Float,
        muted: Boolean,
    ): String

    external fun updateAppearance(
        themeIdx: Int,
        langIdx: Int,
        visualAlert: Boolean,
        keepScreenOn: Boolean,
    ): String
}
