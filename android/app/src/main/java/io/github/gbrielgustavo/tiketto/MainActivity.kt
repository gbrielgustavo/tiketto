package io.github.gbrielgustavo.tiketto

import android.Manifest
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.IBinder
import android.provider.OpenableColumns
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.VolumeOff
import androidx.compose.material.icons.automirrored.filled.VolumeUp
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import kotlinx.coroutines.delay
import java.io.File
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

class MainActivity : ComponentActivity() {
    private var serviceState = mutableStateOf<PomodoroService?>(null)

    private val notifPermLauncher =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    private val connection = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName?, binder: IBinder?) {
            serviceState.value = (binder as PomodoroService.LocalBinder).service()
        }

        override fun onServiceDisconnected(name: ComponentName?) {
            serviceState.value = null
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS)
            != PackageManager.PERMISSION_GRANTED
        ) {
            notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }

        val svcIntent = Intent(this, PomodoroService::class.java)
        ContextCompat.startForegroundService(this, svcIntent)
        bindService(svcIntent, connection, Context.BIND_AUTO_CREATE)

        setContent {
            val svc = serviceState.value
            val snap by (svc?.snapshot?.collectAsState() ?: remember { mutableStateOf(TimerSnapshot()) })
            PomodoroAppRoot(
                snap = snap,
                onToggleRun = { svc?.toggleRunPause() },
                onReset = { svc?.reset() },
                onSkip = { svc?.skip() },
                onSelectMode = { svc?.selectMode(it) },
                onToggleMute = {
                    svc?.updateAudioConfig(snap.tickSound, snap.bellSound, snap.tickVol, snap.bellVol, !snap.muted)
                },
                onUpdateTimer = { f, s, l, c, ab, af, cs -> svc?.updateTimerConfig(f, s, l, c, ab, af, cs) },
                onUpdateAudio = { ts, bs, tv, bv, m -> svc?.updateAudioConfig(ts, bs, tv, bv, m) },
                onUpdateAppearance = { t, lang, va, ks -> svc?.updateAppearance(t, lang, va, ks) },
                onKeepScreenOn = { keepOn ->
                    if (keepOn) {
                        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                    } else {
                        window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
                    }
                },
                onTestTick = { id, v -> svc?.testTick(id, v) },
                onTestBell = { id, v -> svc?.testBell(id, v) },
            )
        }
    }

    override fun onDestroy() {
        unbindService(connection)
        super.onDestroy()
    }
}

private data class AndroidTheme(
    val name: String,
    val bg: Color,
    val cardBorder: Color,
    val dial: Color,
    val tickOff: Color,
    val text: Color,
    val textSec: Color,
    val bodyText: Color,
    val focus: Color,
    val shortBreak: Color,
    val longBreak: Color,
    val isLightBody: Boolean = false,
    val isRainbow: Boolean = false,
)

