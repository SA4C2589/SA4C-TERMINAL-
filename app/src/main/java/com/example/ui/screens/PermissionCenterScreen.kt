package com.example.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import com.example.terminal.RootAccessResult
import com.example.terminal.RootAccessStatus
import com.example.terminal.RootBridge
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@Composable
fun PermissionCenterScreen() {
  var rootResult by remember { mutableStateOf<RootAccessResult?>(null) }
  var checking by remember { mutableStateOf(false) }
  val scope = rememberCoroutineScope()

  fun refreshRootStatus() {
    if (checking) return
    scope.launch {
      checking = true
      rootResult = withContext(Dispatchers.IO) { RootBridge.probeRootAccess() }
      checking = false
    }
  }

  LaunchedEffect(Unit) { refreshRootStatus() }

  val rootStatus = rootResult?.status
  val rootAvailable = rootStatus == RootAccessStatus.ROOT_CONFIRMED

  Column(
    modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
    verticalArrangement = Arrangement.spacedBy(12.dp),
  ) {
    Text("Permission Center", style = MaterialTheme.typography.headlineSmall)
    Text(
      "Review which execution permissions are actually available on this device.",
      style = MaterialTheme.typography.bodyMedium,
      color = MaterialTheme.colorScheme.onSurfaceVariant,
    )

    Card(modifier = Modifier.fillMaxWidth().testTag("permission_standard_mode")) {
      Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("Standard Mode", style = MaterialTheme.typography.titleMedium)
        Text("AVAILABLE", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.labelLarge)
        Text("Uses the app's normal Android sandbox permissions. This is the current default execution context.")
      }
    }

    Card(modifier = Modifier.fillMaxWidth().testTag("permission_adb_mode")) {
      Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("ADB Mode", style = MaterialTheme.typography.titleMedium)
        Text("NOT CONNECTED", color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.labelLarge)
        Text("An authorized ADB transport has not been integrated yet. USB or wireless debugging is not assumed to be connected.")
      }
    }

    Card(modifier = Modifier.fillMaxWidth().testTag("permission_root_mode")) {
      Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("Root Mode", style = MaterialTheme.typography.titleMedium)
        when {
          checking -> {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
              CircularProgressIndicator()
              Text("Checking superuser authorization…")
            }
          }
          rootResult == null -> Text("Root status has not been checked.")
          else -> {
            val label = when (rootStatus) {
              RootAccessStatus.ROOT_CONFIRMED -> "ROOT CONFIRMED (UID 0)"
              RootAccessStatus.SU_NOT_FOUND -> "SU NOT FOUND"
              RootAccessStatus.AUTHORIZATION_DENIED -> "AUTHORIZATION DENIED"
              RootAccessStatus.NOT_ROOT -> "UID 0 NOT CONFIRMED"
              RootAccessStatus.TIMED_OUT -> "CHECK TIMED OUT"
              RootAccessStatus.ERROR -> "CHECK ERROR"
              null -> "UNKNOWN"
            }
            Text(
              label,
              color = if (rootAvailable) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.error,
              style = MaterialTheme.typography.labelLarge,
            )
            Text(rootResult?.detail.orEmpty(), style = MaterialTheme.typography.bodyMedium)
            if (!rootAvailable) {
              Text(
                "Root commands remain unavailable. SA4C will not attempt to gain privileges or bypass Android security.",
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = MaterialTheme.typography.bodySmall,
              )
            }
          }
        }
        OutlinedButton(
          onClick = { refreshRootStatus() },
          enabled = !checking,
          modifier = Modifier.testTag("permission_root_refresh"),
        ) {
          Text(if (checking) "Checking…" else "Recheck Root permission")
        }
      }
    }

    Surface(
      color = MaterialTheme.colorScheme.secondaryContainer,
      shape = MaterialTheme.shapes.medium,
      modifier = Modifier.fillMaxWidth(),
    ) {
      Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("Current mode: Standard", style = MaterialTheme.typography.titleSmall)
        Text(
          "This screen reports permission availability. Root and ADB command routing are not yet connected to the terminal, so unavailable modes cannot be selected here.",
          style = MaterialTheme.typography.bodySmall,
        )
      }
    }

    Button(onClick = { refreshRootStatus() }, enabled = !checking, modifier = Modifier.fillMaxWidth()) {
      Text("Refresh permission status")
    }
  }
}
