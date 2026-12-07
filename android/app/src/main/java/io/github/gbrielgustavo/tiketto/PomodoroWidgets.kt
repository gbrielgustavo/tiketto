package io.github.gbrielgustavo.tiketto

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.os.SystemClock
import android.view.View
import android.widget.RemoteViews
import java.util.Locale
import kotlin.math.PI
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.sin

class CompactWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val snap = PomodoroWidgetUpdater.readSnapshotOrInit(context)
        for (id in appWidgetIds) {
            appWidgetManager.updateAppWidget(id, PomodoroWidgetUpdater.buildWidgetViews(context, snap))
        }
    }
}

object PomodoroWidgetUpdater {
    private data class WidgetPalette(
        val bg: Int,
        val border: Int,
        val dial: Int,
        val tickOff: Int,
        val text: Int,
        val textSec: Int,
        val focus: Int,
        val shortBreak: Int,
        val longBreak: Int,
        val isLightBody: Boolean = false,
        val isRainbow: Boolean = false,
    )

    private val PALETTES = listOf(
        WidgetPalette(0xFF1C1E22.toInt(), 0xFF34373E.toInt(), 0xFF0C0D0F.toInt(), 0xFF2C2E34.toInt(), 0xFFF5F5F7.toInt(), 0xFF949AA6.toInt(), 0xFFEB9430.toInt(), 0xFF38BD94.toInt(), 0xFF569CF4.toInt()),
        WidgetPalette(0xFF24262B.toInt(), 0xFF464A54.toInt(), 0xFF0E0E11.toInt(), 0xFF302E34.toInt(), 0xFFF8F8FA.toInt(), 0xFF9CA0AA.toInt(), 0xFFEF3A44.toInt(), 0xFF2DD4BF.toInt(), 0xFF818CF8.toInt()),
        WidgetPalette(0xFFEEF1F6.toInt(), 0xFFC6CEDE.toInt(), 0xFF0F1218.toInt(), 0xFF2A303A.toInt(), 0xFFF8FAFC.toInt(), 0xFF8A96A8.toInt(), 0xFFF97316.toInt(), 0xFF22D3EE.toInt(), 0xFFA3E635.toInt(), isLightBody = true),
        WidgetPalette(0xFF1E2024.toInt(), 0xFF383A40.toInt(), 0xFFF6F7F9.toInt(), 0xFFD4D8DE.toInt(), 0xFF181A1E.toInt(), 0xFF646C78.toInt(), 0xFFCC1822.toInt(), 0xFF109B70.toInt(), 0xFF2563EB.toInt()),
        WidgetPalette(0xFF161C1A.toInt(), 0xFF2C3A34.toInt(), 0xFF0A0E0D.toInt(), 0xFF24302B.toInt(), 0xFFEEF6F2.toInt(), 0xFF869E94.toInt(), 0xFF4ADE80.toInt(), 0xFF38BDF8.toInt(), 0xFFFACC15.toInt()),
        WidgetPalette(0xFF121218.toInt(), 0xFF3A3452.toInt(), 0xFF08080C.toInt(), 0xFF262434.toInt(), 0xFFFCFCFF.toInt(), 0xFF9894B4.toInt(), 0xFFEC4899.toInt(), 0xFF22D3EE.toInt(), 0xFFA855F7.toInt(), isRainbow = true),
    )

    fun readSnapshotOrInit(context: Context): TimerSnapshot {
        val sysLang = Locale.getDefault().language ?: "en"
        return TimerSnapshot.fromJson(RustCore.init(context.filesDir.absolutePath, sysLang))
    }

    fun updateAll(context: Context, snap: TimerSnapshot) {
        val mgr = AppWidgetManager.getInstance(context)
        val ids = mgr.getAppWidgetIds(ComponentName(context, CompactWidgetProvider::class.java))
        if (ids.isNotEmpty()) {
            val views = buildWidgetViews(context, snap)
            for (id in ids) mgr.updateAppWidget(id, views)
        }
    }

