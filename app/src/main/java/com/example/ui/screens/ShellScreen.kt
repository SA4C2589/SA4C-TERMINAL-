package com.example.ui.screens

import android.Manifest
import android.content.pm.PackageManager
import android.util.TypedValue
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.compose.runtime.LaunchedEffect
import android.view.KeyEvent
import com.example.service.FloatingTerminalService
import android.provider.Settings
import android.net.Uri
import android.content.Intent
import com.termux.terminal.TextStyle
import com.termux.terminal.TerminalColors
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.material3.AlertDialog
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.res.ResourcesCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.example.R
import com.example.shell.Distro
import com.example.shell.InstallState
import com.example.shell.ShellViewModel
import com.termux.view.TerminalView

private val TerminalBg = Color(0xFF0B0F14)

/** Real PTY terminal (Termux emulator engine) with extra keys and a Linux/package installer. */
@Composable
fun ShellScreen(vm: ShellViewModel) {
  val installState by vm.installState.collectAsStateWithLifecycle()
  // Reading titleTick makes tab labels refresh when a program changes the terminal title.
  @Suppress("UNUSED_VARIABLE") val tick = vm.titleTick

  val context = LocalContext.current
  val storageLauncher =
    rememberLauncherForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { result ->
      vm.onStorageResult(result.values.any { it })
    }
  LaunchedEffect(Unit) {
    vm.storageRequests.collect {
      val ok =
        ContextCompat.checkSelfPermission(context, Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
      if (ok) vm.onStorageResult(true)
      else storageLauncher.launch(arrayOf(Manifest.permission.READ_EXTERNAL_STORAGE, Manifest.permission.WRITE_EXTERNAL_STORAGE))
    }
  }

  Column(modifier = Modifier.fillMaxSize().background(TerminalBg)) {
    TabsRow(vm)
    InstallBanner(vm, installState)

    Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
      val session = vm.activeSession
      if (session != null) {
        TerminalHost(vm)
      } else {
        Column(
          modifier = Modifier.fillMaxSize().padding(24.dp),
          verticalArrangement = Arrangement.Center,
          horizontalAlignment = Alignment.CenterHorizontally,
        ) {
          Text(
            if (vm.crashed) "The shell exited immediately." else "Starting shell…",
            color = Color.White,
            style = MaterialTheme.typography.titleMedium,
          )
          if (vm.crashed) {
            Button(onClick = vm::newSession, modifier = Modifier.padding(top = 12.dp)) { Text("Restart shell") }
          }
        }
      }
    }
    ExtraKeysRow(vm)
  }
}

@Composable
private fun TerminalHost(vm: ShellViewModel) {
  val context = LocalContext.current
  val session = vm.activeSession ?: return
  val typeface = remember(context) { ResourcesCompat.getFont(context, R.font.jetbrains_mono) }
  val textPx = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, vm.fontSp.toFloat(), context.resources.displayMetrics).toInt()

  AndroidView(
    modifier = Modifier.fillMaxSize(),
    factory = { ctx ->
      TerminalView(ctx, null).apply {
        setTerminalViewClient(vm.viewClient)
        isFocusable = true
        isFocusableInTouchMode = true
        keepScreenOn = false
      }
    },
    update = { view ->
      vm.activeView = view
      // Order matters: setTextSize creates the renderer that setTypeface reads (NPE otherwise).
      view.setTextSize(textPx)
      typeface?.let { view.setTypeface(it) }
      // The renderer only paints cells that differ from the theme background, so the view paints it.
      vm.theme // recompose when the theme changes
      view.setBackgroundColor(TerminalColors.COLOR_SCHEME.mDefaultColors[TextStyle.COLOR_INDEX_BACKGROUND])
      if (view.currentSession !== session) view.attachSession(session)
      view.onScreenUpdated()
      view.requestFocus()
    },
    onRelease = { view -> if (vm.activeView === view) vm.activeView = null },
  )
}

