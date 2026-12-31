package org.netuner.android.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.*
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
private fun Group(title: String, content: @Composable ColumnScope.() -> Unit) {
    Column(Modifier.fillMaxWidth()) {
        Text(title, Modifier.padding(start = 6.dp, bottom = 6.dp), color = LocalPalette.current.muted, fontSize = 13.sp)
        Column(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(LocalPalette.current.card),
            content = content,
        )
    }
}

@Composable
private fun RowText(title: String, detail: String, modifier: Modifier = Modifier) {
    Column(modifier) {
        Text(title, color = MaterialTheme.colorScheme.onSurface, fontSize = 16.sp, fontWeight = FontWeight.Medium)
        Text(detail, color = LocalPalette.current.muted, fontSize = 13.sp, lineHeight = 17.sp)
    }
}

@Composable
private fun Toggle(title: String, detail: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .toggleable(value = checked, role = Role.Switch, onValueChange = onChange)
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RowText(title, detail, Modifier.weight(1f).padding(end = 12.dp))
        Switch(checked = checked, onCheckedChange = null)
    }
}

@Composable
private fun Link(title: String, detail: String, onClick: () -> Unit) {
    RowText(title, detail, Modifier.fillMaxWidth().clickable(onClick = onClick).padding(horizontal = 16.dp, vertical = 12.dp))
}

private val LIMITATIONS = listOf(
    "One connection, one network" to "A single download or video mostly uses one connection, so it doesn't get faster.",
    "Many connections add up" to "Download managers and torrents open several at once, so their speed adds up.",
    "Needs separate paths" to "Each network must reach the internet its own way. The total can't beat both added together.",
    "One VPN at a time" to "Android can't run Netuner next to another VPN.",
    "Mobile data stays on" to "It counts against your plan. Some sites may ask you to log in again.",
)

private val THEMES = listOf("System" to "Follows your phone", "Light" to "Always light", "Dark" to "Pure black")

/** One row, like the switches below it: a sliding thumb picks the theme. */
@Composable
private fun ThemeRow(mode: String, onMode: (String) -> Unit) {
    val index = THEMES.indexOfFirst { it.first == mode }.coerceAtLeast(0)
    val thumb by animateDpAsState(48.dp * index, label = "theme")
    val muted = LocalPalette.current.muted
    Row(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(18.dp)).background(LocalPalette.current.card)
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        RowText("Theme", THEMES[index].second, Modifier.weight(1f))
        Box(Modifier.clip(CircleShape).background(muted.copy(alpha = 0.16f)).padding(4.dp)) {
            Box(Modifier.offset(x = thumb).size(48.dp, 40.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primary))
            Row {
                THEMES.forEach { (name, _) ->
                    val ink = if (name == mode) Color.White else muted
                    Box(
                        Modifier.size(48.dp, 40.dp).clip(CircleShape)
                            .selectable(selected = name == mode, role = Role.RadioButton, onClick = { onMode(name) })
                            .semantics { contentDescription = "$name theme" },
                        contentAlignment = Alignment.Center,
                    ) { ThemeIcon(name, ink) }
                }
            }
        }
    }
}

/** Half disc for System, sun for Light, crescent for Dark. */
@Composable
private fun ThemeIcon(name: String, ink: Color) {
    Canvas(Modifier.size(20.dp)) {
        val r = size.width / 2
        val line = 1.8.dp.toPx()
        when (name) {
            "System" -> {
                drawCircle(ink, r - line / 2, style = Stroke(line))
                drawArc(ink, 90f, 180f, useCenter = true, topLeft = Offset(line, line), size = Size(2 * (r - line), 2 * (r - line)))
            }
            "Light" -> {
                drawCircle(ink, r * 0.42f)
                for (i in 0 until 8) rotate(i * 45f) {
                    drawLine(ink, Offset(r, 0f), Offset(r, r * 0.28f), line, StrokeCap.Round)
                }
            }
            else -> {
                val disc = Path().apply { addOval(Rect(center, r * 0.9f)) }
                val bite = Path().apply { addOval(Rect(Offset(r * 1.45f, r * 0.62f), r * 0.78f)) }
                drawPath(Path().apply { op(disc, bite, PathOperation.Difference) }, ink)
            }
        }
    }
}

@Composable
internal fun SettingsContent(
    mode: String,
    onMode: (String) -> Unit,
    evenSplit: Boolean,
    onEvenSplit: (Boolean) -> Unit,
    useAllNetworks: Boolean,
    onUseAllNetworks: (Boolean) -> Unit,
    autoPause: Boolean,
    onAutoPause: (Boolean) -> Unit,
    startOnBoot: Boolean,
    onStartOnBoot: (Boolean) -> Unit,
) {
    ThemeRow(mode, onMode)
    Group("Merging") {
        Toggle("Split evenly", "Same share for every network, whatever its speed", evenSplit, onEvenSplit)
        Toggle("Use all networks", "Use IPv6 only if every network has it", useAllNetworks, onUseAllNetworks)
        Toggle("Pause with one network", "Resume when a second one connects", autoPause, onAutoPause)
        Toggle("Start with the phone", "Start after a restart", startOnBoot, onStartOnBoot)
    }
    val uri = LocalUriHandler.current
    var limits by remember { mutableStateOf(false) }
    Group("About") {
        Link("Support Netuner", "Free, no ads. Tip on Ko-fi") { uri.openUri("https://ko-fi.com/rishabhjadhav") }
        HorizontalDivider(Modifier.padding(horizontal = 16.dp), color = LocalPalette.current.muted.copy(alpha = 0.18f))
        Link("What it can't do", if (limits) "Tap to hide" else "Five things to know") { limits = !limits }
        AnimatedVisibility(limits) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                for ((n, item) in LIMITATIONS.withIndex()) {
                    Row {
                        Text("${n + 1}", Modifier.width(24.dp), color = MaterialTheme.colorScheme.primary, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                        RowText(item.first, item.second)
                    }
                }
            }
        }
    }
}
