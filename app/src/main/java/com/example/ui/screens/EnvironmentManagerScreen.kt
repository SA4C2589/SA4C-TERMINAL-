package com.example.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import com.example.shell.Distro
import com.example.shell.InstallState
import com.example.shell.InstallSafety
import com.example.shell.ShellViewModel

@Composable
fun EnvironmentManagerScreen(vm: ShellViewModel, onOpenShell: () -> Unit) {
  val installState by vm.installState.collectAsState()
  val installed = vm.installedDistros.toSet()
  var pendingRemoval by remember { mutableStateOf<Distro?>(null) }
  val busy = installState is InstallState.Running

  Column(
    modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
    verticalArrangement = Arrangement.spacedBy(12.dp),
  ) {
    Text("Linux Environment Manager", style = MaterialTheme.typography.headlineSmall)
    Text(
      "Manage isolated PRoot Linux environments. These environments do not grant Android device root access.",
      color = MaterialTheme.colorScheme.onSurfaceVariant,
      style = MaterialTheme.typography.bodyMedium,
    )

    Distro.values().forEach { distro ->
      val isInstalled = distro in installed
      var storageBytes by remember(distro, isInstalled) { mutableStateOf<Long?>(null) }
      LaunchedEffect(distro, isInstalled) {
        storageBytes = if (isInstalled) {
          withContext(Dispatchers.IO) { InstallSafety.directorySizeBytes(vm.installer.rootfsDir(distro)) }
        } else 0L
      }
      Card(Modifier.fillMaxWidth().testTag("environment_${distro.id}")) {
        Column(
          Modifier.fillMaxWidth().padding(16.dp),
          verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
          Text(distro.title, style = MaterialTheme.typography.titleMedium)
          Text(
            if (isInstalled) "INSTALLED" else "NOT INSTALLED",
            color = if (isInstalled) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
            style = MaterialTheme.typography.labelLarge,
          )
          Text("Minimum free space: about ${distro.minFreeMb} MB", style = MaterialTheme.typography.bodySmall)
          Text(
            if (!isInstalled) "Storage used: 0 MB"
            else storageBytes?.let { "Storage used: ${it / (1024L * 1024L)} MB" } ?: "Calculating storage usage…",
            style = MaterialTheme.typography.bodySmall,
          )
          Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (isInstalled) {
              Button(onClick = { vm.openOrInstall(distro); onOpenShell() }, enabled = !busy) {
                Text("Open")
              }
              OutlinedButton(onClick = { pendingRemoval = distro }, enabled = !busy) {
                Text("Remove")
              }
            } else {
              Button(onClick = { vm.installLinux(distro); }, enabled = !busy) {
                Text("Install")
              }
            }
          }
        }
      }
    }

    when (val state = installState) {
      is InstallState.Running -> {
        Card(Modifier.fillMaxWidth().testTag("environment_install_progress")) {
          Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("Installation in progress", style = MaterialTheme.typography.titleMedium)
            Text(state.step)
            if (state.fraction != null) {
              LinearProgressIndicator(progress = state.fraction.coerceIn(0f, 1f), modifier = Modifier.fillMaxWidth())
              Text("${(state.fraction.coerceIn(0f, 1f) * 100).toInt()}%")
            } else {
              LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
            }
            OutlinedButton(onClick = { vm.cancelInstall() }) { Text("Cancel") }
          }
        }
      }
      is InstallState.Done -> {
        Text("Installation completed.", color = MaterialTheme.colorScheme.primary)
        OutlinedButton(onClick = { vm.dismissInstallMessage() }) { Text("Dismiss") }
      }
      is InstallState.Failed -> {
        Card(Modifier.fillMaxWidth()) {
          Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("Installation failed", color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.titleMedium)
            Text(state.message)
            OutlinedButton(onClick = { vm.dismissInstallMessage() }) { Text("Dismiss") }
          }
        }
      }
      InstallState.Idle -> Unit
    }
  }

  pendingRemoval?.let { distro ->
    AlertDialog(
      onDismissRequest = { pendingRemoval = null },
      title = { Text("Remove ${distro.title}?") },
      text = { Text("This removes the app-managed ${distro.title} root filesystem and its installed packages. Your shared home files are kept.") },
      confirmButton = {
        TextButton(onClick = { vm.removeLinux(distro); pendingRemoval = null }) { Text("Remove environment") }
      },
      dismissButton = {
        TextButton(onClick = { pendingRemoval = null }) { Text("Cancel") }
      },
    )
  }
}