private val THEMES = listOf(
    AndroidTheme("Amber Cube", Color(0xFF1C1E22), Color(0xFF34373E), Color(0xFF0C0D0F), Color(0xFF2C2E34), Color(0xFFF5F5F7), Color(0xFF949AA6), Color(0xFFF5F5F7), Color(0xFFEB9430), Color(0xFF38BD94), Color(0xFF569CF4)),
    AndroidTheme("Crimson Arc", Color(0xFF24262B), Color(0xFF464A54), Color(0xFF0E0E11), Color(0xFF302E34), Color(0xFFF8F8FA), Color(0xFF9CA0AA), Color(0xFFF8F8FA), Color(0xFFEF3A44), Color(0xFF2DD4BF), Color(0xFF818CF8)),
    AndroidTheme("TickTime", Color(0xFFEEF1F6), Color(0xFFC6CEDE), Color(0xFF0F1218), Color(0xFF2A303A), Color(0xFFF8FAFC), Color(0xFF8A96A8), Color(0xFF181C24), Color(0xFFF97316), Color(0xFF22D3EE), Color(0xFFA3E635), isLightBody = true),
    AndroidTheme("Classic Time", Color(0xFF1E2024), Color(0xFF383A40), Color(0xFFF6F7F9), Color(0xFFD4D8DE), Color(0xFF181A1E), Color(0xFF646C78), Color(0xFFF5F5F7), Color(0xFFCC1822), Color(0xFF109B70), Color(0xFF2563EB)),
    AndroidTheme("Forest OLED", Color(0xFF161C1A), Color(0xFF2C3A34), Color(0xFF0A0E0D), Color(0xFF24302B), Color(0xFFEEF6F2), Color(0xFF869E94), Color(0xFFEEF6F2), Color(0xFF4ADE80), Color(0xFF38BDF8), Color(0xFFFACC15)),
    AndroidTheme("Neon Rainbow", Color(0xFF121218), Color(0xFF3A3452), Color(0xFF08080C), Color(0xFF262434), Color(0xFFFCFCFF), Color(0xFF9894B4), Color(0xFFF8F8FF), Color(0xFFEC4899), Color(0xFF22D3EE), Color(0xFFA855F7), isRainbow = true),
)

@Composable
private fun PomodoroAppRoot(
    snap: TimerSnapshot,
    onToggleRun: () -> Unit,
    onReset: () -> Unit,
    onSkip: () -> Unit,
    onSelectMode: (Int) -> Unit,
    onToggleMute: () -> Unit,
    onUpdateTimer: (Int, Int, Int, Int, Boolean, Boolean, Boolean) -> Unit,
    onUpdateAudio: (String, String, Float, Float, Boolean) -> Unit,
    onUpdateAppearance: (Int, Int, Boolean, Boolean) -> Unit,
    onKeepScreenOn: (Boolean) -> Unit,
    onTestTick: (String, Float) -> Unit,
    onTestBell: (String, Float) -> Unit,
) {
    val theme = THEMES.getOrElse(snap.theme) { THEMES[0] }
    val accent = when (snap.mode) {
        1 -> theme.shortBreak
        2 -> theme.longBreak
        else -> theme.focus
    }

    val colorScheme = if (theme.isLightBody) {
        lightColorScheme(
            primary = accent,
            onPrimary = Color.White,
            background = theme.bg,
            surface = theme.bg,
            onBackground = theme.bodyText,
            onSurface = theme.bodyText,
            onSurfaceVariant = Color(0xFF525A66),
            outline = Color(0xFF9AA3B2),
        )
    } else {
        darkColorScheme(
            primary = accent,
            onPrimary = Color(0xFF101216),
            background = theme.bg,
            surface = theme.bg,
            onBackground = theme.bodyText,
            onSurface = theme.bodyText,
            onSurfaceVariant = Color(0xFFB4BAC6),
            outline = Color(0xFF5C6372),
        )
    }

    MaterialTheme(colorScheme = colorScheme) {
        LaunchedEffect(snap.keepScreenOn) {
            onKeepScreenOn(snap.keepScreenOn)
        }

        var showSettings by remember { mutableStateOf(false) }

        var rainbowPhase by remember { mutableFloatStateOf(0f) }
        LaunchedEffect(theme.isRainbow) {
            while (theme.isRainbow) {
                rainbowPhase = (rainbowPhase + 0.015f) % 1f
                delay(50L)
            }
        }

        var alertPulseUntilMs by remember { mutableLongStateOf(0L) }
        LaunchedEffect(snap.completedMode) {
            if (snap.completedMode >= 0 && snap.visualAlert) {
                alertPulseUntilMs = System.currentTimeMillis() + 5000L
            }
        }
        var pulseStrength by remember { mutableFloatStateOf(0f) }
        LaunchedEffect(snap.visualAlert, alertPulseUntilMs) {
            while (snap.visualAlert && System.currentTimeMillis() < alertPulseUntilMs) {
                val t = (System.currentTimeMillis() % 1000L) / 1000f
                pulseStrength = kotlin.math.abs(sin(t * PI).toFloat())
                delay(40L)
            }
            pulseStrength = 0f
        }

        val borderMod = if (pulseStrength > 0.01f && !showSettings) {
            Modifier.border(
                width = (2f + pulseStrength * 4f).dp,
                color = accent.copy(alpha = 0.35f + pulseStrength * 0.6f),
            )
        } else {
            Modifier
        }

        // Stretched full-screen surface supporting any resolution & safe insets
        Surface(
            modifier = Modifier.fillMaxSize().then(borderMod),
            color = theme.bg,
        ) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(WindowInsets.safeDrawing),
            ) {
                if (showSettings) {
                    SettingsView(
                        snap = snap,
                        onClose = { showSettings = false },
                        onUpdateTimer = onUpdateTimer,
                        onUpdateAudio = onUpdateAudio,
                        onUpdateAppearance = onUpdateAppearance,
                        onTestTick = onTestTick,
                        onTestBell = onTestBell,
                    )
                } else {
                    FullScreenTimerView(
                        snap = snap,
                        theme = theme,
                        accent = accent,
                        rainbowPhase = rainbowPhase,
                        pulseStrength = pulseStrength,
                        onToggleRun = {
                            alertPulseUntilMs = 0L
                            onToggleRun()
                        },
                        onReset = {
                            alertPulseUntilMs = 0L
                            onReset()
                        },
                        onSkip = {
                            alertPulseUntilMs = 0L
                            onSkip()
                        },
                        onSelectMode = {
                            alertPulseUntilMs = 0L
                            onSelectMode(it)
                        },
                        onToggleMute = onToggleMute,
                        onOpenSettings = { showSettings = true },
                    )
                }
            }
        }
    }
}