@Composable
private fun TabsRow(vm: ShellViewModel) {
  Row(
    modifier = Modifier.fillMaxWidth().background(Color(0xFF111820)).horizontalScroll(rememberScrollState()).padding(horizontal = 6.dp, vertical = 4.dp),
    verticalAlignment = Alignment.CenterVertically,
    horizontalArrangement = Arrangement.spacedBy(6.dp),
  ) {
    vm.sessions.forEachIndexed { index, s ->
      val selected = index == vm.activeIndex
      val title = s.title?.takeIf { it.isNotBlank() }?.take(18) ?: "shell"
      Surface(
        color = if (selected) MaterialTheme.colorScheme.primary.copy(alpha = 0.25f) else Color(0xFF1B2530),
        shape = MaterialTheme.shapes.small,
        border = if (selected) BorderStroke(1.dp, MaterialTheme.colorScheme.primary) else null,
        modifier = Modifier.clickable { vm.selectSession(index) },
      ) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(start = 10.dp, end = 4.dp, top = 4.dp, bottom = 4.dp)) {
          Text("${index + 1}: $title", color = Color.White, fontSize = 12.sp, fontFamily = FontFamily.Monospace)
          Icon(
            Icons.Filled.Close,
            contentDescription = "Close tab",
            tint = Color(0xFFB0BAC5),
            modifier = Modifier.padding(start = 6.dp).height(16.dp).clickable { vm.closeSession(index) },
          )
        }
      }
    }
    Surface(color = Color(0xFF1B2530), shape = MaterialTheme.shapes.small, modifier = Modifier.clickable { vm.newSession() }) {
      Icon(Icons.Filled.Add, contentDescription = "New tab", tint = Color.White, modifier = Modifier.padding(6.dp))
    }
  }
}

@Composable
private fun InstallBanner(vm: ShellViewModel, state: InstallState) {
  when {
    state is InstallState.Running -> {
      Card(modifier = Modifier.fillMaxWidth().padding(8.dp)) {
        Column(modifier = Modifier.padding(12.dp)) {
          Text(state.step, style = MaterialTheme.typography.titleSmall)
          val f = state.fraction
          if (f != null) LinearProgressIndicator(progress = { f }, modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp))
          else LinearProgressIndicator(modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp))
          TextButton(onClick = vm::cancelInstall) { Text("Cancel") }
        }
      }
    }
    state is InstallState.Failed -> {
      Card(modifier = Modifier.fillMaxWidth().padding(8.dp)) {
        Column(modifier = Modifier.padding(12.dp)) {
          Text("Install failed", style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.error)
          Text(state.message, style = MaterialTheme.typography.bodySmall)
          Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (vm.installingDistro != null) Button(onClick = { vm.installingDistro?.let { vm.installLinux(it) } }) { Text("Retry") }
            OutlinedButton(onClick = vm::dismissInstallMessage) { Text("Dismiss") }
          }
        }
      }
    }
    else -> {
      Card(modifier = Modifier.fillMaxWidth().padding(8.dp)) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
          Text("Real Linux (proot): tap to install or open", style = MaterialTheme.typography.titleSmall)
          Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.horizontalScroll(rememberScrollState())) {
            Distro.values().forEach { d ->
              val has = d in vm.installedDistros
              if (has) Button(onClick = { vm.openOrInstall(d) }) { Text("Open ${d.title}") }
              else OutlinedButton(onClick = { vm.openOrInstall(d) }) { Text("Install ${d.title}") }
            }
          }
          Text(
            "Ubuntu and Kali use apt; Alpine uses apk. In any tab: pkg install <name>, pkg use <distro>. Kali needs ~2.5 GB free.",
            style = MaterialTheme.typography.bodySmall,
          )
        }
      }
    }
  }
}

private data class ExtraKey(val label: String, val keyCode: Int? = null, val text: String? = null)

