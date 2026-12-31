package org.netuner.android.ui

import android.app.Activity
import android.content.Context
import androidx.activity.compose.BackHandler
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import androidx.compose.animation.core.*
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.*
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.*
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.netuner.android.Engine
import org.netuner.android.Stats

private val Indigo = Color(0xFF6366F1)
private val Amber = Color(0xFFFBBF24)

/** Two connections flowing into one. Tap to start or stop. */
@Composable
private fun MergeButton(phase: Engine.Phase, onToggle: () -> Unit) {
    val foreground = MaterialTheme.colorScheme.onBackground
    val idle = LocalPalette.current.muted
    val flow by rememberInfiniteTransition(label = "flow").animateFloat(
        initialValue = 64f, targetValue = 0f,
        animationSpec = infiniteRepeatable(tween(1200, easing = LinearEasing)), label = "dash",
    )
    val on = phase == Engine.Phase.ON
    val accent = when (phase) {
        Engine.Phase.ON -> Indigo
        Engine.Phase.OFF -> idle.copy(alpha = 0.45f)
        else -> Amber
    }
    Canvas(
        Modifier
            .size(232.dp)
            .clip(CircleShape)
            .clickable(onClick = onToggle)
            .semantics { contentDescription = if (phase == Engine.Phase.OFF) "Start merging" else "Stop merging" },
    ) {
        val w = size.width
        drawCircle(accent.copy(alpha = if (on) 0.14f else 0.25f))
        drawCircle(accent, radius = w / 2 - 4.dp.toPx(), style = Stroke(4.dp.toPx()))
        fun branch(x: Float) = Path().apply {
            moveTo(w * x, w * 0.26f)
            cubicTo(w * x, w * 0.46f, w * 0.5f, w * 0.4f, w * 0.5f, w * 0.56f)
            lineTo(w * 0.5f, w * 0.74f)
        }
        val ink = if (phase == Engine.Phase.OFF) idle else foreground
        val dashes = if (on) PathEffect.dashPathEffect(floatArrayOf(40f, 24f), flow) else null
        for (x in listOf(0.29f, 0.71f)) {
            drawPath(branch(x), ink, style = Stroke(9.dp.toPx(), cap = StrokeCap.Round, pathEffect = dashes))
            drawCircle(ink, 10.dp.toPx(), Offset(w * x, w * 0.26f))
        }
        drawCircle(ink, 13.dp.toPx(), Offset(w * 0.5f, w * 0.74f))
    }
}

@Composable
fun NetunerScreen(
    phase: Engine.Phase,
    stats: List<Stats>,
    history: Map<String, List<Float>>,
    evenSplit: Boolean,
    onToggle: () -> Unit,
    onEvenSplit: (Boolean) -> Unit,
    useAllNetworks: Boolean,
    onUseAllNetworks: (Boolean) -> Unit,
    autoPause: Boolean,
    onAutoPause: (Boolean) -> Unit,
    startOnBoot: Boolean,
    onStartOnBoot: (Boolean) -> Unit,
    onLimit: (String, Double) -> Unit,
    update: String?,
    version: String,
) {
    var settings by remember { mutableStateOf(false) }
    BackHandler(enabled = settings) { settings = false }
    val context = LocalContext.current
    val prefs = remember { context.getSharedPreferences("ui", Context.MODE_PRIVATE) }
    var mode by remember { mutableStateOf(prefs.getString("theme", null) ?: "Dark") }
    val dark = when (mode) { "Light" -> false; "System" -> isSystemInDarkTheme(); else -> true }
    val view = LocalView.current
    SideEffect {
        // Dark status bar icons on the light theme.
        (context as? Activity)?.window?.let {
            val bars = WindowCompat.getInsetsController(it, view)
            bars.isAppearanceLightStatusBars = !dark
            bars.isAppearanceLightNavigationBars = !dark
        }
    }
    NetunerTheme(dark) {
    CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onBackground) {
    val text = MaterialTheme.colorScheme.onBackground
    Column(
        Modifier.fillMaxSize().background(LocalPalette.current.backgroundTop).safeDrawingPadding().padding(horizontal = 20.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Row(Modifier.fillMaxWidth().padding(vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(if (settings) "Settings" else "Netuner", Modifier.weight(1f), color = text, fontSize = 26.sp, fontWeight = FontWeight.Bold)
            TextButton(onClick = { settings = !settings }) {
                Text(if (settings) "Done" else "Settings", color = Indigo, fontSize = 16.sp)
            }
        }
        key(settings) {
            Column(
                Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(bottom = 16.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                if (settings) {
                    SettingsContent(
                        mode, { mode = it; prefs.edit().putString("theme", it).apply() },
                        evenSplit, onEvenSplit, useAllNetworks, onUseAllNetworks,
                        autoPause, onAutoPause, startOnBoot, onStartOnBoot,
                    )
                    VersionLine(version, update)
                    Text("Netuner by Rishabh Jadhav", color = LocalPalette.current.muted, fontSize = 12.sp)
                } else {
                    Spacer(Modifier.height(8.dp))
                    MergeButton(phase, onToggle)
                    Text(
                        when (phase) {
                            Engine.Phase.OFF -> "Tap to merge"
                            Engine.Phase.STARTING -> "Connecting"
                            Engine.Phase.PAUSED -> "Paused"
                            Engine.Phase.ON -> if (stats.size > 1) "Merging ${stats.size} networks" else "Waiting for a second network"
                        },
                        color = text, fontSize = 18.sp, fontWeight = FontWeight.SemiBold,
                    )
                    CombinedSpeed(phase, stats)
                    if (phase == Engine.Phase.ON || phase == Engine.Phase.PAUSED) {
                        stats.forEachIndexed { i, s -> NetworkCard(s, stats, i, onLimit) }
                        if (stats.isEmpty()) WaitingCard()
                        ChartCard(stats, history)
                    }
                    if (update != null) VersionLine(version, update)
                }
            }
        }
    }
}
}
}