@Composable
private fun FullScreenTimerView(
    snap: TimerSnapshot,
    theme: AndroidTheme,
    accent: Color,
    rainbowPhase: Float,
    pulseStrength: Float,
    onToggleRun: () -> Unit,
    onReset: () -> Unit,
    onSkip: () -> Unit,
    onSelectMode: (Int) -> Unit,
    onToggleMute: () -> Unit,
    onOpenSettings: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 20.dp, vertical = 16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        // Top bar: Settings on right
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.End,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onOpenSettings) {
                Icon(
                    Icons.Default.Settings,
                    contentDescription = "Settings",
                    tint = theme.textSec,
                    modifier = Modifier.size(28.dp),
                )
            }
        }

        // Responsive large circular OLED dial filling available center space
        BoxWithConstraints(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth(),
            contentAlignment = Alignment.Center,
        ) {
            val dialSize = minOf(maxWidth, maxHeight) * 0.92f
            val timeFontSize = (dialSize.value * 0.175f).coerceIn(36f, 76f).sp
            val modeFontSize = (dialSize.value * 0.042f).coerceIn(11f, 18f).sp
            val cycleFontSize = (dialSize.value * 0.040f).coerceIn(11f, 16f).sp

            Box(
                modifier = Modifier
                    .size(dialSize)
                    .clip(CircleShape)
                    .background(theme.dial)
                    .border(
                        width = (2f + pulseStrength * 3f).dp,
                        color = if (pulseStrength > 0.01f) accent.copy(alpha = 0.4f + pulseStrength * 0.6f) else theme.cardBorder,
                        shape = CircleShape,
                    )
                    .clickable { onSelectMode((snap.mode + 1) % 3) },
                contentAlignment = Alignment.Center,
            ) {
                Canvas(modifier = Modifier.fillMaxSize()) {
                    val radius = size.minDimension / 2f
                    val center = Offset(size.width / 2f, size.height / 2f)
                    val activeTicks = kotlin.math.ceil(snap.fraction * 60f).toInt()
                    for (i in 0 until 60) {
                        val angle = (-PI / 2.0 + (i / 60.0) * 2.0 * PI).toFloat()
                        val isMajor = i % 5 == 0
                        val outerR = radius - radius * 0.055f
                        val innerR = if (isMajor) radius - radius * 0.17f else radius - radius * 0.125f
                        val p1 = Offset(center.x + cos(angle) * innerR, center.y + sin(angle) * innerR)
                        val p2 = Offset(center.x + cos(angle) * outerR, center.y + sin(angle) * outerR)
                        val color = if (i < activeTicks) {
                            if (theme.isRainbow) {
                                Color.hsv(((i / 60f) + rainbowPhase) % 1f * 360f, 0.9f, 0.95f)
                            } else accent
                        } else theme.tickOff
                        drawLine(
                            color,
                            p1,
                            p2,
                            strokeWidth = if (isMajor) radius * 0.022f else radius * 0.013f,
                            cap = StrokeCap.Round,
                        )
                    }
                }

                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    val modeLabel = when (snap.lang) {
                        1 -> when (snap.mode) { 1 -> "BREAK"; 2 -> "LONG BREAK"; else -> "FOCUS" }
                        else -> when (snap.mode) { 1 -> "DESCANSO"; 2 -> "DESCANSO LONGO"; else -> "FOCO" }
                    }
                    Text(modeLabel, color = accent, fontSize = modeFontSize, fontWeight = FontWeight.Bold)
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = snap.formatted,
                        color = theme.text,
                        fontSize = timeFontSize,
                        fontFamily = FontFamily.Monospace,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Spacer(Modifier.height(10.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(7.dp)) {
                        val count = snap.cyclesLong.coerceIn(1, 8)
                        val filled = if (snap.mode == 2) count else (snap.cycles % count)
                        for (i in 0 until count) {
                            Box(
                                modifier = Modifier
                                    .size(8.dp)
                                    .clip(CircleShape)
                                    .background(if (i < filled) accent else Color.Transparent)
                                    .border(1.2.dp, if (i < filled) accent else theme.textSec, CircleShape),
                            )
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = if (snap.lang == 1) "Cycles: ${snap.cycles}" else "Ciclos: ${snap.cycles}",
                        color = theme.textSec,
                        fontSize = cycleFontSize,
                    )
                }
            }
        }

        // Bottom control bar (Mute, Reset, Play/Pause, Skip)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 16.dp, top = 8.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            FilledTonalIconButton(onClick = onToggleMute, modifier = Modifier.size(54.dp)) {
                Icon(
                    if (snap.muted) Icons.AutoMirrored.Filled.VolumeOff else Icons.AutoMirrored.Filled.VolumeUp,
                    contentDescription = "Mute",
                    tint = if (snap.muted) Color(0xFFEF4444) else theme.bodyText,
                    modifier = Modifier.size(24.dp),
                )
            }
            FilledTonalIconButton(onClick = onReset, modifier = Modifier.size(54.dp)) {
                Icon(Icons.Default.Refresh, contentDescription = "Reset", modifier = Modifier.size(24.dp))
            }
            FloatingActionButton(
                onClick = onToggleRun,
                containerColor = accent,
                contentColor = Color(0xFF0E0F12),
                shape = CircleShape,
                modifier = Modifier.size(72.dp),
            ) {
                Icon(
                    if (snap.status == 1) Icons.Default.Pause else Icons.Default.PlayArrow,
                    contentDescription = "Play/Pause",
                    modifier = Modifier.size(36.dp),
                )
            }
            FilledTonalIconButton(onClick = onSkip, modifier = Modifier.size(54.dp)) {
                Icon(Icons.Default.SkipNext, contentDescription = "Skip", modifier = Modifier.size(24.dp))
            }
        }
    }
}

