package org.netuner.android.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.*
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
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
    Group("Appearance") {
        Row(Modifier.fillMaxWidth().padding(6.dp)) {
            for (option in listOf("System", "Light", "Dark")) {
                val chosen = option == mode
                Text(
                    option,
                    Modifier.weight(1f)
                        .clip(RoundedCornerShape(12.dp))
                        .background(if (chosen) MaterialTheme.colorScheme.primary else Color.Transparent)
                        .selectable(selected = chosen, role = Role.RadioButton, onClick = { onMode(option) })
                        .padding(vertical = 12.dp),
                    color = if (chosen) Color.White else MaterialTheme.colorScheme.onSurface,
                    textAlign = TextAlign.Center,
                )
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
        Link("What it can't do", if (limits) "Tap to hide" else "Tap to read") { limits = !limits }
    }
    AnimatedVisibility(limits) { LimitsCard() }
}
