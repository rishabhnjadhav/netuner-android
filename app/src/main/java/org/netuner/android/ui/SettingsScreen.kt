package org.netuner.android.ui

import androidx.compose.animation.AnimatedVisibility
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
import androidx.compose.ui.graphics.Brush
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

/** A small preview of the theme; the chosen one gets an accent border. */
@Composable
private fun ThemeTile(name: String, chosen: Boolean, modifier: Modifier, onClick: () -> Unit) {
    val light = Color(0xFFF4F4F6)
    val dark = Color(0xFF000000)
    val fill = when (name) {
        "Light" -> Brush.linearGradient(listOf(light, light))
        "Dark" -> Brush.linearGradient(listOf(dark, dark))
        else -> Brush.horizontalGradient(0f to light, 0.5f to light, 0.5f to dark, 1f to dark)
    }
    val accent = MaterialTheme.colorScheme.primary
    Column(
        modifier.selectable(selected = chosen, role = Role.RadioButton, onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Column(
            Modifier.fillMaxWidth().height(92.dp).clip(RoundedCornerShape(16.dp)).background(fill)
                .border(
                    if (chosen) 2.5.dp else 1.dp,
                    if (chosen) accent else LocalPalette.current.muted.copy(alpha = 0.35f),
                    RoundedCornerShape(16.dp),
                )
                .padding(14.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceBetween,
        ) {
            Box(Modifier.size(26.dp).clip(CircleShape).background(accent))
            Box(Modifier.fillMaxWidth().height(14.dp).clip(RoundedCornerShape(5.dp)).background(Color(0x66808080)))
        }
        Text(
            name, Modifier.padding(top = 8.dp), fontSize = 14.sp,
            color = if (chosen) accent else MaterialTheme.colorScheme.onSurface,
            fontWeight = if (chosen) FontWeight.Bold else FontWeight.Normal,
        )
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
    Column(Modifier.fillMaxWidth()) {
        Text("Appearance", Modifier.padding(start = 6.dp, bottom = 8.dp), color = LocalPalette.current.muted, fontSize = 13.sp)
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            for (option in listOf("System", "Light", "Dark")) {
                ThemeTile(option, option == mode, Modifier.weight(1f)) { onMode(option) }
            }
        }
    }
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