@Composable
private fun SettingsView(
    snap: TimerSnapshot,
    onClose: () -> Unit,
    onUpdateTimer: (Int, Int, Int, Int, Boolean, Boolean, Boolean) -> Unit,
    onUpdateAudio: (String, String, Float, Float, Boolean) -> Unit,
    onUpdateAppearance: (Int, Int, Boolean, Boolean) -> Unit,
    onTestTick: (String, Float) -> Unit,
    onTestBell: (String, Float) -> Unit,
) {
    val context = LocalContext.current
    val isEn = snap.lang == 1
    var editMode by remember { mutableIntStateOf(0) }
    var customInput by remember(editMode, snap.focusMin, snap.shortMin, snap.longMin) {
        mutableStateOf(
            when (editMode) { 1 -> snap.shortMin; 2 -> snap.longMin; else -> snap.focusMin }.toString()
        )
    }

    var customVersion by remember { mutableIntStateOf(0) }
    var pickingForTick by remember { mutableStateOf(true) }
    val audioPicker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri: Uri? ->
        if (uri != null) {
            val imported = importAudioUri(context, uri, if (pickingForTick) "tick_" else "bell_")
            if (imported != null) {
                customVersion++
                if (pickingForTick) {
                    onUpdateAudio("custom:$imported", snap.bellSound, snap.tickVol, snap.bellVol, snap.muted)
                } else {
                    onUpdateAudio(snap.tickSound, "custom:$imported", snap.tickVol, snap.bellVol, snap.muted)
                }
            }
        }
    }

    val customFiles = remember(customVersion) {
        val dir = File(context.filesDir, "custom_sounds")
        dir.listFiles()?.map { it.name }?.sorted() ?: emptyList()
    }

    val presets = listOf(5, 10, 15, 25, 30, 45, 60, 90)
    val tickChoices = buildList {
        add("builtin:mechanical" to if (isEn) "Mechanical (Tick/Tock)" else "Mecânico (Tic/Tac)")
        add("builtin:wood" to if (isEn) "Soft Wood (Tick/Tock)" else "Madeira Suave (Tic/Tac)")
        add("builtin:none" to if (isEn) "No Tick-Tock" else "Sem Tic-Tac")
        customFiles.filter { it.startsWith("tick_") }.forEach { f ->
            add("custom:$f" to "Custom: ${f.removePrefix("tick_")}")
        }
    }
    val bellChoices = buildList {
        add("builtin:classic" to if (isEn) "Classic Bell" else "Sino Clássico")
        add("builtin:soft" to if (isEn) "Soft Chime" else "Sino Suave")
        customFiles.filter { it.startsWith("bell_") }.forEach { f ->
            add("custom:$f" to "Custom: ${f.removePrefix("bell_")}")
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                if (isEn) "Settings" else "Configurações",
                fontSize = 20.sp,
                fontWeight = FontWeight.Bold,
            )
            IconButton(onClick = onClose) {
                Icon(Icons.Default.Close, contentDescription = "Close")
            }
        }

        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            val labels = if (isEn) listOf("Focus", "Short", "Long") else listOf("Foco", "Curto", "Longo")
            labels.forEachIndexed { idx, label ->
                FilterChip(
                    selected = editMode == idx,
                    onClick = { editMode = idx },
                    label = { Text(label) },
                )
            }
        }

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            presets.take(4).forEach { m ->
                OutlinedButton(
                    onClick = {
                        val f = if (editMode == 0) m else snap.focusMin
                        val s = if (editMode == 1) m else snap.shortMin
                        val l = if (editMode == 2) m else snap.longMin
                        onUpdateTimer(f, s, l, snap.cyclesLong, snap.autoBreaks, snap.autoFocus, snap.countSkipped)
                    },
                    modifier = Modifier.weight(1f),
                    contentPadding = PaddingValues(0.dp),
                ) { Text("${m}m") }
            }
        }
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            presets.drop(4).forEach { m ->
                OutlinedButton(
                    onClick = {
                        val f = if (editMode == 0) m else snap.focusMin
                        val s = if (editMode == 1) m else snap.shortMin
                        val l = if (editMode == 2) m else snap.longMin
                        onUpdateTimer(f, s, l, snap.cyclesLong, snap.autoBreaks, snap.autoFocus, snap.countSkipped)
                    },
                    modifier = Modifier.weight(1f),
                    contentPadding = PaddingValues(0.dp),
                ) { Text("${m}m") }
            }
        }

        OutlinedTextField(
            value = customInput,
            onValueChange = { txt ->
                customInput = txt.filter { it.isDigit() }
                txt.toIntOrNull()?.takeIf { it in 1..240 }?.let { m ->
                    val f = if (editMode == 0) m else snap.focusMin
                    val s = if (editMode == 1) m else snap.shortMin
                    val l = if (editMode == 2) m else snap.longMin
                    onUpdateTimer(f, s, l, snap.cyclesLong, snap.autoBreaks, snap.autoFocus, snap.countSkipped)
                }
            },
            label = { Text(if (isEn) "Custom (min)" else "Personalizado (min)") },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
        )

        // Cycles before long break stepper
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(if (isEn) "Long break every:" else "Descanso longo a cada:")
            Row(verticalAlignment = Alignment.CenterVertically) {
                OutlinedButton(
                    onClick = {
                        val next = (snap.cyclesLong - 1).coerceIn(1, 12)
                        onUpdateTimer(snap.focusMin, snap.shortMin, snap.longMin, next, snap.autoBreaks, snap.autoFocus, snap.countSkipped)
                    },
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                ) { Text("-") }
                Text(
                    text = if (isEn) " ${snap.cyclesLong} cycles " else " ${snap.cyclesLong} ciclos ",
                    fontWeight = FontWeight.SemiBold,
                )
                OutlinedButton(
                    onClick = {
                        val next = (snap.cyclesLong + 1).coerceIn(1, 12)
                        onUpdateTimer(snap.focusMin, snap.shortMin, snap.longMin, next, snap.autoBreaks, snap.autoFocus, snap.countSkipped)
                    },
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                ) { Text("+") }
            }
        }

        Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(
                checked = snap.autoBreaks,
                onCheckedChange = {
                    onUpdateTimer(snap.focusMin, snap.shortMin, snap.longMin, snap.cyclesLong, it, snap.autoFocus, snap.countSkipped)
                },
            )
            Text(if (isEn) "Auto-start breaks" else "Iniciar descansos automaticamente")
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(
                checked = snap.autoFocus,
                onCheckedChange = {
                    onUpdateTimer(snap.focusMin, snap.shortMin, snap.longMin, snap.cyclesLong, snap.autoBreaks, it, snap.countSkipped)
                },
            )
            Text(if (isEn) "Auto-start focus" else "Iniciar foco automaticamente")
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(
                checked = snap.countSkipped,
                onCheckedChange = {
                    onUpdateTimer(snap.focusMin, snap.shortMin, snap.longMin, snap.cyclesLong, snap.autoBreaks, snap.autoFocus, it)
                },
            )
            Text(if (isEn) "Count cycle when skipping focus" else "Contar ciclo ao pular foco")
        }

        HorizontalDivider()

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(if (isEn) "Tick-Tock Sound" else "Som do Tic-Tac", fontWeight = FontWeight.SemiBold)
            TextButton(onClick = {
                pickingForTick = true
                audioPicker.launch(arrayOf("audio/*"))
            }) {
                Text(if (isEn) "+ Load audio" else "+ Carregar áudio")
            }
        }
        tickChoices.forEach { (id, label) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                RadioButton(
                    selected = snap.tickSound == id,
                    onClick = { onUpdateAudio(id, snap.bellSound, snap.tickVol, snap.bellVol, snap.muted) },
                )
                Text(label, modifier = Modifier.weight(1f))
                if (id != "builtin:none") {
                    TextButton(onClick = { onTestTick(id, snap.tickVol) }) {
                        Text(if (isEn) "Test" else "Testar")
                    }
                }
            }
        }
        Slider(
            value = snap.tickVol,
            onValueChange = { onUpdateAudio(snap.tickSound, snap.bellSound, it, snap.bellVol, snap.muted) },
        )

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(if (isEn) "Alert Bell Sound" else "Som de Alerta (Sino)", fontWeight = FontWeight.SemiBold)
            TextButton(onClick = {
                pickingForTick = false
                audioPicker.launch(arrayOf("audio/*"))
            }) {
                Text(if (isEn) "+ Load audio" else "+ Carregar áudio")
            }
        }
        bellChoices.forEach { (id, label) ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                RadioButton(
                    selected = snap.bellSound == id,
                    onClick = { onUpdateAudio(snap.tickSound, id, snap.tickVol, snap.bellVol, snap.muted) },
                )
                Text(label, modifier = Modifier.weight(1f))
                TextButton(onClick = { onTestBell(id, snap.bellVol) }) {
                    Text(if (isEn) "Test" else "Testar")
                }
            }
        }
        Slider(
            value = snap.bellVol,
            onValueChange = { onUpdateAudio(snap.tickSound, snap.bellSound, snap.tickVol, it, snap.muted) },
        )

        HorizontalDivider()

        Text(if (isEn) "Theme" else "Tema", fontWeight = FontWeight.SemiBold)
        THEMES.forEachIndexed { idx, t ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                RadioButton(
                    selected = snap.theme == idx,
                    onClick = { onUpdateAppearance(idx, snap.lang, snap.visualAlert, snap.keepScreenOn) },
                )
                Text(t.name)
            }
        }

        Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(
                checked = snap.visualAlert,
                onCheckedChange = { onUpdateAppearance(snap.theme, snap.lang, it, snap.keepScreenOn) },
            )
            Text(if (isEn) "Visual alert on finish" else "Alerta visual ao concluir")
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(
                checked = snap.keepScreenOn,
                onCheckedChange = { onUpdateAppearance(snap.theme, snap.lang, snap.visualAlert, it) },
            )
            Text(if (isEn) "Keep screen on" else "Manter tela ligada")
        }

        Text(if (isEn) "Language" else "Idioma", fontWeight = FontWeight.SemiBold)
        var langExpanded by remember { mutableStateOf(false) }
        val langOptions = listOf("Português (BR)", "English")
        @OptIn(ExperimentalMaterial3Api::class)
        ExposedDropdownMenuBox(
            expanded = langExpanded,
            onExpandedChange = { langExpanded = !langExpanded },
        ) {
            OutlinedTextField(
                value = langOptions.getOrElse(snap.lang) { langOptions[1] },
                onValueChange = {},
                readOnly = true,
                trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = langExpanded) },
                modifier = Modifier.menuAnchor().fillMaxWidth(),
            )
            ExposedDropdownMenu(
                expanded = langExpanded,
                onDismissRequest = { langExpanded = false },
            ) {
                langOptions.forEachIndexed { idx, label ->
                    DropdownMenuItem(
                        text = { Text(label) },
                        onClick = {
                            onUpdateAppearance(snap.theme, idx, snap.visualAlert, snap.keepScreenOn)
                            langExpanded = false
                        },
                    )
                }
            }
        }
    }
}

private fun importAudioUri(context: Context, uri: Uri, prefix: String): String? {
    val resolver = context.contentResolver
    var fileName = "sound.mp3"
    resolver.query(uri, null, null, null, null)?.use { cursor ->
        val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (idx >= 0 && cursor.moveToFirst()) {
            fileName = cursor.getString(idx) ?: fileName
        }
    }
    val safeName = prefix + fileName.replace(Regex("[^a-zA-Z0-9._-]"), "_")
    val dir = File(context.filesDir, "custom_sounds").apply { mkdirs() }
    val dest = File(dir, safeName)
    return try {
        resolver.openInputStream(uri)?.use { input ->
            dest.outputStream().use { output -> input.copyTo(output) }
        }
        safeName
    } catch (_: Exception) {
        null
    }
}
