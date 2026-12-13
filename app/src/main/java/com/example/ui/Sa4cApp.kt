package com.example.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Code
import androidx.compose.material.icons.filled.Computer
import androidx.compose.material.icons.filled.Folder
import androidx.compose.material.icons.filled.Inventory2
import androidx.compose.material.icons.filled.Terminal
import androidx.compose.material.icons.outlined.Code
import androidx.compose.material.icons.outlined.Computer
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.Inventory2
import androidx.compose.material.icons.outlined.Terminal
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import com.example.R
import com.example.model.OsEnvironmentType
import com.example.shell.Distro
import com.example.shell.ShellViewModel
import com.example.ui.screens.PackagesScreen
import com.example.ui.screens.ShellScreen
import com.example.ui.screens.SystemsScreen
import com.example.ui.screens.TerminalScreen
import com.example.ui.screens.WorkspaceScreen
import com.example.ui.theme.Sa4cTerminalTheme
import com.example.viewmodel.Sa4cViewModel

const val ROUTE_SHELL = "shell"
const val ROUTE_TERMINAL = "terminal"
const val ROUTE_PACKAGES = "packages"
const val ROUTE_SYSTEMS = "systems"
const val ROUTE_WORKSPACE = "workspace"

private data class NavDestination(
  val route: String,
  val labelRes: Int,
  val selectedIcon: ImageVector,
  val unselectedIcon: ImageVector,
)