private val extraKeys =
  listOf(
    ExtraKey("ESC", KeyEvent.KEYCODE_ESCAPE),
    ExtraKey("TAB", KeyEvent.KEYCODE_TAB),
    ExtraKey("←", KeyEvent.KEYCODE_DPAD_LEFT),
    ExtraKey("↓", KeyEvent.KEYCODE_DPAD_DOWN),
    ExtraKey("↑", KeyEvent.KEYCODE_DPAD_UP),
    ExtraKey("→", KeyEvent.KEYCODE_DPAD_RIGHT),
    ExtraKey("HOME", KeyEvent.KEYCODE_MOVE_HOME),
    ExtraKey("END", KeyEvent.KEYCODE_MOVE_END),
    ExtraKey("PGUP", KeyEvent.KEYCODE_PAGE_UP),
    ExtraKey("PGDN", KeyEvent.KEYCODE_PAGE_DOWN),
    ExtraKey("-", text = "-"),
    ExtraKey("/", text = "/"),
    ExtraKey("|", text = "|"),
    ExtraKey("~", text = "~"),
    ExtraKey("_", text = "_"),
    ExtraKey("$", text = "$"),
  )

@Composable
private fun ExtraKeysRow(vm: ShellViewModel) {
  val context = LocalContext.current
  var picker by remember { mutableStateOf<String?>(null) }
  if (picker == "theme") {
    PickerDialog("Colour theme", listOf("Default") + vm.themes, "", { picker = null }) {
      vm.selectTheme(it.takeIf { name -> name != "Default" })
    }
  }
  if (picker == "run") {
    PickerDialog("Shortcuts", vm.shortcuts(), "Put scripts in ~/.shortcuts to list them here.", { picker = null }, vm::runShortcut)
  }
  Row(
    modifier = Modifier.fillMaxWidth().background(Color(0xFF111820)).horizontalScroll(rememberScrollState()).padding(horizontal = 4.dp, vertical = 4.dp),
    horizontalArrangement = Arrangement.spacedBy(4.dp),
    verticalAlignment = Alignment.CenterVertically,
  ) {
    KeyChip("CTRL", active = vm.ctrlOn) { vm.ctrlOn = !vm.ctrlOn }
    KeyChip("ALT", active = vm.altOn) { vm.altOn = !vm.altOn }
    extraKeys.forEach { k ->
      KeyChip(k.label) {
        k.keyCode?.let(vm::sendKey)
        k.text?.let(vm::sendText)
      }
    }
    KeyChip("PASTE") { vm.paste() }
    KeyChip("STOR") { vm.requestStorage() }
    KeyChip("WAKE", active = vm.wakeLock) { vm.setWakeLock(!vm.wakeLock) }
    KeyChip("KEEP") { vm.keepAlive() }
    KeyChip("A−") { vm.changeFont(-1) }
    KeyChip("A+") { vm.changeFont(1) }
    KeyChip("THEME") { picker = "theme" }
    KeyChip("RUN") { picker = "run" }
    KeyChip("FLOAT") {
      if (Settings.canDrawOverlays(context)) {
        ContextCompat.startForegroundService(context, Intent(context, FloatingTerminalService::class.java))
      } else {
        // The user grants "display over other apps" once, then taps FLOAT again.
        context.startActivity(
          Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:${context.packageName}"))
        )
      }
    }
  }
}

@Composable
private fun PickerDialog(title: String, items: List<String>, empty: String, onDismiss: () -> Unit, onPick: (String) -> Unit) {
  AlertDialog(
    onDismissRequest = onDismiss,
    title = { Text(title) },
    text = {
      if (items.isEmpty()) Text(empty)
      else
        LazyColumn(Modifier.heightIn(max = 400.dp)) {
          items(items) { item ->
            Text(
              item,
              modifier = Modifier.fillMaxWidth().clickable {
                onPick(item)
                onDismiss()
              }.padding(vertical = 12.dp),
            )
          }
        }
    },
    confirmButton = { TextButton(onClick = onDismiss) { Text("Close") } },
  )
}

@Composable
private fun KeyChip(label: String, active: Boolean = false, onClick: () -> Unit) {
  Surface(
    color = if (active) MaterialTheme.colorScheme.primary else Color(0xFF1B2530),
    shape = MaterialTheme.shapes.small,
    modifier = Modifier.widthIn(min = 40.dp).height(36.dp).clickable(onClick = onClick),
  ) {
    Box(contentAlignment = Alignment.Center, modifier = Modifier.padding(horizontal = 8.dp)) {
      Text(label, color = if (active) Color.Black else Color.White, fontSize = 12.sp, fontFamily = FontFamily.Monospace)
    }
  }
}