    fun buildWidgetViews(context: Context, snap: TimerSnapshot): RemoteViews {
        val pal = PALETTES.getOrElse(snap.theme) { PALETTES[0] }
        val accent = when (snap.mode) {
            1 -> pal.shortBreak
            2 -> pal.longBreak
            else -> pal.focus
        }
        val views = RemoteViews(context.packageName, R.layout.widget_compact)
        views.setImageViewBitmap(R.id.widget_bg_squircle, renderSquircleBitmap(320, pal))
        views.setImageViewBitmap(R.id.widget_bg_dial, renderDialBitmap(360, snap, pal))
        applyChronometer(views, snap, pal.text)

        val modeTitle = when (snap.lang) {
            1 -> when (snap.mode) { 1 -> "BREAK"; 2 -> "LONG"; else -> "FOCUS" }
            else -> when (snap.mode) { 1 -> "DESCANSO"; 2 -> "LONGO"; else -> "FOCO" }
        }
        views.setTextViewText(R.id.widget_mode_label, modeTitle)
        views.setTextColor(R.id.widget_mode_label, accent)

        val cyclesText = if (snap.lang == 1) "Cycles: ${snap.cycles}" else "Ciclos: ${snap.cycles}"
        views.setTextViewText(R.id.widget_cycles_label, cyclesText)
        views.setTextColor(R.id.widget_cycles_label, pal.textSec)

        // Contrast-aware icon tint so Reset/Skip never disappear on light themes (TickTime)
        val iconTint = if (pal.isLightBody) 0xFF181C24.toInt() else 0xFFF5F5F7.toInt()
        views.setInt(R.id.widget_btn_reset, "setColorFilter", iconTint)
        views.setInt(R.id.widget_btn_skip, "setColorFilter", iconTint)

        // Tapping the widget toggles Play/Pause directly
        views.setOnClickPendingIntent(R.id.widget_root, serviceIntent(context, PomodoroService.ACTION_TOGGLE, 11))
        views.setOnClickPendingIntent(R.id.widget_btn_reset, serviceIntent(context, PomodoroService.ACTION_RESET, 12))
        views.setOnClickPendingIntent(R.id.widget_btn_skip, serviceIntent(context, PomodoroService.ACTION_SKIP, 13))
        return views
    }

    private fun applyChronometer(views: RemoteViews, snap: TimerSnapshot, textColor: Int) {
        views.setTextColor(R.id.widget_chronometer, textColor)
        views.setTextColor(R.id.widget_time_static, textColor)
        if (snap.status == 1) {
            views.setViewVisibility(R.id.widget_chronometer, View.VISIBLE)
            views.setViewVisibility(R.id.widget_time_static, View.GONE)
            val base = SystemClock.elapsedRealtime() + snap.remainingSecs * 1000L
            views.setChronometerCountDown(R.id.widget_chronometer, true)
            views.setChronometer(R.id.widget_chronometer, base, null, true)
        } else {
            views.setViewVisibility(R.id.widget_chronometer, View.GONE)
            views.setViewVisibility(R.id.widget_time_static, View.VISIBLE)
            views.setChronometer(R.id.widget_chronometer, SystemClock.elapsedRealtime(), null, false)
            views.setTextViewText(R.id.widget_time_static, snap.formatted)
        }
    }

    private fun serviceIntent(context: Context, action: String, reqCode: Int): PendingIntent {
        val intent = Intent(context, PomodoroService::class.java).apply { this.action = action }
        return PendingIntent.getForegroundService(
            context,
            reqCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun renderSquircleBitmap(sizePx: Int, pal: WidgetPalette): Bitmap {
        val bmp = Bitmap.createBitmap(sizePx, sizePx, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        val s = sizePx.toFloat()
        val corner = s * 0.14f

        paint.style = Paint.Style.FILL
        paint.color = pal.bg
        canvas.drawRoundRect(RectF(2f, 2f, s - 2f, s - 2f), corner, corner, paint)

        paint.style = Paint.Style.STROKE
        paint.strokeWidth = 3f
        paint.color = pal.border
        canvas.drawRoundRect(RectF(2f, 2f, s - 2f, s - 2f), corner, corner, paint)
        return bmp
    }

    private fun renderDialBitmap(sizePx: Int, snap: TimerSnapshot, pal: WidgetPalette): Bitmap {
        val bmp = Bitmap.createBitmap(sizePx, sizePx, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        val s = sizePx.toFloat()

        // Perfect 1:1 circular OLED dial
        val cx = s / 2f
        val cy = s / 2f
        val radius = s * 0.47f

        paint.style = Paint.Style.FILL
        paint.color = pal.dial
        canvas.drawCircle(cx, cy, radius, paint)

        paint.style = Paint.Style.STROKE
        paint.strokeWidth = 3f
        paint.color = pal.border
        canvas.drawCircle(cx, cy, radius, paint)

        // 60 radial ticks
        val accent = when (snap.mode) {
            1 -> pal.shortBreak
            2 -> pal.longBreak
            else -> pal.focus
        }
        val activeTicks = ceil(snap.fraction * 60f).toInt()
        paint.strokeCap = Paint.Cap.ROUND
        for (i in 0 until 60) {
            val angle = (-PI / 2.0 + (i / 60.0) * 2.0 * PI).toFloat()
            val isMajor = i % 5 == 0
            val outerR = radius - s * 0.028f
            val innerR = if (isMajor) radius - s * 0.095f else radius - s * 0.068f
            val x1 = cx + cos(angle) * innerR
            val y1 = cy + sin(angle) * innerR
            val x2 = cx + cos(angle) * outerR
            val y2 = cy + sin(angle) * outerR
            paint.strokeWidth = if (isMajor) 3.8f else 2.4f
            paint.color = if (i < activeTicks) {
                if (pal.isRainbow) Color.HSVToColor(floatArrayOf((i / 60f) * 360f, 0.9f, 0.95f)) else accent
            } else {
                pal.tickOff
            }
            canvas.drawLine(x1, y1, x2, y2, paint)
        }
        return bmp
    }
}