private val destinations =
  listOf(
    NavDestination(
      ROUTE_SHELL,
      R.string.nav_shell,
      Icons.Filled.Code,
      Icons.Outlined.Code,
    ),
    NavDestination(
      ROUTE_TERMINAL,
      R.string.nav_terminal,
      Icons.Filled.Terminal,
      Icons.Outlined.Terminal,
    ),
    NavDestination(
      ROUTE_PACKAGES,
      R.string.nav_packages,
      Icons.Filled.Inventory2,
      Icons.Outlined.Inventory2,
    ),
    NavDestination(
      ROUTE_SYSTEMS,
      R.string.nav_systems,
      Icons.Filled.Computer,
      Icons.Outlined.Computer,
    ),
    NavDestination(
      ROUTE_WORKSPACE,
      R.string.nav_workspace,
      Icons.Filled.Folder,
      Icons.Outlined.Folder,
    ),
  )

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Sa4cApp(vm: Sa4cViewModel = viewModel(), shellVm: ShellViewModel = viewModel()) {
  val darkTheme by vm.darkTheme.collectAsStateWithLifecycle()
  val showExtraKeys by vm.showExtraKeys.collectAsStateWithLifecycle()
  val fontSize by vm.fontSize.collectAsStateWithLifecycle()
  val backgroundServiceEnabled by vm.backgroundServiceEnabled.collectAsStateWithLifecycle()
  val safTreeUri by vm.safTreeUri.collectAsStateWithLifecycle()
  val safEntries by vm.safEntries.collectAsStateWithLifecycle()
  val focusMode by vm.focusMode.collectAsStateWithLifecycle()
  val nanoPath by vm.nanoTargetPath.collectAsStateWithLifecycle()
  val nanoContent by vm.nanoContent.collectAsStateWithLifecycle()
  val htopActive by vm.htopActive.collectAsStateWithLifecycle()
  val desktopBridgeActive by vm.desktopBridgeActive.collectAsStateWithLifecycle()
  val pagerTitle by vm.pagerTitle.collectAsStateWithLifecycle()
  val pagerLines by vm.pagerLines.collectAsStateWithLifecycle()
  val sessions by vm.sessions.collectAsStateWithLifecycle()
  val activeSessionId by vm.activeSessionId.collectAsStateWithLifecycle()
  val splitPaneSessionId by vm.splitPaneSessionId.collectAsStateWithLifecycle()
  val inputBuffer by vm.inputBuffer.collectAsStateWithLifecycle()
  val ctrlActive by vm.ctrlActive.collectAsStateWithLifecycle()
  val altActive by vm.altActive.collectAsStateWithLifecycle()
  val installedPackageIds by vm.installedPackageIds.collectAsStateWithLifecycle()
  val installedSystemIds by vm.installedSystemIds.collectAsStateWithLifecycle()
  val runningSystemIds by vm.runningSystemIds.collectAsStateWithLifecycle()
  val selectedManager by vm.selectedManager.collectAsStateWithLifecycle()
  val selectedCategory by vm.selectedCategory.collectAsStateWithLifecycle()
  val packageQuery by vm.packageQuery.collectAsStateWithLifecycle()
  val filteredPackages by vm.filteredPackages.collectAsStateWithLifecycle()
  val workspaceSubPath by vm.workspaceSubPath.collectAsStateWithLifecycle()
  val workspaceFiles by vm.workspaceFiles.collectAsStateWithLifecycle()
  val editingFilePath by vm.editingFilePath.collectAsStateWithLifecycle()
  val editingFileContent by vm.editingFileContent.collectAsStateWithLifecycle()
  val telemetry by vm.telemetry.collectAsStateWithLifecycle()
  val snackbarMessage by vm.snackbarMessage.collectAsStateWithLifecycle()

  val activeSession = sessions.find { it.id == activeSessionId } ?: sessions.first()
  val splitPaneSession =
    splitPaneSessionId?.let { id -> sessions.find { it.id == id && it.id != activeSession.id } }
  val navController = rememberNavController()
  val backStackEntry by navController.currentBackStackEntryAsState()
  val currentRoute = backStackEntry?.destination?.route ?: ROUTE_SHELL
  val snackbarHostState = remember { SnackbarHostState() }

  LaunchedEffect(snackbarMessage) {
    val msg = snackbarMessage
    if (msg != null) {
      snackbarHostState.showSnackbar(msg)
      vm.consumeSnackbar()
    }
  }

  val navigateToRoute: (String) -> Unit = { route ->
    navController.navigate(route) {
      popUpTo(navController.graph.findStartDestination().id) { saveState = true }
      launchSingleTop = true
      restoreState = true
    }
  }

  Sa4cTerminalTheme(darkTheme = darkTheme) {
    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
      val useNavigationRail = maxWidth >= 600.dp
      val showChrome = !(currentRoute == ROUTE_TERMINAL && focusMode)
      val fullBleed = currentRoute == ROUTE_TERMINAL || currentRoute == ROUTE_SHELL

      Scaffold(
        contentWindowInsets = WindowInsets.safeDrawing,
        snackbarHost = { SnackbarHost(hostState = snackbarHostState) },
        topBar = {
          // Only show global TopAppBar on non-Terminal tabs so Terminal stays spacious and uncluttered
          if (!fullBleed) {
            CenterAlignedTopAppBar(
              title = {
                Text(
                  text = "SA4C-TERMINAL",
                  style = MaterialTheme.typography.titleMedium,
                  fontWeight = FontWeight.Bold,
                  color = MaterialTheme.colorScheme.primary,
                )
              },
              colors =
                TopAppBarDefaults.centerAlignedTopAppBarColors(
                  containerColor = MaterialTheme.colorScheme.surface
                ),
            )
          }
        },
        bottomBar = {
          if (!useNavigationRail && showChrome) {
            NavigationBar(containerColor = MaterialTheme.colorScheme.surface) {
              destinations.forEach { dest ->
                val selected = currentRoute == dest.route
                val label = stringResource(dest.labelRes)
                NavigationBarItem(
                  selected = selected,
                  onClick = { navigateToRoute(dest.route) },
                  icon = {
                    Icon(
                      imageVector = if (selected) dest.selectedIcon else dest.unselectedIcon,
                      contentDescription = label,
                    )
                  },
                  label = { Text(label) },
                  modifier = Modifier.testTag("nav_${dest.route}"),
                )
              }
            }
          }
        },
      ) { innerPadding ->
        Row(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
          if (useNavigationRail && showChrome) {
            NavigationRail(containerColor = MaterialTheme.colorScheme.surface) {
              destinations.forEach { dest ->
                val selected = currentRoute == dest.route
                val label = stringResource(dest.labelRes)
                NavigationRailItem(
                  selected = selected,
                  onClick = { navigateToRoute(dest.route) },
                  icon = {
                    Icon(
                      imageVector = if (selected) dest.selectedIcon else dest.unselectedIcon,
                      contentDescription = label,
                    )
                  },
                  label = { Text(label) },
                  modifier = Modifier.testTag("nav_${dest.route}"),
                )
              }
            }
          }

          Box(modifier = Modifier.weight(1f).fillMaxSize()) {
            NavHost(navController = navController, startDestination = ROUTE_SHELL) {
              composable(ROUTE_SHELL) { ShellScreen(vm = shellVm) }
              composable(ROUTE_TERMINAL) {
                TerminalScreen(
                  sessions = sessions,
                  activeSession = activeSession,
                  splitPaneSession = splitPaneSession,
                  inputBuffer = inputBuffer,
                  ctrlActive = ctrlActive,
                  altActive = altActive,
                  showExtraKeys = showExtraKeys,
                  fontSize = fontSize,
                  focusMode = focusMode,
                  nanoPath = nanoPath,
                  nanoContent = nanoContent,
                  htopActive = htopActive,
                  desktopBridgeActive = desktopBridgeActive,
                  pagerTitle = pagerTitle,
                  pagerLines = pagerLines,
                  runningSystemIds = runningSystemIds,
                  telemetry = telemetry,
                  promptPrefix = vm.formatPromptPrefix(activeSession),
                  onSelectSession = vm::selectSession,
                  onNewSession = vm::openNewSession,
                  onCloseSession = vm::closeSession,
                  onToggleSplitPane = vm::toggleSplitPane,
                  onInputChange = vm::updateInputBuffer,
                  onSubmitCommand = vm::submitCommand,
                  onExtraKey = vm::sendExtraKey,
                  onInterruptProcess = vm::interruptActiveProcess,
                  onClearSession = vm::clearActiveSession,
                  onChangeFontSize = vm::setFontSize,
                  onToggleFocusMode = vm::toggleFocusMode,
                  onUpdateNanoContent = vm::updateNanoContent,
                  onSaveNano = vm::saveNanoFile,
                  onCloseNano = vm::closeNano,
                  onOpenHtop = vm::openHtop,
                  onCloseHtop = vm::closeHtop,
                  onOpenDesktop = vm::openDesktopBridge,
                  onCloseDesktop = vm::closeDesktopBridge,
                  onClosePager = vm::closePager,
                  onRefreshTelemetry = vm::refreshTelemetry,
                  onProbeVnc = vm::probeVnc,
                )
              }
              composable(ROUTE_PACKAGES) {
                PackagesScreen(
                  packages = filteredPackages,
                  installedIds = installedPackageIds,
                  selectedManager = selectedManager,
                  selectedCategory = selectedCategory,
                  searchQuery = packageQuery,
                  onSelectManager = vm::selectManagerFilter,
                  onSelectCategory = vm::selectCategoryFilter,
                  onSearchQueryChange = vm::updatePackageQuery,
                  onToggleInstall = vm::togglePackageInstall,
                  onRunInTerminal = { cli ->
                    vm.submitCommand(cli)
                    navigateToRoute(ROUTE_TERMINAL)
                  },
                  onUpdateAll = {
                    vm.runUpdateAllInTerminal()
                    navigateToRoute(ROUTE_TERMINAL)
                  },
                )
              }
              composable(ROUTE_SYSTEMS) {
                SystemsScreen(
                  installedSystemIds = installedSystemIds,
                  runningSystemIds = runningSystemIds,
                  onToggleInstall = vm::toggleSystemInstall,
                  onLaunchSystem = { sys ->
                    val real =
                      when (sys.envType) {
                        OsEnvironmentType.KALI_LINUX -> Distro.KALI
                        OsEnvironmentType.UBUNTU -> Distro.UBUNTU
                        OsEnvironmentType.DEBIAN -> Distro.DEBIAN
                        OsEnvironmentType.ALPINE -> Distro.ALPINE
                        else -> null
                      }
                    if (real != null) {
                      shellVm.openOrInstall(real)
                      navigateToRoute(ROUTE_SHELL)
                    } else {
                      vm.launchSystemInTerminal(sys)
                      navigateToRoute(ROUTE_TERMINAL)
                    }
                  },
                  onStopSystem = vm::stopSystem,
                )
              }
              composable(ROUTE_WORKSPACE) {
                WorkspaceScreen(
                  subPath = workspaceSubPath,
                  files = workspaceFiles,
                  editingFilePath = editingFilePath,
                  editingContent = editingFileContent,
                  telemetry = telemetry,
                  darkTheme = darkTheme,
                  showExtraKeys = showExtraKeys,
                  fontSize = fontSize,
                  backgroundServiceEnabled = backgroundServiceEnabled,
                  safTreeUri = safTreeUri,
                  safEntries = safEntries,
                  onNavigateUp = vm::navigateWorkspaceUp,
                  onOpenFile = vm::openFileForEditing,
                  onDeleteEntry = vm::deleteWorkspaceEntry,
                  onUpdateEditingContent = vm::updateEditingContent,
                  onSaveFile = vm::saveEditingFile,
                  onCloseEditor = vm::closeEditor,
                  onCreateFile = vm::createWorkspaceFile,
                  onCreateFolder = vm::createWorkspaceFolder,
                  onRunScriptInTerminal = { cmd ->
                    vm.submitCommand(cmd)
                    navigateToRoute(ROUTE_TERMINAL)
                  },
                  onToggleDarkTheme = vm::setDarkTheme,
                  onToggleExtraKeys = vm::setShowExtraKeys,
                  onFontSizeChange = vm::setFontSize,
                  onToggleBackgroundService = vm::setBackgroundServiceEnabled,
                  onSafFolderPicked = vm::onSafFolderPicked,
                  onImportSafEntry = vm::importSafEntry,
                  onExportFileToSaf = vm::exportFileToSaf,
                )
              }
            }
          }
        }
      }
    }
  }
}
