package com.logosforgestudios.diamond.ui

import android.content.Intent
import com.logosforgestudios.diamond.update.MarkdownChangelogView
import android.net.Uri
import android.content.res.Configuration
import android.os.Build
import android.provider.DocumentsContract
import android.provider.Settings
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.BorderStroke
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.runtime.Immutable
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.automirrored.rounded.KeyboardArrowRight
import androidx.compose.material.icons.automirrored.rounded.Logout
import androidx.compose.material.icons.outlined.GridView
import androidx.compose.material.icons.outlined.Explore
import androidx.compose.material.icons.outlined.Home
import androidx.compose.material.icons.outlined.Layers
import androidx.compose.material.icons.outlined.Person as OutlinedPerson
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.RadioButtonUnchecked
import androidx.compose.material.icons.rounded.CloudDownload
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Public
import androidx.compose.ui.graphics.asImageBitmap
import androidx.core.content.ContextCompat
import androidx.core.graphics.drawable.toBitmap
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Explore
import androidx.compose.material.icons.rounded.Extension
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.BugReport
import androidx.compose.material.icons.rounded.FileDownload
import androidx.compose.material.icons.rounded.FileUpload
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Gamepad
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.IosShare
import androidx.compose.material.icons.rounded.NewReleases
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.Layers
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.NightlightRound
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.Palette
import androidx.compose.material.icons.rounded.Contrast
import androidx.compose.material.icons.rounded.DarkMode
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.PersonAdd
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.Storage
import androidx.compose.material.icons.rounded.TouchApp
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Verified
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.NavigationRailItemDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.ColorMatrix
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.logosforgestudios.diamond.R
import com.logosforgestudios.diamond.engine.DeviceGpuInfo
import com.logosforgestudios.diamond.engine.HORIZON_MC_VERSION
import com.logosforgestudios.diamond.engine.BETA_CHANGELOG_VERSION
import com.logosforgestudios.diamond.engine.HorizonAccount
import com.logosforgestudios.diamond.engine.DmodValidationReport
import com.logosforgestudios.diamond.engine.DmodValidationStatus
import com.logosforgestudios.diamond.engine.DmodConfigSchema
import com.logosforgestudios.diamond.engine.DmodSettingField
import com.logosforgestudios.diamond.engine.DmodSettingType
import com.logosforgestudios.diamond.engine.DmodSettingsEngine
import com.logosforgestudios.diamond.update.DiamondUpdateDialog
import com.logosforgestudios.diamond.update.UpdateCheckResult
import com.logosforgestudios.diamond.update.UpdateManager
import com.logosforgestudios.diamond.update.UpdateReleaseInfo
import com.logosforgestudios.diamond.engine.DmodValidator
import com.logosforgestudios.diamond.engine.HorizonEngine
import com.logosforgestudios.diamond.engine.HorizonNativeBridge
import com.logosforgestudios.diamond.engine.DiamondGameVersion
import com.logosforgestudios.diamond.engine.InstanceSummaryCounts
import com.logosforgestudios.diamond.engine.SavedWorldInfo
import com.logosforgestudios.diamond.engine.VersionInstance
import com.logosforgestudios.diamond.engine.ShaderOptionDef
import com.logosforgestudios.diamond.engine.ShaderPackOptionsEngine
import com.logosforgestudios.diamond.engine.ShaderPackOptionsModel
import com.logosforgestudios.diamond.engine.ShaderProfileDef
import com.logosforgestudios.diamond.engine.ShaderScreenEntry
import com.logosforgestudios.diamond.engine.HorizonSettings
import com.logosforgestudios.diamond.engine.ModSettingSchema
import com.logosforgestudios.diamond.engine.DiamondHubClient
import com.logosforgestudios.diamond.engine.ModrinthClient
import com.logosforgestudios.diamond.engine.ModrinthProjectDetails
import com.logosforgestudios.diamond.engine.ModrinthProjectHit
import com.logosforgestudios.diamond.engine.ModrinthSortOption
import com.logosforgestudios.diamond.engine.ModrinthVersionEntry
import com.logosforgestudios.diamond.engine.ModrinthVersionFile
import com.logosforgestudios.diamond.engine.RemoteImageCache
import com.logosforgestudios.diamond.engine.ManagedPackItem
import com.logosforgestudios.diamond.engine.PackKind
import com.logosforgestudios.diamond.engine.SetupProgress
import com.logosforgestudios.diamond.controls.GlobalTouchSettings
import com.logosforgestudios.diamond.controls.TouchControlEditorScreen
import com.logosforgestudios.diamond.controls.TouchControlLayout
import com.logosforgestudios.diamond.controls.TouchControlsManager
import com.logosforgestudios.diamond.controls.ControlsConverterDialog
import com.logosforgestudios.diamond.controls.OnlineConverterSetupDialog
import androidx.compose.runtime.collectAsState
import com.logosforgestudios.diamond.controls.TouchControlsConverter
import com.logosforgestudios.diamond.input.ControllerCalibrationDialog
import com.logosforgestudios.diamond.input.DetectedGamepad
import com.logosforgestudios.diamond.input.GamepadAndKbmSettingsSection
import com.logosforgestudios.diamond.input.GamepadConfigStore
import com.logosforgestudios.diamond.input.HardwareConnectedLauncherDialog
import com.logosforgestudios.diamond.input.HardwareConnectionEvent
import com.logosforgestudios.diamond.input.HardwareInputDetector
import com.logosforgestudios.diamond.input.HardwareInputSessionFlags
import com.logosforgestudios.diamond.crash.CrashDetector
import com.logosforgestudios.diamond.crash.CrashReportData
import com.logosforgestudios.diamond.storage.DiamondStorageProvider
import com.logosforgestudios.diamond.ui.theme.DiamondLauncherTheme
import com.logosforgestudios.diamond.ui.theme.DiamondSansFontFamily
import com.logosforgestudios.diamond.ui.theme.GothicAmethyst
import com.logosforgestudios.diamond.ui.theme.GothicAmethystGlow
import com.logosforgestudios.diamond.ui.theme.GothicBorder
import com.logosforgestudios.diamond.ui.theme.GothicBorderHighlight
import com.logosforgestudios.diamond.ui.theme.GothicCrimson
import com.logosforgestudios.diamond.ui.theme.GothicCursiveBrandTitle
import com.logosforgestudios.diamond.ui.theme.GothicDimSilver
import com.logosforgestudios.diamond.ui.theme.GothicMutedSilver
import com.logosforgestudios.diamond.ui.theme.GothicObsidian
import com.logosforgestudios.diamond.ui.theme.GothicPitchBlack
import com.logosforgestudios.diamond.ui.theme.GothicSilver
import com.logosforgestudios.diamond.ui.theme.GothicSuccess
import com.logosforgestudios.diamond.ui.theme.GothicSurface
import com.logosforgestudios.diamond.ui.theme.GothicSurfaceElevated
import java.io.File
import java.nio.charset.StandardCharsets
import java.util.Locale
import kotlin.math.PI
import kotlin.math.roundToInt
import kotlin.math.sin

private val HeroCardShape = RoundedCornerShape(22.dp)
private val TileCardShape = RoundedCornerShape(16.dp)
private val SquircleShape = RoundedCornerShape(14.dp)


private data class ResumeSnapshot(
    val diskSettings: HorizonSettings,
    val diskModSettings: Map<String, Boolean>,
    val diskAccounts: Pair<List<HorizonAccount>, String?>,
    val versionReady: Boolean,
    val smartMemory: HorizonEngine.Companion.SmartMemoryProfile,
    val globalTouchSettings: GlobalTouchSettings,
    val availableControlLayouts: List<TouchControlLayout>,
    val installedSizeMib: Float,
    val auditReport: HorizonEngine.Companion.VerificationAuditReport,
    val mods: List<ManagedPackItem>,
    val shaders: List<ManagedPackItem>,
    val resourcePacks: List<ManagedPackItem>,
    val crash: CrashReportData?,
    val betaChangelogSeen: Boolean,
)

private enum class ActiveQuickTile {
    NONE,
    PROFILE,
    RENDERER,
    RAM,
    FPS,
}

private enum class SettingsCategory(
    val title: String,
    val subtitle: String,
    val icon: ImageVector,
) {
    GRAPHICS("Video Settings", "Vulkan / OpenGL ES, unified FPS limit, VSync & resolution scale", Icons.Rounded.Code),
    CONTROLS("Controls", "Control Editor, layout selector, sensitivity, inverted Y & opacity", Icons.Rounded.Gamepad),
    CULLING("GPU & Culling", "Frustum culling, caves, entities, shadows & FXAA", Icons.Rounded.Tune),
    MEMORY("Memory & Runtime", "Smart RAM detector, heap allocation & worker threads", Icons.Rounded.Memory),
    STORAGE("Storage & Verification", "Graded installation audit, SAF Google Files & crash logs", Icons.Rounded.Storage),
    APPEARANCE("Appearance", "Main monochrome, Material You & custom color wheel", Icons.Rounded.Palette),
    ABOUT("About", "Diamond Launcher, GoyDevv, LogosForge Studios & updates", Icons.Rounded.Info),
}

private data class NavDestination(
    val label: String,
    val selectedIcon: ImageVector,
    val unselectedIcon: ImageVector,
)

private val Destinations = listOf(
    NavDestination("Play", Icons.Rounded.Home, Icons.Outlined.Home),
    NavDestination("Versions", Icons.Rounded.Layers, Icons.Outlined.Layers),
    NavDestination("Discover", Icons.Rounded.Explore, Icons.Outlined.Explore),
    NavDestination("Manage", Icons.Rounded.GridView, Icons.Outlined.GridView),
    NavDestination("Settings", Icons.Rounded.Settings, Icons.Outlined.Settings),
)

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun LauncherScreen(openControlEditorTrigger: Int = 0) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val engine = remember(context) { HorizonEngine(context) }

    var settings by remember { mutableStateOf(engine.peekCachedSettings()) }
    val selectedGameVersion = remember(settings.selectedProtocolId) {
        DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
    }
    var modSettings by remember { mutableStateOf(engine.peekCachedModSettings()) }
    var accountsState by remember { mutableStateOf(engine.peekCachedAccounts()) }
    val accounts = accountsState.first
    val selectedAccountUuid = accountsState.second
    val activeAccount = remember(accounts, selectedAccountUuid) {
        accounts.firstOrNull { it.uuid == selectedAccountUuid } ?: accounts.firstOrNull()
    }

    var needsOptimization by remember { mutableStateOf(engine.needsFirstLaunchOptimization()) }
    var optimizationStep by remember { mutableStateOf("Checking device hardware & Vulkan capabilities...") }
    var optimizationProgress by remember { mutableStateOf(0.15f) }
    var introLoaded by remember { mutableStateOf(!needsOptimization) }
    var launchingGameStage by remember { mutableStateOf<String?>(null) }
    var customDrivers by remember { mutableStateOf<List<String>>(emptyList()) }
    var hasCustomSkin by remember { mutableStateOf(false) }
    var selectedTab by remember { mutableIntStateOf(0) }
    var activeSettingsCategory by remember { mutableStateOf<SettingsCategory?>(null) }

    var versionReady by remember { mutableStateOf(false) }
    var installedSizeMib by remember { mutableStateOf(0f) }
    var auditReport by remember {
        mutableStateOf(
            HorizonEngine.Companion.VerificationAuditReport(
                grade = "A+ • Ready",
                scorePercent = 100,
                summary = "Checking Horizon ${selectedGameVersion.versionName} installation...",
                items = emptyList(),
                readyToPlay = false,
            ),
        )
    }
    var smartMemory by remember {
        mutableStateOf(
            HorizonEngine.Companion.SmartMemoryProfile(
                totalDeviceRamMb = 6144,
                availableRamMb = 2800,
                lowMemory = false,
                recommendedAllocMb = 2560,
                minSafeAllocMb = 1024,
                maxSafeAllocMb = 4096,
                tierLabel = "6 GB Balanced Mobile Profile",
            ),
        )
    }

    var globalTouchSettings by remember {
        mutableStateOf(GlobalTouchSettings())
    }
    var availableControlLayouts by remember {
        mutableStateOf<List<TouchControlLayout>>(emptyList())
    }
    var activeEditorLayout by remember {
        mutableStateOf<TouchControlLayout?>(null)
    }
    LaunchedEffect(openControlEditorTrigger, introLoaded) {
        if (openControlEditorTrigger > 0 && introLoaded) {
            val activeLay = withContext(Dispatchers.IO) {
                val cfg = TouchControlsManager.loadGlobalSettings(context)
                TouchControlsManager.loadLayout(context, cfg.activeLayoutName)
            }
            activeEditorLayout = activeLay
        }
    }
    var showControlPickerDialog by remember { mutableStateOf(false) }
    var showCreateNewControlDialog by remember { mutableStateOf(false) }
    var showControlsConverterDialog by remember { mutableStateOf(false) }
    var kbmDialogPayload by remember { mutableStateOf<HardwareConnectionEvent.KeyboardMouseConnected?>(null) }
    var calibratingGamepad by remember { mutableStateOf<DetectedGamepad?>(null) }
    val launcherInputDetector = remember(context) {
        HardwareInputDetector(context) { ev ->
            when (ev) {
                is HardwareConnectionEvent.KeyboardMouseConnected -> {
                    kbmDialogPayload = ev
                }
                is HardwareConnectionEvent.GamepadConnected -> {
                    val existingCal = GamepadConfigStore.loadCalibration(context, ev.gamepad.profileKey)
                    if (existingCal == null || (!existingCal.calibrated && !existingCal.skipped)) {
                        calibratingGamepad = ev.gamepad
                    }
                }
                is HardwareConnectionEvent.DeviceDisconnected -> Unit
            }
        }
    }
    DisposableEffect(launcherInputDetector) {
        launcherInputDetector.start()
        onDispose { launcherInputDetector.stop() }
    }
    val launcherHardwareState by launcherInputDetector.state.collectAsState()
    LaunchedEffect(introLoaded, launcherHardwareState) {
        if (!introLoaded) return@LaunchedEffect
        if (launcherHardwareState.hasKeyboardOrMouse && !HardwareInputSessionFlags.launcherKbmDialogShownThisLaunch) {
            HardwareInputSessionFlags.launcherKbmDialogShownThisLaunch = true
            kbmDialogPayload = HardwareConnectionEvent.KeyboardMouseConnected(
                title = "${launcherHardwareState.keyboardMouseSummary()} Connected",
                subtitle = launcherHardwareState.keyboardMouseDeviceSubtitle(),
                hasKeyboard = launcherHardwareState.hasKeyboard,
                hasMouse = launcherHardwareState.hasMouse,
            )
        }
        val gp = launcherHardwareState.primaryGamepad
        if (gp != null && gp.profileKey !in HardwareInputSessionFlags.launcherGamepadPromptShownKeys) {
            HardwareInputSessionFlags.launcherGamepadPromptShownKeys.add(gp.profileKey)
            val existingCal = GamepadConfigStore.loadCalibration(context, gp.profileKey)
            if (existingCal == null || (!existingCal.calibrated && !existingCal.skipped)) {
                calibratingGamepad = gp
            }
        }
    }
    var showOnlineConverterSetupDialog by remember { mutableStateOf(false) }

    var activeQuickTile by remember { mutableStateOf(ActiveQuickTile.NONE) }
    var launchError by remember { mutableStateOf<String?>(null) }
    var modLoadErrors by remember { mutableStateOf<List<Pair<String, String>>>(emptyList()) }

    var showDownloadDialog by remember { mutableStateOf(false) }
    var showVerifyDialog by remember { mutableStateOf(false) }
    var showWhatsNewDialog by remember { mutableStateOf(false) }
    var availableUpdateRelease by remember { mutableStateOf<UpdateReleaseInfo?>(null) }
    var checkingForUpdates by remember { mutableStateOf(false) }
    var updateStatusBanner by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(Unit) {
        val result = UpdateManager.checkForUpdates(context)
        if (result is UpdateCheckResult.UpdateAvailable) {
            availableUpdateRelease = result.release
        }
    }
    var showDiagnosticsDialog by remember { mutableStateOf(false) }
    var diagnosticsReportText by remember { mutableStateOf("") }
    var setupProgress by remember { mutableStateOf(SetupProgress(versionId = HORIZON_MC_VERSION)) }

    var packRefreshTick by remember { mutableIntStateOf(0) }
    var modsList by remember { mutableStateOf<List<ManagedPackItem>>(emptyList()) }
    var shadersList by remember { mutableStateOf<List<ManagedPackItem>>(emptyList()) }
    var resourcePacksList by remember { mutableStateOf<List<ManagedPackItem>>(emptyList()) }
    var preloadedShaders by remember { mutableStateOf<List<ModrinthProjectHit>>(emptyList()) }

    LaunchedEffect(Unit) {
        if (needsOptimization) {
            optimizationStep = "Detecting GPU, CPU cores & Smart RAM profile..."
            optimizationProgress = 0.25f
            delay(180)
        }
        val snapshot = withContext(Dispatchers.IO) {
            val mem = engine.detectSmartMemoryProfile()
            val diskSettings = engine.reloadSettingsFromDisk()
            RemoteImageCache.configure(context, diskSettings.lowRamImageCache)
            val diskModSettings = engine.loadModSettings()
            val diskAccounts = engine.loadAccounts()
            val prepared = engine.ensurePreparedFromLocalIfInstalled()
            val touchCfg = TouchControlsManager.loadGlobalSettings(context)
            val layouts = TouchControlsManager.listLayouts(context)
            val sizeMib = if (prepared) HorizonEngine.readOrComputeInstallMetrics(context).totalSizeMib else 0f
            val report = HorizonEngine.Companion.VerificationAuditReport(
                grade = if (prepared) "A+ • Ready" else "Setup Needed",
                scorePercent = if (prepared) 100 else 0,
                summary = if (prepared) "Horizon ${DiamondGameVersion.fromProtocolId(diskSettings.selectedProtocolId).versionName} ready (tap Verify for full file scan)" else "Download required",
                items = emptyList(),
                readyToPlay = prepared,
            )
            val loadedMods = engine.listPacks(PackKind.MOD)
            val loadedShaders = engine.listPacks(PackKind.SHADER)
            val loadedPacks = engine.listPacks(PackKind.RESOURCE)
            (loadedMods + loadedShaders + loadedPacks).forEach { item ->
                val p = item.iconPath
                if (!p.isNullOrBlank()) {
                    RemoteImageCache.loadLocalFile(p, maxDimPx = 128)
                }
            }
            val crash = CrashDetector.checkForNewCrash(context)
            val betaChangelogSeen = engine.hasSeenBetaChangelog()
            ResumeSnapshot(
                diskSettings = diskSettings,
                diskModSettings = diskModSettings,
                diskAccounts = diskAccounts,
                versionReady = prepared,
                smartMemory = mem,
                globalTouchSettings = touchCfg,
                availableControlLayouts = layouts,
                installedSizeMib = sizeMib,
                auditReport = report,
                mods = loadedMods,
                shaders = loadedShaders,
                resourcePacks = loadedPacks,
                crash = crash,
                betaChangelogSeen = betaChangelogSeen,
            )
        }
        settings = snapshot.diskSettings
        modSettings = snapshot.diskModSettings
        accountsState = snapshot.diskAccounts
        versionReady = snapshot.versionReady
        smartMemory = snapshot.smartMemory
        globalTouchSettings = snapshot.globalTouchSettings
        availableControlLayouts = snapshot.availableControlLayouts
        installedSizeMib = snapshot.installedSizeMib
        auditReport = snapshot.auditReport
        modsList = snapshot.mods
        shadersList = snapshot.shaders
        resourcePacksList = snapshot.resourcePacks
        val syncedDrivers = withContext(Dispatchers.IO) { engine.listCustomDrivers() }
        val syncedSkin = withContext(Dispatchers.IO) { engine.hasCustomSkin() }
        customDrivers = syncedDrivers
        hasCustomSkin = syncedSkin
        val startupModErrs = withContext(Dispatchers.IO) { engine.readModLoadErrors() }
        if (startupModErrs.isNotEmpty()) {
            modLoadErrors = startupModErrs
        }
        if (snapshot.diskSettings.autoSmartRam && snapshot.diskSettings.memoryMb != snapshot.smartMemory.recommendedAllocMb) {
            val autoSynced = snapshot.diskSettings.copy(memoryMb = snapshot.smartMemory.recommendedAllocMb)
            settings = autoSynced
            withContext(Dispatchers.IO) { engine.saveSettings(autoSynced) }
        }
        if (needsOptimization) {
            optimizationStep = "Indexing shaders, mods & touch control presets..."
            optimizationProgress = 0.68f
            delay(200)
            optimizationStep = "Optimizing launcher cache for instant launches..."
            optimizationProgress = 0.96f
            withContext(Dispatchers.IO) { engine.markFirstLaunchOptimized() }
            delay(180)
            needsOptimization = false
        }
        introLoaded = true
        if (snapshot.crash != null) {
            CrashDetector.launchCrashActivity(context, snapshot.crash)
        } else if (!snapshot.betaChangelogSeen) {
            showWhatsNewDialog = true
        }
        launch(Dispatchers.IO) {
            delay(1500L)
            ModrinthClient.searchProjects("", "shader", limit = 24).onSuccess { hits ->
                withContext(Dispatchers.Main) { preloadedShaders = hits }
                hits.take(6).forEach { h ->
                    h.iconUrl?.let { RemoteImageCache.loadRemote(it, maxDimPx = 128) }
                }
            }
        }
    }

    val lifecycleOwner = LocalLifecycleOwner.current
    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                scope.launch {
                    packRefreshTick++
                    val crash = withContext(Dispatchers.IO) { CrashDetector.checkForNewCrash(context) }
                    if (crash != null) {
                        CrashDetector.launchCrashActivity(context, crash)
                    }
                    val errs = withContext(Dispatchers.IO) { engine.readModLoadErrors() }
                    if (errs.isNotEmpty()) {
                        modLoadErrors = errs
                    }
                    val refreshedAcc = withContext(Dispatchers.IO) { engine.loadAccounts() }
                    val refreshedSkin = withContext(Dispatchers.IO) { engine.hasCustomSkin() }
                    val refreshedSettings = withContext(Dispatchers.IO) { engine.reloadSettingsFromDisk() }
                    RemoteImageCache.configure(context, refreshedSettings.lowRamImageCache)
                    val refreshedTouch = withContext(Dispatchers.IO) { TouchControlsManager.loadGlobalSettings(context) }
                    val refreshedLayouts = withContext(Dispatchers.IO) { TouchControlsManager.listLayouts(context) }
                    val refreshedReady = withContext(Dispatchers.IO) { engine.ensurePreparedFromLocalIfInstalled() }
                    val refreshedSizeMib = if (refreshedReady) {
                        withContext(Dispatchers.IO) { engine.getInstalledSizeMib() }
                    } else {
                        0f
                    }
                    accountsState = refreshedAcc
                    hasCustomSkin = refreshedSkin
                    settings = refreshedSettings
                    globalTouchSettings = refreshedTouch
                    availableControlLayouts = refreshedLayouts
                    versionReady = refreshedReady
                    if (refreshedReady) {
                        installedSizeMib = refreshedSizeMib
                    }
                }
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    val openSafInGoogleFiles: () -> Unit = {
        val authority = "${context.packageName}.documents"
        val rootUri = DocumentsContract.buildRootUri(authority, DiamondStorageProvider.ROOT_ID)
        val docUri = DocumentsContract.buildDocumentUri(authority, DiamondStorageProvider.ROOT_DOC_ID)
        val openedRoot = runCatching {
            val viewRootIntent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(rootUri, "vnd.android.document/root")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            }
            context.startActivity(viewRootIntent)
        }.isSuccess
        if (!openedRoot) {
            val openedDir = runCatching {
                val viewDirIntent = Intent(Intent.ACTION_VIEW).apply {
                    setDataAndType(docUri, DocumentsContract.Document.MIME_TYPE_DIR)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                }
                context.startActivity(viewDirIntent)
            }.isSuccess
            if (!openedDir) {
                runCatching {
                    val treeIntent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                            putExtra(DocumentsContract.EXTRA_INITIAL_URI, docUri)
                        }
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                    }
                    context.startActivity(treeIntent)
                }.onFailure {
                    Toast.makeText(
                        context,
                        "No Files app found to open Diamond storage",
                        Toast.LENGTH_SHORT,
                    ).show()
                }
            }
        }
    }

    var showOfflineAccountDialog by remember { mutableStateOf(false) }
    var showMicrosoftComingSoonDialog by remember { mutableStateOf(false) }

    val dismissWhatsNewDialog: () -> Unit = {
        engine.markBetaChangelogSeen()
        showWhatsNewDialog = false
    }

    val hasBackAction = showCreateNewControlDialog ||
        showOnlineConverterSetupDialog ||
        showControlsConverterDialog ||
        showControlPickerDialog ||
        showDownloadDialog ||
        showOfflineAccountDialog ||
        showMicrosoftComingSoonDialog ||
        showVerifyDialog ||
        showWhatsNewDialog ||
        activeQuickTile != ActiveQuickTile.NONE ||
        selectedTab != 0

    BackHandler(enabled = hasBackAction) {
        if (showCreateNewControlDialog) {
            showCreateNewControlDialog = false
        } else if (showOnlineConverterSetupDialog) {
            showOnlineConverterSetupDialog = false
        } else if (showControlsConverterDialog) {
            showControlsConverterDialog = false
        } else if (showControlPickerDialog) {
            showControlPickerDialog = false
        } else if (showDownloadDialog) {
            showDownloadDialog = false
        } else if (showOfflineAccountDialog) {
            showOfflineAccountDialog = false
        } else if (showMicrosoftComingSoonDialog) {
            showMicrosoftComingSoonDialog = false
        } else if (showVerifyDialog) {
            showVerifyDialog = false
        } else if (showWhatsNewDialog) {
            dismissWhatsNewDialog()
        } else if (activeQuickTile != ActiveQuickTile.NONE) {
            activeQuickTile = ActiveQuickTile.NONE
        } else if (selectedTab != 0) {
            selectedTab = 0
        }
    }

    LaunchedEffect(selectedTab) {
        if (selectedTab == 3) {
            packRefreshTick++
        }
    }

    var lastLoadedPackVersion by remember { mutableStateOf(selectedGameVersion.versionName) }

    LaunchedEffect(selectedGameVersion.versionName, packRefreshTick) {
        val versionChanged = lastLoadedPackVersion != selectedGameVersion.versionName
        if (!versionChanged && packRefreshTick == 0) return@LaunchedEffect
        lastLoadedPackVersion = selectedGameVersion.versionName
        val (m, s, r) = withContext(Dispatchers.IO) {
            if (versionChanged) {
                engine.invalidatePacksCache()
            }
            val loadedMods = engine.listPacks(PackKind.MOD)
            val loadedShaders = engine.listPacks(PackKind.SHADER)
            val loadedPacks = engine.listPacks(PackKind.RESOURCE)
            (loadedMods + loadedShaders + loadedPacks).forEach { item ->
                item.iconPath?.let { RemoteImageCache.loadLocalFile(it, maxDimPx = 128) }
            }
            Triple(loadedMods, loadedShaders, loadedPacks)
        }
        val nextModSettings = withContext(Dispatchers.IO) {
            engine.loadModSettings()
        }
        modsList = m
        shadersList = s
        resourcePacksList = r
        modSettings = nextModSettings
    }

    var importTargetKind by remember { mutableStateOf(PackKind.MOD) }
    var postImportModAlert by remember { mutableStateOf<Pair<String, DmodValidationReport>?>(null) }
    var pendingMigrationMod by remember { mutableStateOf<Triple<java.io.File, String, String>?>(null) }
    val documentPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenMultipleDocuments(),
    ) { uris ->
        if (uris.isNotEmpty()) {
            scope.launch(Dispatchers.IO) {
                var flaggedImport: Pair<String, DmodValidationReport>? = null
                uris.forEach { uri ->
                    val res = engine.importPackFromUri(uri, importTargetKind)
                    if (importTargetKind == PackKind.MOD) {
                        res.onSuccess { importedName ->
                            val modsDir = java.io.File(HorizonEngine.instanceDir(context), PackKind.MOD.folderName)
                            val importedFile = java.io.File(modsDir, importedName)
                            val archiveReport = DmodValidator.validateArchive(importedFile)
                            val resolution = DmodValidator.scanAndResolve(modsDir)
                            val modId = archiveReport.modId
                            val depErrors = resolution.structuredDiagnostics
                                .filter { diag ->
                                    !diag.severity.equals("WARN", ignoreCase = true) &&
                                        (diag.modId.isBlank() ||
                                            diag.modId.equals(modId, ignoreCase = true) ||
                                            diag.message.contains(importedName, ignoreCase = true) ||
                                            (modId.isNotBlank() && diag.message.contains(modId, ignoreCase = true)))
                                }
                                .map { it.message }
                                .ifEmpty {
                                    if (!resolution.ok) {
                                        resolution.diagnostics.filter { msg ->
                                            msg.contains(importedName, ignoreCase = true) ||
                                                (modId.isNotBlank() && msg.contains(modId, ignoreCase = true))
                                        }
                                    } else {
                                        emptyList()
                                    }
                                }
                            val combinedErrors = (archiveReport.errors + depErrors).distinct()
                            val combinedReport = archiveReport.copy(
                                status = when {
                                    combinedErrors.isNotEmpty() -> DmodValidationStatus.ERROR
                                    archiveReport.warnings.isNotEmpty() -> DmodValidationStatus.WARN
                                    else -> DmodValidationStatus.OK
                                },
                                errors = combinedErrors,
                            )
                            val manifestApi = DmodValidator.readManifestApiVersion(importedFile)
                                ?: archiveReport.apiVersion
                            val isOutdatedApi = DmodValidator.isOutdatedApiVersion(manifestApi) ||
                                combinedErrors.any { it.contains("api_version", ignoreCase = true) || it.contains("api version", ignoreCase = true) }
                            val nonApiErrors = combinedErrors.filterNot {
                                it.contains("api_version", ignoreCase = true) || it.contains("api version", ignoreCase = true)
                            }
                            if (isOutdatedApi && nonApiErrors.isEmpty()) {
                                withContext(Dispatchers.Main) {
                                    pendingMigrationMod = Triple(importedFile, importedName, manifestApi)
                                }
                            } else if (combinedReport.status == DmodValidationStatus.ERROR) {
                                runCatching { importedFile.delete() }
                                flaggedImport = importedName to combinedReport
                            } else if (combinedReport.status != DmodValidationStatus.OK) {
                                flaggedImport = importedName to combinedReport
                            }
                        }.onFailure { err ->
                            flaggedImport = (uri.lastPathSegment ?: "mod.dmod") to DmodValidationReport(
                                status = DmodValidationStatus.ERROR,
                                errors = listOf("Import failed: ${err.message ?: err.javaClass.simpleName}"),
                            )
                        }
                    }
                }
                engine.invalidatePacksCache()
                withContext(Dispatchers.Main) {
                    packRefreshTick++
                    if (flaggedImport != null) {
                        postImportModAlert = flaggedImport
                    }
                }
            }
        }
    }

    val driverZipPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val res = withContext(Dispatchers.IO) { engine.importCustomDriverZip(uri) }
                res.onSuccess { importedName ->
                    val list = withContext(Dispatchers.IO) { engine.listCustomDrivers() }
                    customDrivers = list
                    val updated = settings.copy(customDriverName = importedName)
                    settings = updated
                    withContext(Dispatchers.IO) { engine.saveSettings(updated) }
                }
            }
        }
    }

    val skinPngPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val res = withContext(Dispatchers.IO) { engine.importCustomSkinPng(uri) }
                if (res.isSuccess) {
                    hasCustomSkin = true
                }
            }
        }
    }

    var pendingExportLayoutName by remember { mutableStateOf(TouchControlsManager.DEFAULT_LAYOUT_NAME) }
    val controlImportPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val res = withContext(Dispatchers.IO) {
                    TouchControlsManager.importLayoutFromUri(context, uri)
                }
                res.onSuccess { importedName ->
                    val layouts = withContext(Dispatchers.IO) { TouchControlsManager.listLayouts(context) }
                    val refreshedTouch = withContext(Dispatchers.IO) { TouchControlsManager.loadGlobalSettings(context) }
                    availableControlLayouts = layouts
                    globalTouchSettings = refreshedTouch
                    Toast.makeText(context, "Imported controls: $importedName", Toast.LENGTH_SHORT).show()
                }.onFailure { err ->
                    Toast.makeText(
                        context,
                        err.message ?: "Failed to import controls JSON",
                        Toast.LENGTH_LONG,
                    ).show()
                }
            }
        }
    }

    val controlExportPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/json"),
    ) { uri ->
        if (uri != null) {
            val targetName = pendingExportLayoutName
            scope.launch {
                val res = withContext(Dispatchers.IO) {
                    TouchControlsManager.exportLayoutToUri(context, targetName, uri)
                }
                res.onSuccess {
                    Toast.makeText(context, "Exported $targetName (.json)", Toast.LENGTH_SHORT).show()
                }.onFailure { err ->
                    Toast.makeText(
                        context,
                        err.message ?: "Failed to export controls JSON",
                        Toast.LENGTH_LONG,
                    ).show()
                }
            }
        }
    }

    val updateSettings: (HorizonSettings) -> Unit = remember(engine) {
        { updated ->
            settings = updated
            engine.saveSettings(updated)
        }
    }

    val updateModSetting: (String, Boolean) -> Unit = remember(engine) {
        { key, enabled ->
            modSettings = engine.saveModSetting(key, enabled)
        }
    }

    val startSetup: () -> Unit = {
        launchError = null
        showDownloadDialog = true
        setupProgress = SetupProgress(
            active = true,
            versionId = selectedGameVersion.versionName,
            stageTitle = "Starting Mojang ${selectedGameVersion.versionName} download...",
        )
        engine.startDownloadAndSetup(scope, selectedGameVersion.versionName) { prog ->
            setupProgress = prog
            if (prog.isFinished) {
                scope.launch {
                    val prepared = withContext(Dispatchers.IO) { engine.isVersionPrepared() }
                    versionReady = prepared
                    installedSizeMib = withContext(Dispatchers.IO) { if (prepared) engine.getInstalledSizeMib() else 0f }
                    auditReport = withContext(Dispatchers.IO) { engine.auditInstallationGraded() }
                }
            }
        }
    }

    val onPlayClick: () -> Unit = {
        launchError = null
        if (!versionReady) {
            startSetup()
        } else if (activeAccount == null) {
            selectedTab = 2
            showOfflineAccountDialog = true
        } else {
            scope.launch {
                launchingGameStage = "Verifying installed .dmod packages..."
                val preLaunchErrors = withContext(Dispatchers.IO) {
                    val modsDir = java.io.File(HorizonEngine.instanceDir(context), PackKind.MOD.folderName)
                    val enabledMods = modsDir.listFiles { f ->
                        f.isFile && f.name.endsWith(".dmod", ignoreCase = true)
                    }?.toList().orEmpty()
                    if (enabledMods.isEmpty()) {
                        emptyList()
                    } else {
                        val issues = mutableListOf<Pair<String, String>>()
                        val res = DmodValidator.scanAndResolve(modsDir)
                        if (!res.ok) {
                            res.structuredDiagnostics
                                .filter { !it.severity.equals("WARN", ignoreCase = true) }
                                .forEach { diag ->
                                    issues.add((diag.modId.ifBlank { "Mod Dependency" }) to diag.message)
                                }
                            if (issues.isEmpty()) {
                                res.diagnostics.forEach { msg ->
                                    issues.add("Mod Verification" to msg)
                                }
                            }
                        }
                        enabledMods.forEach { modFile ->
                            val rep = DmodValidator.validateArchive(modFile)
                            if (rep.status == DmodValidationStatus.ERROR) {
                                val label = rep.modId.ifBlank { modFile.name }
                                rep.errors.forEach { errMsg ->
                                    if (issues.none { it.first == label && it.second == errMsg }) {
                                        issues.add(label to errMsg)
                                    }
                                }
                            }
                        }
                        issues
                    }
                }
                if (preLaunchErrors.isNotEmpty()) {
                    launchingGameStage = null
                    modLoadErrors = preLaunchErrors
                    return@launch
                }
                launchingGameStage = "Syncing configs, mods & touch layout..."
                delay(40)
                launchingGameStage = "Launching Horizon Rust MC ${selectedGameVersion.versionName}..."
                val result = withContext(Dispatchers.IO) {
                    HorizonNativeBridge.setGameVersion(selectedGameVersion.protocolId)
                    engine.saveSettings(settings)
                    engine.launchHorizonClient()
                }
                launchingGameStage = null
                if (!result.launched) {
                    launchError = result.errorMessage
                }
            }
        }
    }

    val configuration = LocalConfiguration.current
    val isLandscape = configuration.orientation == Configuration.ORIENTATION_LANDSCAPE

    DiamondLauncherTheme(
        dynamicColor = settings.dynamicColor,
        amoledDark = settings.amoledDark,
        accentColorName = settings.accentColorName,
        themeMode = settings.themeMode,
        customAccentHex = settings.customAccentHex,
        expressiveMotion = settings.expressiveMotion,
        highContrastBorders = settings.highContrastBorders,
    ) {
        if (!introLoaded || needsOptimization) {
            val introScale = remember { Animatable(0.88f) }
            val introScaleSpec = MaterialTheme.motionScheme.defaultSpatialSpec<Float>()
            val animatedOptProgress by animateFloatAsState(
                targetValue = optimizationProgress,
                animationSpec = MaterialTheme.motionScheme.defaultEffectsSpec(),
                label = "opt_progress",
            )
            LaunchedEffect(Unit) {
                introScale.animateTo(
                    targetValue = 1f,
                    animationSpec = introScaleSpec,
                )
            }
            Surface(
                modifier = Modifier.fillMaxSize(),
                color = GothicPitchBlack,
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(horizontal = 28.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(14.dp),
                        modifier = Modifier.graphicsLayer {
                            scaleX = introScale.value
                            scaleY = introScale.value
                        },
                    ) {
                        AppLauncherIconBadge(size = 82.dp)
                        GothicCursiveBrandTitle(
                            text = "Diamond Launcher",
                            fontSize = 34.sp,
                        )
                        Surface(
                            shape = RoundedCornerShape(50),
                            color = MaterialTheme.colorScheme.secondaryContainer,
                        ) {
                            Text(
                                text = "One-time setup for update • Fast boot enabled",
                                modifier = Modifier.padding(horizontal = 12.dp, vertical = 5.dp),
                                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                color = MaterialTheme.colorScheme.onSecondaryContainer,
                            )
                        }
                        Text(
                            text = optimizationStep,
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                        )
                        LinearProgressIndicator(
                            progress = { animatedOptProgress },
                            modifier = Modifier
                                .width(220.dp)
                                .height(6.dp)
                                .clip(RoundedCornerShape(50)),
                        )
                    }
                }
            }
            return@DiamondLauncherTheme
        }
        val editingLayout = activeEditorLayout
        if (editingLayout != null) {
            TouchControlEditorScreen(
                initialLayout = editingLayout,
                onSavedLayout = { saved ->
                    scope.launch(Dispatchers.IO) {
                        val layouts = TouchControlsManager.listLayouts(context)
                        withContext(Dispatchers.Main) {
                            availableControlLayouts = layouts
                            globalTouchSettings = globalTouchSettings.copy(activeLayoutName = saved.name)
                            TouchControlsManager.saveGlobalSettings(context, globalTouchSettings)
                        }
                    }
                },
                onExitEditor = {
                    scope.launch(Dispatchers.IO) {
                        val layouts = TouchControlsManager.listLayouts(context)
                        withContext(Dispatchers.Main) {
                            availableControlLayouts = layouts
                            activeEditorLayout = null
                        }
                    }
                },
            )
            return@DiamondLauncherTheme
        }

        val baseDensity = LocalDensity.current
        BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
            val isCompactWidth = maxWidth < 380.dp
            val isVeryCompactWidth = maxWidth < 340.dp
            val maxAllowedFontScale = when {
                isVeryCompactWidth -> 0.92f
                isCompactWidth -> 1.0f
                else -> 1.12f
            }
            val clampedFontScale = baseDensity.fontScale.coerceIn(0.85f, maxAllowedFontScale)
            val adaptiveDensity = remember(baseDensity, clampedFontScale) {
                Density(density = baseDensity.density, fontScale = clampedFontScale)
            }
            val adaptiveHorizontalPadding = when {
                isVeryCompactWidth -> 10.dp
                isCompactWidth -> 12.dp
                else -> 16.dp
            }
            val adaptiveLandscapePadding = if (maxWidth < 700.dp) 12.dp else 20.dp
            val adaptiveHeaderSpacer = if (isCompactWidth) 8.dp else 12.dp

            CompositionLocalProvider(LocalDensity provides adaptiveDensity) {
        Surface(
            modifier = Modifier.fillMaxSize(),
            color = GothicPitchBlack,
        ) {
            if (isLandscape) {
                Row(
                    modifier = Modifier
                        .fillMaxSize()
                        .windowInsetsPadding(WindowInsets.systemBars),
                ) {
                    LandscapeNavigationRail(
                        selectedTab = selectedTab,
                        onSelectTab = {
                            if (it != 4) activeSettingsCategory = null
                            selectedTab = it
                        },
                    )

                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .padding(horizontal = adaptiveLandscapePadding, vertical = 10.dp),
                    ) {
                        HeaderBar(
                            selectedVersionName = selectedGameVersion.versionName,
                            onOpenCrashInspector = {
                                scope.launch {
                                    val report = withContext(Dispatchers.IO) { CrashDetector.loadLatestLogAndLogcat(context) }
                                    CrashDetector.launchCrashActivity(context, report)
                                }
                            },
                            compact = true,
                        )

                        Spacer(modifier = Modifier.height(8.dp))

                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .fillMaxWidth(),
                        ) {
                            TabContentHost(
                                engine = engine,
                                selectedTab = selectedTab,
                                isLandscape = true,
                                versionReady = versionReady,
                                onVersionReadyChanged = { versionReady = it },
                                installedSizeMib = installedSizeMib,
                                activeAccount = activeAccount,
                                accounts = accounts,
                                gpuInfo = engine.gpuInfo,
                                rendererLabel = engine.rendererLabelForApi(settings.graphicsApi),
                                settings = settings,
                                onUpdateSettings = updateSettings,
                                activeQuickTile = activeQuickTile,
                                onToggleQuickTile = { tile ->
                                    activeQuickTile = if (activeQuickTile == tile) ActiveQuickTile.NONE else tile
                                },
                                launchError = launchError,
                                onDismissLaunchError = { launchError = null },
                                onStartDownloadSetup = startSetup,
                                onPlayClick = onPlayClick,
                                mods = modsList,
                                shaders = shadersList,
                                resourcePacks = resourcePacksList,
                                onTogglePack = { item, enabled ->
                                    when (item.kind) {
                                        PackKind.MOD -> modsList = modsList.map { if (it.id == item.id) it.copy(enabled = enabled) else it }
                                        PackKind.SHADER -> shadersList = shadersList.map { it.copy(enabled = if (it.id == item.id) enabled else false) }
                                        PackKind.RESOURCE -> resourcePacksList = resourcePacksList.map { if (it.id == item.id) it.copy(enabled = enabled) else it }
                                    }
                                    scope.launch(Dispatchers.IO) {
                                        engine.setPackEnabled(item, enabled)
                                        engine.invalidatePacksCache()
                                    }
                                },
                                onDeletePack = { item ->
                                    when (item.kind) {
                                        PackKind.MOD -> modsList = modsList.filterNot { it.id == item.id }
                                        PackKind.SHADER -> shadersList = shadersList.filterNot { it.id == item.id }
                                        PackKind.RESOURCE -> resourcePacksList = resourcePacksList.filterNot { it.id == item.id }
                                    }
                                    scope.launch(Dispatchers.IO) {
                                        engine.deletePack(item)
                                        engine.invalidatePacksCache()
                                    }
                                },
                                onImportPack = { kind ->
                                    importTargetKind = kind
                                    documentPicker.launch(arrayOf(arrayOf("*", "*").joinToString("/")))
                                },
                                onOpenCreateOfflineAccount = { showOfflineAccountDialog = true },
                                onOpenMicrosoftComingSoon = { ProfileManagerActivity.launch(context, startMsaLogin = true) },
                                onSelectAccount = { uuid ->
                                    engine.selectAccount(uuid)
                                    accountsState = engine.loadAccounts()
                                },
                                onUpdateSkinModel = { uuid, model ->
                                    engine.updateAccountSkinModel(uuid, model)
                                    accountsState = engine.loadAccounts()
                                },
                                onRemoveAccount = { uuid ->
                                    accountsState = engine.removeAccount(uuid)
                                },
                                activeSettingsCategory = activeSettingsCategory,
                                onSelectSettingsCategory = { activeSettingsCategory = it },
                                auditGrade = auditReport.grade,
                                smartMemory = smartMemory,
                                globalTouchSettings = globalTouchSettings,
                                availableControlLayouts = availableControlLayouts,
                                onUpdateTouchSettings = { updated ->
                                    globalTouchSettings = updated
                                    scope.launch(Dispatchers.IO) {
                                        TouchControlsManager.saveGlobalSettings(context, updated)
                                    }
                                },
                                onOpenControlEditorDialog = {
                                    scope.launch(Dispatchers.IO) {
                                        val layouts = TouchControlsManager.listLayouts(context)
                                        withContext(Dispatchers.Main) {
                                            availableControlLayouts = layouts
                                            showControlPickerDialog = true
                                        }
                                    }
                                },
                                onOpenVerifyDialog = {
                                    scope.launch {
                                        auditReport = withContext(Dispatchers.IO) { engine.auditInstallationGraded() }
                                        showVerifyDialog = true
                                    }
                                },
                                onOpenWhatsNewDialog = { showWhatsNewDialog = true },
                                modSettings = modSettings,
                                onUpdateModSetting = updateModSetting,
                                onOpenSafFiles = openSafInGoogleFiles,
                                onOpenCrashInspector = {
                                    scope.launch {
                                    val report = withContext(Dispatchers.IO) { CrashDetector.loadLatestLogAndLogcat(context) }
                                    CrashDetector.launchCrashActivity(context, report)
                                }
                                },
                                preloadedShaders = preloadedShaders,
                                onRefreshPacks = { packRefreshTick++ },
                                onForceRefreshPacks = {
                                    scope.launch {
                                        withContext(Dispatchers.IO) { engine.invalidatePacksCache() }
                                        packRefreshTick++
                                    }
                                },
                                onOpenDiagnostics = {
                                    scope.launch {
                                        diagnosticsReportText = withContext(Dispatchers.IO) {
                                            engine.buildFullDiagnosticsReport()
                                        }
                                        showDiagnosticsDialog = true
                                    }
                                },
                                onJumpToSettingsCategory = { cat ->
                                    activeSettingsCategory = cat
                                    selectedTab = 4
                                },
                customDrivers = customDrivers,
                hasCustomSkin = hasCustomSkin,
                onImportDriverZip = { driverZipPicker.launch(arrayOf("application/zip", "application/octet-stream", "*" + "/" + "*")) },
                onDeleteDriver = { drvName ->
                    scope.launch {
                        withContext(Dispatchers.IO) { engine.deleteCustomDriver(drvName) }
                        val list = withContext(Dispatchers.IO) { engine.listCustomDrivers() }
                        customDrivers = list
                        if (settings.customDriverName == drvName) {
                            updateSettings(settings.copy(customDriverName = "System Default"))
                        }
                    }
                },
                onImportSkinPng = { skinPngPicker.launch(arrayOf("image/png", "image/" + "*")) },
                            )
                        }
                    }
                }
            } else {
                Scaffold(
                    containerColor = GothicPitchBlack,
                    contentWindowInsets = WindowInsets.systemBars,
                    bottomBar = {
                        PortraitNavigationBar(
                            selectedTab = selectedTab,
                            onSelectTab = {
                                if (it != 4) activeSettingsCategory = null
                                selectedTab = it
                            },
                        )
                    },
                ) { innerPadding ->
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(innerPadding)
                            .padding(horizontal = adaptiveHorizontalPadding),
                    ) {
                        Spacer(modifier = Modifier.height(if (isCompactWidth) 6.dp else 8.dp))

                        HeaderBar(
                            selectedVersionName = selectedGameVersion.versionName,
                            onOpenCrashInspector = {
                                scope.launch {
                                    val report = withContext(Dispatchers.IO) { CrashDetector.loadLatestLogAndLogcat(context) }
                                    CrashDetector.launchCrashActivity(context, report)
                                }
                            },
                            compact = isCompactWidth,
                        )

                        Spacer(modifier = Modifier.height(adaptiveHeaderSpacer))

                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .fillMaxWidth(),
                        ) {
                            TabContentHost(
                                engine = engine,
                                selectedTab = selectedTab,
                                isLandscape = false,
                                versionReady = versionReady,
                                onVersionReadyChanged = { versionReady = it },
                                installedSizeMib = installedSizeMib,
                                activeAccount = activeAccount,
                                accounts = accounts,
                                gpuInfo = engine.gpuInfo,
                                rendererLabel = engine.rendererLabelForApi(settings.graphicsApi),
                                settings = settings,
                                onUpdateSettings = updateSettings,
                                activeQuickTile = activeQuickTile,
                                onToggleQuickTile = { tile ->
                                    activeQuickTile = if (activeQuickTile == tile) ActiveQuickTile.NONE else tile
                                },
                                launchError = launchError,
                                onDismissLaunchError = { launchError = null },
                                onStartDownloadSetup = startSetup,
                                onPlayClick = onPlayClick,
                                mods = modsList,
                                shaders = shadersList,
                                resourcePacks = resourcePacksList,
                                onTogglePack = { item, enabled ->
                                    when (item.kind) {
                                        PackKind.MOD -> modsList = modsList.map { if (it.id == item.id) it.copy(enabled = enabled) else it }
                                        PackKind.SHADER -> shadersList = shadersList.map { it.copy(enabled = if (it.id == item.id) enabled else false) }
                                        PackKind.RESOURCE -> resourcePacksList = resourcePacksList.map { if (it.id == item.id) it.copy(enabled = enabled) else it }
                                    }
                                    scope.launch(Dispatchers.IO) {
                                        engine.setPackEnabled(item, enabled)
                                        engine.invalidatePacksCache()
                                    }
                                },
                                onDeletePack = { item ->
                                    when (item.kind) {
                                        PackKind.MOD -> modsList = modsList.filterNot { it.id == item.id }
                                        PackKind.SHADER -> shadersList = shadersList.filterNot { it.id == item.id }
                                        PackKind.RESOURCE -> resourcePacksList = resourcePacksList.filterNot { it.id == item.id }
                                    }
                                    scope.launch(Dispatchers.IO) {
                                        engine.deletePack(item)
                                        engine.invalidatePacksCache()
                                    }
                                },
                                onImportPack = { kind ->
                                    importTargetKind = kind
                                    documentPicker.launch(arrayOf(arrayOf("*", "*").joinToString("/")))
                                },
                                onOpenCreateOfflineAccount = { showOfflineAccountDialog = true },
                                onOpenMicrosoftComingSoon = { ProfileManagerActivity.launch(context, startMsaLogin = true) },
                                onSelectAccount = { uuid ->
                                    engine.selectAccount(uuid)
                                    accountsState = engine.loadAccounts()
                                },
                                onUpdateSkinModel = { uuid, model ->
                                    engine.updateAccountSkinModel(uuid, model)
                                    accountsState = engine.loadAccounts()
                                },
                                onRemoveAccount = { uuid ->
                                    accountsState = engine.removeAccount(uuid)
                                },
                                activeSettingsCategory = activeSettingsCategory,
                                onSelectSettingsCategory = { activeSettingsCategory = it },
                                auditGrade = auditReport.grade,
                                smartMemory = smartMemory,
                                globalTouchSettings = globalTouchSettings,
                                availableControlLayouts = availableControlLayouts,
                                onUpdateTouchSettings = { updated ->
                                    globalTouchSettings = updated
                                    scope.launch(Dispatchers.IO) {
                                        TouchControlsManager.saveGlobalSettings(context, updated)
                                    }
                                },
                                onOpenControlEditorDialog = {
                                    scope.launch(Dispatchers.IO) {
                                        val layouts = TouchControlsManager.listLayouts(context)
                                        withContext(Dispatchers.Main) {
                                            availableControlLayouts = layouts
                                            showControlPickerDialog = true
                                        }
                                    }
                                },
                                onOpenVerifyDialog = {
                                    scope.launch {
                                        auditReport = withContext(Dispatchers.IO) { engine.auditInstallationGraded() }
                                        showVerifyDialog = true
                                    }
                                },
                                onOpenWhatsNewDialog = { showWhatsNewDialog = true },
                                modSettings = modSettings,
                                onUpdateModSetting = updateModSetting,
                                onOpenSafFiles = openSafInGoogleFiles,
                                onOpenCrashInspector = {
                                    scope.launch {
                                    val report = withContext(Dispatchers.IO) { CrashDetector.loadLatestLogAndLogcat(context) }
                                    CrashDetector.launchCrashActivity(context, report)
                                }
                                },
                                preloadedShaders = preloadedShaders,
                                onRefreshPacks = { packRefreshTick++ },
                                onForceRefreshPacks = {
                                    scope.launch {
                                        withContext(Dispatchers.IO) { engine.invalidatePacksCache() }
                                        packRefreshTick++
                                    }
                                },
                                onOpenDiagnostics = {
                                    scope.launch {
                                        diagnosticsReportText = withContext(Dispatchers.IO) {
                                            engine.buildFullDiagnosticsReport()
                                        }
                                        showDiagnosticsDialog = true
                                    }
                                },
                                onJumpToSettingsCategory = { cat ->
                                    activeSettingsCategory = cat
                                    selectedTab = 4
                                },
                customDrivers = customDrivers,
                hasCustomSkin = hasCustomSkin,
                onImportDriverZip = { driverZipPicker.launch(arrayOf("application/zip", "application/octet-stream", "*" + "/" + "*")) },
                onDeleteDriver = { drvName ->
                    scope.launch {
                        withContext(Dispatchers.IO) { engine.deleteCustomDriver(drvName) }
                        val list = withContext(Dispatchers.IO) { engine.listCustomDrivers() }
                        customDrivers = list
                        if (settings.customDriverName == drvName) {
                            updateSettings(settings.copy(customDriverName = "System Default"))
                        }
                    }
                },
                onImportSkinPng = { skinPngPicker.launch(arrayOf("image/png", "image/" + "*")) },
                            )
                        }
                    }
                }
            }

            if (showDownloadDialog) {
                HorizonDownloadSetupDialog(
                    progress = setupProgress,
                    onCancel = {
                        engine.cancelDownload()
                        showDownloadDialog = false
                    },
                    onCloseFinished = {
                        showDownloadDialog = false
                    },
                    onCreateAccountOnProfileTab = {
                        showDownloadDialog = false
                        selectedTab = 2
                        if (activeAccount == null) {
                            showOfflineAccountDialog = true
                        }
                    },
                )
            }

            if (showOfflineAccountDialog) {
                CreateOfflineAccountDialog(
                    engine = engine,
                    onDismiss = { showOfflineAccountDialog = false },
                    onSaveAccount = { username, skinModel ->
                        val res = engine.createOfflineAccount(username, skinModel)
                        if (res.isSuccess) {
                            accountsState = engine.loadAccounts()
                            showOfflineAccountDialog = false
                        }
                    },
                )
            }

            if (showMicrosoftComingSoonDialog) {
                AlertDialog(
                    onDismissRequest = { showMicrosoftComingSoonDialog = false },
                    icon = {
                        Icon(
                            imageVector = Icons.Rounded.Lock,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                        )
                    },
                    title = {
                        Text(
                            text = "Microsoft Account Login",
                            fontWeight = FontWeight.Bold,
                        )
                    },
                    text = {
                        Text(
                            text = "Microsoft OAuth login is coming soon. Create an Offline Account right now to generate a valid Java UUID v3 and play immediately.",
                            style = MaterialTheme.typography.bodyMedium,
                            color = GothicMutedSilver,
                        )
                    },
                    confirmButton = {
                        Button(
                            onClick = {
                                showMicrosoftComingSoonDialog = false
                                showOfflineAccountDialog = true
                            },
                        ) {
                            Text("Create Offline Account")
                        }
                    },
                    dismissButton = {
                        TextButton(onClick = { showMicrosoftComingSoonDialog = false }) {
                            Text("Close")
                        }
                    },
                )
            }

            if (showVerifyDialog) {
                VerifyAuditDialog(
                    report = auditReport,
                    onDismiss = {
                    showVerifyDialog = false
                    scope.launch {
                        val prepared = withContext(Dispatchers.IO) { engine.isVersionPrepared() }
                        versionReady = prepared
                        if (prepared) {
                            installedSizeMib = withContext(Dispatchers.IO) { engine.getInstalledSizeMib() }
                        }
                        auditReport = withContext(Dispatchers.IO) { engine.auditInstallationGraded() }
                    }
                },
                    onRunSetupAgain = {
                        showVerifyDialog = false
                        startSetup()
                    },
                )
            }

            val activeLaunchStage = launchingGameStage
        if (activeLaunchStage != null) {
            Dialog(
                onDismissRequest = {},
                properties = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false),
            ) {
                Surface(
                    shape = RoundedCornerShape(24.dp),
                    color = GothicSurface,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(24.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        AppLauncherIconBadge(size = 64.dp)
                        Text(
                            text = "Starting Minecraft ${selectedGameVersion.versionName}",
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.ExtraBold),
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        Text(
                            text = activeLaunchStage,
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                        )
                        LinearProgressIndicator(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(6.dp)
                                .clip(RoundedCornerShape(50)),
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
                        ) {
                            Surface(
                                shape = RoundedCornerShape(50),
                                color = MaterialTheme.colorScheme.secondaryContainer,
                            ) {
                                Text(
                                    text = if (settings.graphicsApi == "opengl") "OpenGL ES" else "Vulkan",
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                                )
                            }
                            Surface(
                                shape = RoundedCornerShape(50),
                                color = MaterialTheme.colorScheme.secondaryContainer,
                            ) {
                                Text(
                                    text = "${settings.memoryMb} MB RAM",
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                                )
                            }
                            Surface(
                                shape = RoundedCornerShape(50),
                                color = MaterialTheme.colorScheme.secondaryContainer,
                            ) {
                                Text(
                                    text = "${modsList.count { it.enabled }} Mods",
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                                )
                            }
                        }
                    }
                }
            }
        }

        if (modLoadErrors.isNotEmpty()) {
            AlertDialog(
                onDismissRequest = {
                    engine.clearModLoadErrors()
                    modLoadErrors = emptyList()
                },
                icon = {
                    Icon(
                        imageVector = Icons.Rounded.ErrorOutline,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.error,
                    )
                },
                title = {
                    Text(
                        text = if (modLoadErrors.size == 1) "Mod Failed to Load" else "${modLoadErrors.size} Mods Failed to Load",
                        fontWeight = FontWeight.Bold,
                    )
                },
                text = {
                    Column(
                        modifier = Modifier.verticalScroll(rememberScrollState()),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(
                            text = "The following .dmod file(s) failed during the last game launch:",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                        )
                        modLoadErrors.forEach { (modId, reason) ->
                            Surface(
                                shape = RoundedCornerShape(14.dp),
                                color = MaterialTheme.colorScheme.errorContainer,
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Column(
                                    modifier = Modifier.padding(12.dp),
                                    verticalArrangement = Arrangement.spacedBy(3.dp),
                                ) {
                                    Text(
                                        text = modId,
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.onErrorContainer,
                                    )
                                    Text(
                                        text = reason,
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MaterialTheme.colorScheme.onErrorContainer.copy(alpha = 0.88f),
                                    )
                                }
                            }
                        }
                    }
                },
                confirmButton = {
                    Button(
                        onClick = {
                            engine.clearModLoadErrors()
                            modLoadErrors = emptyList()
                        },
                    ) {
                        Text("Got it")
                    }
                },
            )
        }

        postImportModAlert?.let { (modTitle, report) ->
            DmodValidationDialog(
                modTitle = modTitle,
                report = report,
                onDismiss = { postImportModAlert = null },
            )
        }

        pendingMigrationMod?.let { (modFile, modTitle, apiVer) ->
            OutdatedModMigrationDialog(
                modFile = modFile,
                modDisplayName = modTitle,
                detectedApiVersion = apiVer,
                onMigrated = {
                    pendingMigrationMod = null
                    engine.invalidatePacksCache()
                    packRefreshTick++
                },
                onDismiss = { pendingMigrationMod = null },
            )
        }

        availableUpdateRelease?.let { releaseInfo ->
            DiamondUpdateDialog(
                release = releaseInfo,
                onDismiss = { availableUpdateRelease = null },
            )
        }

        if (showWhatsNewDialog) {
            val installedVersion = remember { UpdateManager.getCurrentVersionName(context) }
            var releaseInfo by remember { mutableStateOf<UpdateReleaseInfo?>(null) }
            var loadingRelease by remember { mutableStateOf(true) }
            var releaseError by remember { mutableStateOf<String?>(null) }
            var reloadNonce by remember { mutableStateOf(0) }

            LaunchedEffect(reloadNonce) {
                loadingRelease = true
                releaseError = null
                val res = UpdateManager.fetchReleaseForCurrentVersion(
                    context = context,
                    forceRefresh = reloadNonce > 0,
                )
                res.onSuccess { info ->
                    releaseInfo = info
                    loadingRelease = false
                }.onFailure { err ->
                    releaseError = err.message ?: "Unable to fetch release notes from GitHub."
                    loadingRelease = false
                }
            }

            Dialog(
                onDismissRequest = dismissWhatsNewDialog,
                properties = DialogProperties(usePlatformDefaultWidth = false),
            ) {
                Surface(
                    modifier = Modifier
                        .fillMaxWidth(0.94f)
                        .heightIn(max = 680.dp),
                    shape = HeroCardShape,
                    color = GothicObsidian,
                    border = BorderStroke(1.dp, GothicBorder),
                    tonalElevation = 6.dp,
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(20.dp),
                        verticalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Surface(
                                modifier = Modifier.size(46.dp),
                                shape = SquircleShape,
                                color = MaterialTheme.colorScheme.primaryContainer,
                            ) {
                                Box(contentAlignment = Alignment.Center) {
                                    Icon(
                                        imageVector = Icons.Rounded.NewReleases,
                                        contentDescription = null,
                                        tint = MaterialTheme.colorScheme.onPrimaryContainer,
                                    )
                                }
                            }
                            Column(modifier = Modifier.weight(1f)) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Surface(
                                        shape = RoundedCornerShape(50),
                                        color = MaterialTheme.colorScheme.secondaryContainer,
                                    ) {
                                        Text(
                                            text = releaseInfo?.tagName?.ifBlank { "v$installedVersion" } ?: "v$installedVersion",
                                            modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp),
                                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                            color = MaterialTheme.colorScheme.onSecondaryContainer,
                                        )
                                    }
                                    val pubDate = releaseInfo?.publishedAt?.take(10).orEmpty()
                                    if (pubDate.isNotBlank()) {
                                        Text(
                                            text = pubDate,
                                            style = MaterialTheme.typography.labelSmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                }
                                Spacer(modifier = Modifier.height(4.dp))
                                Text(
                                    text = releaseInfo?.releaseTitle?.ifBlank { "Release Notes" } ?: "Release Notes",
                                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.ExtraBold),
                                    color = MaterialTheme.colorScheme.onSurface,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }

                        Column(
                            modifier = Modifier
                                .weight(1f, fill = false)
                                .verticalScroll(rememberScrollState()),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            when {
                                loadingRelease -> {
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(vertical = 24.dp),
                                        horizontalArrangement = Arrangement.Center,
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        CircularProgressIndicator(
                                            modifier = Modifier.size(20.dp),
                                            strokeWidth = 2.dp,
                                        )
                                        Spacer(modifier = Modifier.width(12.dp))
                                        Text(
                                            text = "Syncing release notes from GitHub…",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                }
                                releaseError != null -> {
                                    Surface(
                                        modifier = Modifier.fillMaxWidth(),
                                        shape = SquircleShape,
                                        color = GothicSurface,
                                        border = BorderStroke(1.dp, GothicBorder),
                                    ) {
                                        Column(
                                            modifier = Modifier.padding(14.dp),
                                            verticalArrangement = Arrangement.spacedBy(8.dp),
                                        ) {
                                            Text(
                                                text = releaseError ?: "Failed to load release notes.",
                                                style = MaterialTheme.typography.bodySmall,
                                                color = GothicMutedSilver,
                                            )
                                            FilledTonalButton(
                                                onClick = { reloadNonce++ },
                                                shape = SquircleShape,
                                            ) {
                                                Text("Retry", fontWeight = FontWeight.Bold)
                                            }
                                        }
                                    }
                                }
                                else -> {
                                    val bodyMd = releaseInfo?.changelogMarkdown.orEmpty()
                                    if (bodyMd.isBlank()) {
                                        Text(
                                            text = "No release notes were provided for ${releaseInfo?.tagName ?: "v$installedVersion"}.",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = GothicMutedSilver,
                                        )
                                    } else {
                                        Surface(
                                            modifier = Modifier.fillMaxWidth(),
                                            shape = SquircleShape,
                                            color = GothicSurface,
                                            border = BorderStroke(1.dp, GothicBorder),
                                        ) {
                                            Column(
                                                modifier = Modifier
                                                    .fillMaxWidth()
                                                    .padding(14.dp),
                                                verticalArrangement = Arrangement.spacedBy(6.dp),
                                            ) {
                                                MarkdownChangelogView(markdown = bodyMd)
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            val ghUrl = releaseInfo?.htmlUrl.orEmpty()
                            if (ghUrl.isNotBlank()) {
                                OutlinedButton(
                                    onClick = {
                                        runCatching {
                                            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(ghUrl)))
                                        }
                                    },
                                    modifier = Modifier.weight(1f),
                                    shape = SquircleShape,
                                ) {
                                    Text("GitHub", fontWeight = FontWeight.Bold)
                                }
                            }
                            Button(
                                onClick = dismissWhatsNewDialog,
                                modifier = Modifier.weight(1f),
                                shape = SquircleShape,
                            ) {
                                Text("Close", fontWeight = FontWeight.Bold)
                            }
                        }
                    }
                }
            }
        }

            if (showDiagnosticsDialog) {
                val clipMgr = context.getSystemService(android.content.Context.CLIPBOARD_SERVICE) as? android.content.ClipboardManager
                var copiedDiag by remember { mutableStateOf(false) }
                AlertDialog(
                    onDismissRequest = { showDiagnosticsDialog = false },
                    icon = {
                        Icon(
                            imageVector = Icons.Rounded.Speed,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                        )
                    },
                    title = {
                        Text(
                            text = "Performance & System Diagnostics",
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                        )
                    },
                    text = {
                        Surface(
                            shape = RoundedCornerShape(16.dp),
                            color = GothicSurfaceElevated,
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(min = 200.dp, max = 360.dp),
                        ) {
                            Column(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .verticalScroll(rememberScrollState())
                                    .padding(12.dp),
                            ) {
                                Text(
                                    text = diagnosticsReportText.ifBlank { "Collecting report..." },
                                    fontFamily = FontFamily.Monospace,
                                    fontSize = 10.5.sp,
                                    color = MaterialTheme.colorScheme.onSurface,
                                )
                            }
                        }
                    },
                    confirmButton = {
                        Button(
                            onClick = {
                                clipMgr?.setPrimaryClip(
                                    android.content.ClipData.newPlainText("Diamond Diagnostics", diagnosticsReportText),
                                )
                                copiedDiag = true
                            },
                        ) {
                            Text(if (copiedDiag) "Copied!" else "Copy Full Report")
                        }
                    },
                    dismissButton = {
                        TextButton(onClick = { showDiagnosticsDialog = false }) {
                            Text("Close")
                        }
                    },
                )
            }

            if (showControlPickerDialog) {
                ControlPresetPickerBottomSheet(
                    availableLayouts = availableControlLayouts,
                    activeLayoutName = globalTouchSettings.activeLayoutName,
                    onDismiss = { showControlPickerDialog = false },
                    onSelectForEdit = { layout ->
                        showControlPickerDialog = false
                        activeEditorLayout = layout
                    },
                    onSetActive = { layout ->
                        val updated = globalTouchSettings.copy(activeLayoutName = layout.name)
                        globalTouchSettings = updated
                        TouchControlsManager.saveGlobalSettings(context, updated)
                        Toast.makeText(context, "Active controls: ${layout.name}", Toast.LENGTH_SHORT).show()
                    },
                    onCreateNew = {
                        showControlPickerDialog = false
                        showCreateNewControlDialog = true
                    },
                    onImportJson = {
                        controlImportPicker.launch(arrayOf("application/json", "application/zip", "text/plain", "*" + "/" + "*"))
                    },
                    onExportJson = { layoutName ->
                        pendingExportLayoutName = layoutName
                        val safeFile = layoutName.trim().replace(Regex("[^A-Za-z0-9._ -]"), "_").ifBlank { "controls" }
                        controlExportPicker.launch("$safeFile.json")
                    },
                    onOpenConverter = {
                        showControlPickerDialog = false
                        if (!TouchControlsConverter.isOnlineSetupDone(context)) {
                            showOnlineConverterSetupDialog = true
                        } else {
                            showControlsConverterDialog = true
                        }
                    },
                )
            }

            if (showOnlineConverterSetupDialog) {
                OnlineConverterSetupDialog(
                    context = context,
                    onDismiss = { showOnlineConverterSetupDialog = false },
                    onComplete = {
                        showOnlineConverterSetupDialog = false
                        showControlsConverterDialog = true
                    },
                )
            }

            kbmDialogPayload?.let { payload ->
                HardwareConnectedLauncherDialog(
                    title = payload.title,
                    subtitle = payload.subtitle,
                    hasKeyboard = payload.hasKeyboard,
                    hasMouse = payload.hasMouse,
                    onDismiss = { kbmDialogPayload = null },
                    onOpenControlsSettings = {
                        kbmDialogPayload = null
                        selectedTab = 4
                        activeSettingsCategory = SettingsCategory.CONTROLS
                    },
                )
            }

            calibratingGamepad?.let { gp ->
                ControllerCalibrationDialog(
                    context = context,
                    gamepad = gp,
                    onCompleted = {
                        calibratingGamepad = null
                        Toast.makeText(context, "Controller calibrated: ${gp.name}", Toast.LENGTH_SHORT).show()
                    },
                    onSkipped = {
                        calibratingGamepad = null
                        Toast.makeText(context, "Calibration skipped — available anytime in Settings > Controls", Toast.LENGTH_SHORT).show()
                    },
                )
            }

            if (showControlsConverterDialog) {
                ControlsConverterDialog(
                    context = context,
                    onDismiss = { showControlsConverterDialog = false },
                    onOpenOnlineSetup = {
                        showControlsConverterDialog = false
                        showOnlineConverterSetupDialog = true
                    },
                    onConverted = { savedLayout, openInEditor ->
                        showControlsConverterDialog = false
                        availableControlLayouts = TouchControlsManager.listLayouts(context)
                        globalTouchSettings = TouchControlsManager.loadGlobalSettings(context)
                        if (openInEditor) {
                            activeEditorLayout = savedLayout
                        }
                    },
                )
            }

            if (showCreateNewControlDialog) {
                var newLayoutName by remember { mutableStateOf("") }
                var newLayoutAuthor by remember { mutableStateOf(TouchControlsManager.DEFAULT_AUTHOR) }
                var createErr by remember { mutableStateOf<String?>(null) }

                AlertDialog(
                    onDismissRequest = { showCreateNewControlDialog = false },
                    title = {
                        Text(
                            text = "Create New Controls",
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                        )
                    },
                    text = {
                        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            OutlinedTextField(
                                value = newLayoutName,
                                onValueChange = {
                                    newLayoutName = it
                                    createErr = null
                                },
                                label = { Text("Unique Control Name") },
                                singleLine = true,
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(14.dp),
                            )
                            OutlinedTextField(
                                value = newLayoutAuthor,
                                onValueChange = { newLayoutAuthor = it },
                                label = { Text("Author") },
                                singleLine = true,
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(14.dp),
                            )
                            createErr?.let {
                                Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                            }
                        }
                    },
                    confirmButton = {
                        Button(
                            onClick = {
                                val base = TouchControlsManager.buildDefaultLayout().copy(
                                    name = newLayoutName.trim(),
                                    author = newLayoutAuthor.trim().ifBlank { TouchControlsManager.DEFAULT_AUTHOR },
                                    isDefault = false,
                                )
                                scope.launch(Dispatchers.IO) {
                                    TouchControlsManager.saveCustomLayout(
                                        context = context,
                                        layout = base,
                                        allowOverwriteExistingCustom = false,
                                    ).onSuccess { created ->
                                        val layouts = TouchControlsManager.listLayouts(context)
                                        withContext(Dispatchers.Main) {
                                            availableControlLayouts = layouts
                                            globalTouchSettings = globalTouchSettings.copy(activeLayoutName = created.name)
                                            TouchControlsManager.saveGlobalSettings(context, globalTouchSettings)
                                            showCreateNewControlDialog = false
                                            activeEditorLayout = created
                                        }
                                    }.onFailure { err ->
                                        withContext(Dispatchers.Main) {
                                            createErr = err.message
                                        }
                                    }
                                }
                            },
                        ) {
                            Text("Create & Open Editor")
                        }
                    },
                    dismissButton = {
                        TextButton(onClick = { showCreateNewControlDialog = false }) {
                            Text("Cancel")
                        }
                    },
                )
            }
        }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun MaterialWavyProgressBar(
    progress: Float,
    modifier: Modifier = Modifier,
    activeColor: Color = MaterialTheme.colorScheme.primary,
    trackColor: Color = GothicSurfaceElevated,
    strokeWidth: Dp = 6.dp,
    waveAmplitude: Dp = 3.5.dp,
    waveLength: Dp = 26.dp,
) {
    val clamped = progress.coerceIn(0f, 1f)
    val animatedProgress by animateFloatAsState(
        targetValue = clamped,
        animationSpec = MaterialTheme.motionScheme.defaultEffectsSpec(),
        label = "wavy_progress",
    )
    val phase = 0f

    Canvas(
        modifier = modifier
            .fillMaxWidth()
            .height(22.dp),
    ) {
        val widthPx = size.width
        val centerY = size.height / 2f
        val strokePx = strokeWidth.toPx()
        val ampPx = if (animatedProgress in 0.01f..0.99f) waveAmplitude.toPx() else 0f
        val waveLenPx = waveLength.toPx().coerceAtLeast(12f)
        val activeEndPx = widthPx * animatedProgress

        if (activeEndPx < widthPx) {
            val gapPx = strokePx * 1.4f
            val trackStart = (activeEndPx + gapPx).coerceAtMost(widthPx)
            drawLine(
                color = trackColor,
                start = Offset(trackStart, centerY),
                end = Offset(widthPx, centerY),
                strokeWidth = strokePx,
                cap = StrokeCap.Round,
            )
        }

        if (activeEndPx > 2f) {
            val path = Path()
            val stepPx = 4f
            var x = 0f
            var first = true
            while (x <= activeEndPx) {
                val angle = (x / waveLenPx) * (2f * PI.toFloat()) + phase
                val y = centerY + sin(angle) * ampPx
                if (first) {
                    path.moveTo(x, y)
                    first = false
                } else {
                    path.lineTo(x, y)
                }
                x += stepPx
            }
            val finalAngle = (activeEndPx / waveLenPx) * (2f * PI.toFloat()) + phase
            path.lineTo(activeEndPx, centerY + sin(finalAngle) * ampPx)

            drawPath(
                path = path,
                color = activeColor,
                style = Stroke(width = strokePx, cap = StrokeCap.Round),
            )
        }
    }
}

@Composable
private fun HorizonDownloadSetupDialog(
    progress: SetupProgress,
    onCancel: () -> Unit,
    onCloseFinished: () -> Unit,
    onCreateAccountOnProfileTab: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = {
            if (progress.isFinished || progress.error != null) {
                onCloseFinished()
            }
        },
        icon = {
            Surface(
                modifier = Modifier.size(48.dp),
                shape = CircleShape,
                color = if (progress.isFinished) {
                    MaterialTheme.colorScheme.primaryContainer
                } else {
                    MaterialTheme.colorScheme.secondaryContainer
                },
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = if (progress.isFinished) {
                            Icons.Rounded.CheckCircle
                        } else {
                            Icons.Rounded.CloudDownload
                        },
                        contentDescription = null,
                        tint = if (progress.isFinished) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.onSecondaryContainer
                        },
                        modifier = Modifier.size(26.dp),
                    )
                }
            }
        },
        title = {
            Text(
                text = if (progress.isFinished) {
                    "Minecraft ${progress.versionId} Ready"
                } else {
                    "Setting Up Minecraft ${progress.versionId}"
                },
                style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                textAlign = TextAlign.Center,
            )
        },
        text = {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                if (progress.error != null) {
                    Surface(
                        color = MaterialTheme.colorScheme.errorContainer,
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Text(
                            text = progress.error,
                            modifier = Modifier.padding(12.dp),
                            color = MaterialTheme.colorScheme.onErrorContainer,
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                } else if (progress.isFinished) {
                    Text(
                        text = "Downloaded and verified full Minecraft ${progress.versionId} (${progress.totalFiles} files) and converted assets via Horizon prepare.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = GothicMutedSilver,
                    )

                    Surface(
                        color = GothicSurface,
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(
                                    text = "Total Downloaded",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = GothicMutedSilver,
                                )
                                Text(
                                    text = String.format(
                                        Locale.US,
                                        "%.1f / %.1f MiB",
                                        progress.downloadedMib,
                                        progress.totalMib,
                                    ),
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                    color = MaterialTheme.colorScheme.primary,
                                )
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(
                                    text = "Storage Write",
                                    style = MaterialTheme.typography.labelMedium,
                                    color = GothicMutedSilver,
                                )
                                Text(
                                    text = String.format(Locale.US, "%.1f MiB/s", progress.storageSpeedMibPerSec),
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.SemiBold),
                                )
                            }
                        }
                    }

                    Text(
                        text = "Create an Offline Account on the Profile tab so Minecraft can read your session, or close.",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                } else {
                    Text(
                        text = progress.stageTitle,
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                        color = MaterialTheme.colorScheme.onSurface,
                    )

                    MaterialWavyProgressBar(
                        progress = progress.progressFraction,
                        modifier = Modifier.fillMaxWidth(),
                    )

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = String.format(
                                Locale.US,
                                "%.1f / %.1f MiB",
                                progress.downloadedMib,
                                progress.totalMib,
                            ),
                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                            color = MaterialTheme.colorScheme.primary,
                        )
                        Text(
                            text = "${(progress.progressFraction * 100).roundToInt()}% (${progress.completedFiles}/${progress.totalFiles})",
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                            color = GothicMutedSilver,
                        )
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Surface(
                            modifier = Modifier.weight(1f),
                            color = GothicSurface,
                            shape = RoundedCornerShape(14.dp),
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Wifi,
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.size(16.dp),
                                )
                                Spacer(modifier = Modifier.width(6.dp))
                                Column {
                                    Text(
                                        text = "Internet",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                    )
                                    Text(
                                        text = String.format(Locale.US, "%.1f MiB/s", progress.internetSpeedMibPerSec),
                                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                                    )
                                }
                            }
                        }

                        Surface(
                            modifier = Modifier.weight(1f),
                            color = GothicSurface,
                            shape = RoundedCornerShape(14.dp),
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Storage,
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.tertiary,
                                    modifier = Modifier.size(16.dp),
                                )
                                Spacer(modifier = Modifier.width(6.dp))
                                Column {
                                    Text(
                                        text = "Storage",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                    )
                                    Text(
                                        text = String.format(Locale.US, "%.1f MiB/s", progress.storageSpeedMibPerSec),
                                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                                    )
                                }
                            }
                        }
                    }

                    if (progress.currentFile.isNotBlank()) {
                        Text(
                            text = progress.currentFile,
                            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                            color = GothicMutedSilver,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        },
        confirmButton = {
            if (progress.isFinished) {
                Button(onClick = onCreateAccountOnProfileTab) {
                    Icon(
                        imageVector = Icons.Rounded.PersonAdd,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Create Account on Profile Tab")
                }
            }
        },
        dismissButton = {
            if (progress.isFinished || progress.error != null) {
                OutlinedButton(onClick = onCloseFinished) {
                    Text("Close")
                }
            } else if (progress.progressFraction < 0.95f) {
                TextButton(onClick = onCancel) {
                    Text("Cancel")
                }
            }
        },
    )
}

@Composable
private fun CreateOfflineAccountDialog(
    engine: HorizonEngine,
    onDismiss: () -> Unit,
    onSaveAccount: (String, String) -> Unit,
) {
    var username by remember { mutableStateOf("") }
    var selectedSkinModel by remember { mutableStateOf("Classic (Steve)") }
    val validationError = remember(username) {
        if (username.isEmpty()) null else engine.validateJavaUsername(username)
    }
    val isValid = username.isNotBlank() && validationError == null
    val previewUuid = remember(username, isValid) {
        if (isValid) engine.generateOfflineJavaUuid(username.trim()).second else "—"
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        icon = {
            Surface(
                modifier = Modifier.size(46.dp),
                shape = CircleShape,
                color = MaterialTheme.colorScheme.primaryContainer,
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = Icons.Rounded.PersonAdd,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                    )
                }
            }
        },
        title = {
            Text(
                text = "Create Offline Account",
                style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
            )
        },
        text = {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Surface(
                    color = GothicSurface,
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Column(
                        modifier = Modifier.padding(12.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Text(
                            text = "Minecraft: Java Edition Username Rules",
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                            color = MaterialTheme.colorScheme.primary,
                        )
                        Text(
                            text = "• 3 to 16 characters\n• Only A–Z, a–z, 0–9, and _\n• No spaces or special symbols",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                        )
                    }
                }

                OutlinedTextField(
                    value = username,
                    onValueChange = { if (it.length <= 20) username = it },
                    label = { Text("Java Edition Username") },
                    placeholder = { Text("e.g. GoyDevv") },
                    singleLine = true,
                    isError = validationError != null,
                    supportingText = {
                        if (validationError != null) {
                            Text(
                                text = validationError,
                                color = MaterialTheme.colorScheme.error,
                            )
                        } else if (isValid) {
                            Text(
                                text = "UUID v3: $previewUuid",
                                color = MaterialTheme.colorScheme.primary,
                            )
                        } else {
                            Text("Saved to accounts.json & sessions/session-offline.json")
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(16.dp),
                )

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    listOf("Classic (Steve)", "Slim (Alex)").forEach { model ->
                        FilterChip(
                            selected = selectedSkinModel == model,
                            onClick = { selectedSkinModel = model },
                            label = { Text(model) },
                            leadingIcon = if (selectedSkinModel == model) {
                                {
                                    Icon(
                                        imageVector = Icons.Rounded.Check,
                                        contentDescription = null,
                                        modifier = Modifier.size(16.dp),
                                    )
                                }
                            } else {
                                null
                            },
                        )
                    }
                }
            }
        },
        confirmButton = {
            Button(
                onClick = { onSaveAccount(username.trim(), selectedSkinModel) },
                enabled = isValid,
            ) {
                Icon(
                    imageVector = Icons.Rounded.Check,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text("Save Account")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("Cancel")
            }
        },
    )
}

@Composable
private fun HeaderBar(
    selectedVersionName: String,
    onOpenCrashInspector: () -> Unit,
    compact: Boolean,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Row(
            modifier = Modifier.weight(1f),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AppLauncherIconBadge(size = if (compact) 40.dp else 46.dp)

            Spacer(modifier = Modifier.width(if (compact) 10.dp else 12.dp))

            Column(modifier = Modifier.weight(1f)) {
                GothicCursiveBrandTitle(
                    text = "Diamond Launcher",
                    fontSize = if (compact) 23.sp else 29.sp,
                )
                Text(
                    text = "Horizon Rust • MC $selectedVersionName • API 1.0.1.00",
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                    color = GothicMutedSilver,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        Spacer(modifier = Modifier.width(8.dp))

        FilledTonalIconButton(
            onClick = onOpenCrashInspector,
            modifier = Modifier.size(if (compact) 38.dp else 40.dp),
            colors = IconButtonDefaults.filledTonalIconButtonColors(
                containerColor = GothicSurface,
                contentColor = GothicMutedSilver,
            ),
        ) {
            Icon(
                imageVector = Icons.Rounded.BugReport,
                contentDescription = "Crash & Logcat Inspector",
                modifier = Modifier.size(20.dp),
            )
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun TabContentHost(
    engine: HorizonEngine,
    selectedTab: Int,
    isLandscape: Boolean,
    versionReady: Boolean,
    onVersionReadyChanged: (Boolean) -> Unit,
    installedSizeMib: Float,
    activeAccount: HorizonAccount?,
    accounts: List<HorizonAccount>,
    gpuInfo: DeviceGpuInfo,
    rendererLabel: String,
    settings: HorizonSettings,
    onUpdateSettings: (HorizonSettings) -> Unit,
    activeQuickTile: ActiveQuickTile,
    onToggleQuickTile: (ActiveQuickTile) -> Unit,
    launchError: String?,
    onDismissLaunchError: () -> Unit,
    onStartDownloadSetup: () -> Unit,
    onPlayClick: () -> Unit,
    mods: List<ManagedPackItem>,
    shaders: List<ManagedPackItem>,
    resourcePacks: List<ManagedPackItem>,
    onTogglePack: (ManagedPackItem, Boolean) -> Unit,
    onDeletePack: (ManagedPackItem) -> Unit,
    onImportPack: (PackKind) -> Unit,
    onOpenCreateOfflineAccount: () -> Unit,
    onOpenMicrosoftComingSoon: () -> Unit,
    onSelectAccount: (String) -> Unit,
    onUpdateSkinModel: (String, String) -> Unit,
    onRemoveAccount: (String) -> Unit,
    activeSettingsCategory: SettingsCategory?,
    onSelectSettingsCategory: (SettingsCategory?) -> Unit,
    auditGrade: String,
    smartMemory: HorizonEngine.Companion.SmartMemoryProfile,
    globalTouchSettings: GlobalTouchSettings,
    availableControlLayouts: List<TouchControlLayout>,
    onUpdateTouchSettings: (GlobalTouchSettings) -> Unit,
    onOpenControlEditorDialog: () -> Unit,
    onOpenVerifyDialog: () -> Unit,
    onOpenWhatsNewDialog: () -> Unit,
    modSettings: Map<String, Boolean>,
    onUpdateModSetting: (String, Boolean) -> Unit,
    onOpenSafFiles: () -> Unit,
    onOpenCrashInspector: () -> Unit,
    preloadedShaders: List<ModrinthProjectHit>,
    onRefreshPacks: () -> Unit,
    onForceRefreshPacks: () -> Unit,
    onOpenDiagnostics: () -> Unit,
    onJumpToSettingsCategory: (SettingsCategory) -> Unit,
    customDrivers: List<String>,
    hasCustomSkin: Boolean,
    onImportDriverZip: () -> Unit,
    onDeleteDriver: (String) -> Unit,
    onImportSkinPng: () -> Unit,
    onUpdateFound: (UpdateReleaseInfo) -> Unit = {},
) {
    val context = LocalContext.current
    val tabFadeSpec = MaterialTheme.motionScheme.fastEffectsSpec<Float>()
    val tabScaleSpec = MaterialTheme.motionScheme.fastSpatialSpec<Float>()
    AnimatedContent(
        targetState = selectedTab,
        modifier = Modifier.fillMaxSize(),
        transitionSpec = {
            (fadeIn(animationSpec = tabFadeSpec) +
                scaleIn(
                    initialScale = 0.975f,
                    animationSpec = tabScaleSpec,
                )) togetherWith fadeOut(animationSpec = tabFadeSpec)
        },
        label = "tab_expressive_transition",
    ) { tab ->
        when (tab) {
            0 -> HomeTabContent(
                isLandscape = isLandscape,
                versionReady = versionReady,
                installedSizeMib = installedSizeMib,
                auditGrade = auditGrade,
                smartMemory = smartMemory,
                globalTouchSettings = globalTouchSettings,
                activeAccount = activeAccount,
                hasCustomSkin = hasCustomSkin,
                modsCount = mods.count { it.enabled },
                activeShaderLabel = if (settings.builtinShaderEnabled) "googleF shader" else (shaders.firstOrNull { it.enabled }?.title ?: "None"),
                rendererLabel = rendererLabel,
                settings = settings,
                launchError = launchError,
                onDismissLaunchError = onDismissLaunchError,
                onStartDownloadSetup = onStartDownloadSetup,
                onOpenVerifyDialog = onOpenVerifyDialog,
                onOpenWhatsNewDialog = onOpenWhatsNewDialog,
                onOpenControlEditorDialog = onOpenControlEditorDialog,
                onOpenDiagnostics = onOpenDiagnostics,
                onJumpToSettingsCategory = onJumpToSettingsCategory,
                onPlayClick = onPlayClick,
                onOpenProfileTab = { ProfileManagerActivity.launch(context, startMsaLogin = false) },
            )

            1 -> VersionsAndProfilesTabContent(
                versionReady = versionReady,
                installedSizeMib = installedSizeMib,
                auditGrade = auditGrade,
                rendererLabel = rendererLabel,
                settings = settings,
                smartMemory = smartMemory,
                modsCount = mods.count { it.enabled },
                onSelectGameVersion = { version ->
                    engine.selectGameVersion(version)
                    engine.invalidatePacksCache()
                    onUpdateSettings(settings.copy(selectedProtocolId = version.protocolId))
                    onVersionReadyChanged(engine.ensurePreparedFromLocalIfInstalled(version.versionName))
                    onRefreshPacks()
                },
                onPlayClick = onPlayClick,
                onReverifyGameFiles = onOpenVerifyDialog,
            )

            2 -> DiscoverBrowserTabContent(
                engine = engine,
                preloadedShaders = preloadedShaders,
                installedPackKeys = remember(shaders, resourcePacks) {
                    (shaders + resourcePacks).map { it.title.lowercase(Locale.US) }.toSet()
                },
                onRefreshPacks = onRefreshPacks,
                onImportDmod = { onImportPack(PackKind.MOD) },
                onImportShader = { onImportPack(PackKind.SHADER) },
                onImportResourcePack = { onImportPack(PackKind.RESOURCE) },
            )

            3 -> ManagerTabContent(
                engine = engine,
                mods = mods,
                shaders = shaders,
                resourcePacks = resourcePacks,
                settings = settings,
                onUpdateSettings = onUpdateSettings,
                modSettings = modSettings,
                onUpdateModSetting = onUpdateModSetting,
                onTogglePack = onTogglePack,
                onDeletePack = onDeletePack,
                onImportPack = onImportPack,
                onOpenSafFiles = onOpenSafFiles,
                onForceRefreshPacks = onForceRefreshPacks,
            )

            4 -> SettingsTabContent(
                activeAccount = activeAccount,
                accounts = accounts,
                modsCount = mods.count { it.enabled },
                activeShader = if (settings.builtinShaderEnabled) "googleF shader" else (shaders.firstOrNull { it.enabled }?.title ?: "None"),
                onOpenCreateOfflineAccount = onOpenCreateOfflineAccount,
                onOpenMicrosoftComingSoon = onOpenMicrosoftComingSoon,
                onSelectAccount = onSelectAccount,
                onUpdateSkinModel = onUpdateSkinModel,
                onRemoveAccount = onRemoveAccount,
                activeCategory = activeSettingsCategory,
                onSelectCategory = onSelectSettingsCategory,
                gpuInfo = gpuInfo,
                settings = settings,
                onUpdateSettings = onUpdateSettings,
                smartMemory = smartMemory,
                globalTouchSettings = globalTouchSettings,
                availableControlLayouts = availableControlLayouts,
                onUpdateTouchSettings = onUpdateTouchSettings,
                onOpenControlEditorDialog = onOpenControlEditorDialog,
                onOpenVerifyDialog = onOpenVerifyDialog,
                onOpenWhatsNewDialog = onOpenWhatsNewDialog,
                onOpenSafFiles = onOpenSafFiles,
                onOpenCrashInspector = onOpenCrashInspector,
                onOpenDiagnostics = onOpenDiagnostics,
                onReverifyGameFiles = onStartDownloadSetup,
                customDrivers = customDrivers,
                hasCustomSkin = hasCustomSkin,
                onImportDriverZip = onImportDriverZip,
                onDeleteDriver = onDeleteDriver,
                onImportSkinPng = onImportSkinPng,
            )
        }
    }
}

@Composable
private fun HomeTabContent(
    isLandscape: Boolean,
    versionReady: Boolean,
    installedSizeMib: Float,
    auditGrade: String,
    smartMemory: HorizonEngine.Companion.SmartMemoryProfile,
    globalTouchSettings: GlobalTouchSettings,
    activeAccount: HorizonAccount?,
    hasCustomSkin: Boolean,
    modsCount: Int,
    activeShaderLabel: String,
    rendererLabel: String,
    settings: HorizonSettings,
    launchError: String?,
    onDismissLaunchError: () -> Unit,
    onStartDownloadSetup: () -> Unit,
    onOpenVerifyDialog: () -> Unit,
    onOpenWhatsNewDialog: () -> Unit,
    onOpenControlEditorDialog: () -> Unit,
    onOpenDiagnostics: () -> Unit,
    onJumpToSettingsCategory: (SettingsCategory) -> Unit,
    onPlayClick: () -> Unit,
    onOpenProfileTab: () -> Unit,
) {
    val selectedVersion = remember(settings.selectedProtocolId) {
        DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
    }
    val cleanShaderLabel = remember(activeShaderLabel) {
        activeShaderLabel
            .removeSuffix(".zip")
            .removeSuffix(".ZIP")
            .trim()
            .ifBlank { "None" }
    }
    val hasActiveShader = !cleanShaderLabel.equals("None", ignoreCase = true)

    if (isLandscape) {
        Row(
            modifier = Modifier.fillMaxSize(),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Column(
                modifier = Modifier
                    .weight(0.52f)
                    .fillMaxHeight()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                MinecraftHeroCard(
                    selectedVersion = selectedVersion,
                    monochromeIcons = settings.monochromeIcons,
                    versionReady = versionReady,
                    installedSizeMib = installedSizeMib,
                    auditGrade = auditGrade,
                    rendererLabel = rendererLabel,
                    fpsLabel = if (settings.targetFps <= 0) "Uncapped" else "${settings.targetFps} FPS",
                    ramLabel = "${settings.memoryMb} MB",
                    abiLabel = if (smartMemory.is32Bit) "32-bit" else "64-bit",
                    onStartDownloadSetup = onStartDownloadSetup,
                    onOpenVerifyDialog = onOpenVerifyDialog,
                    onPlayClick = onPlayClick,
                )
                if (launchError != null) {
                    Surface(
                        color = MaterialTheme.colorScheme.errorContainer,
                        shape = TileCardShape,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier.padding(12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(Icons.Rounded.ErrorOutline, contentDescription = null, tint = MaterialTheme.colorScheme.onErrorContainer)
                            Spacer(modifier = Modifier.width(8.dp))
                            Text(launchError, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onErrorContainer, modifier = Modifier.weight(1f))
                            TextButton(onClick = onDismissLaunchError) { Text("OK") }
                        }
                    }
                }
            }
            Column(
                modifier = Modifier
                    .weight(0.48f)
                    .fillMaxHeight()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Surface(
                    shape = TileCardShape,
                    color = GothicSurface,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Row(
                            modifier = Modifier
                                .weight(1f)
                                .clip(RoundedCornerShape(12.dp))
                                .clickable(onClick = onOpenProfileTab)
                                .padding(vertical = 2.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            MinecraftHeadAvatar(
                                account = activeAccount,
                                size = 36.dp,
                            )
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = activeAccount?.name ?: "Add Account",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = if (activeAccount?.userType == "msa") "Microsoft • 3D Studio" else "Offline • 3D Studio",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothicMutedSilver,
                                    maxLines = 1,
                                )
                            }
                        }
                        FilledTonalButton(
                            onClick = onOpenControlEditorDialog,
                            shape = RoundedCornerShape(12.dp),
                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 6.dp),
                        ) {
                            Icon(Icons.Rounded.Gamepad, contentDescription = null, modifier = Modifier.size(15.dp))
                            Spacer(modifier = Modifier.width(5.dp))
                            Text(globalTouchSettings.activeLayoutName, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Surface(
                        onClick = { onJumpToSettingsCategory(SettingsCategory.GRAPHICS) },
                        shape = TileCardShape,
                        color = MaterialTheme.colorScheme.secondaryContainer,
                        modifier = Modifier.weight(1f),
                    ) {
                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Icon(Icons.Rounded.Tune, contentDescription = null, tint = MaterialTheme.colorScheme.onSecondaryContainer, modifier = Modifier.size(18.dp))
                            Text("Video", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = MaterialTheme.colorScheme.onSecondaryContainer, maxLines = 1)
                            Text(settings.customDriverName, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSecondaryContainer.copy(alpha = 0.78f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    Surface(
                        onClick = { onJumpToSettingsCategory(SettingsCategory.CONTROLS) },
                        shape = TileCardShape,
                        color = GothicSurface,
                        modifier = Modifier.weight(1f),
                    ) {
                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Icon(Icons.Rounded.Gamepad, contentDescription = null, tint = MaterialTheme.colorScheme.primary, modifier = Modifier.size(18.dp))
                            Text("Controls", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), maxLines = 1)
                            Text("${globalTouchSettings.sensitivityPercent}% sens", style = MaterialTheme.typography.labelSmall, color = GothicMutedSilver, maxLines = 1)
                        }
                    }
                    Surface(
                        onClick = onOpenDiagnostics,
                        shape = TileCardShape,
                        color = GothicSurface,
                        modifier = Modifier.weight(1f),
                    ) {
                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Icon(Icons.Rounded.Speed, contentDescription = null, tint = MaterialTheme.colorScheme.tertiary, modifier = Modifier.size(18.dp))
                            Text("Diag", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), maxLines = 1)
                            Text("$modsCount mods", style = MaterialTheme.typography.labelSmall, color = GothicMutedSilver, maxLines = 1)
                        }
                    }
                }
                val updateContext = LocalContext.current
                val updateScope = rememberCoroutineScope()
                var settingsUpdateRelease by remember { mutableStateOf<UpdateReleaseInfo?>(null) }
                var settingsCheckingUpdate by remember { mutableStateOf(false) }
                var settingsUpdateNote by remember { mutableStateOf<String?>(null) }
                settingsUpdateRelease?.let { rel ->
                    DiamondUpdateDialog(
                        release = rel,
                        onDismiss = { settingsUpdateRelease = null },
                    )
                }
                Surface(
                    onClick = {
                        if (!settingsCheckingUpdate) {
                            settingsCheckingUpdate = true
                            settingsUpdateNote = "Checking GitHub releases..."
                            updateScope.launch {
                                when (val res = UpdateManager.checkForUpdates(updateContext)) {
                                    is UpdateCheckResult.UpdateAvailable -> {
                                        settingsUpdateNote = "Update v${res.release.versionName} available (${res.release.selectedAsset?.matchedAbi ?: res.release.devicePrimaryAbi})"
                                        settingsUpdateRelease = res.release
                                    }
                                    is UpdateCheckResult.UpToDate -> {
                                        settingsUpdateNote = "Up to date (v${res.currentVersion})"
                                    }
                                    is UpdateCheckResult.Error -> {
                                        settingsUpdateNote = res.message
                                    }
                                }
                                settingsCheckingUpdate = false
                            }
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    shape = TileCardShape,
                    color = GothicObsidian,
                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Surface(
                            modifier = Modifier.size(42.dp),
                            shape = SquircleShape,
                            color = MaterialTheme.colorScheme.primaryContainer,
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                if (settingsCheckingUpdate) {
                                    CircularProgressIndicator(
                                        modifier = Modifier.size(20.dp),
                                        strokeWidth = 2.dp,
                                    )
                                } else {
                                    Icon(
                                        imageVector = Icons.Rounded.SystemUpdate,
                                        contentDescription = null,
                                        tint = MaterialTheme.colorScheme.primary,
                                    )
                                }
                            }
                        }
                        Spacer(modifier = Modifier.width(14.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "Launcher Updates",
                                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                color = MaterialTheme.colorScheme.onSurface,
                            )
                            Spacer(modifier = Modifier.height(2.dp))
                            Text(
                                text = settingsUpdateNote ?: "v${UpdateManager.getCurrentVersionName(updateContext)} • ${UpdateManager.getSupportedAbis().firstOrNull() ?: "universal"} • Auto SHA-256 verify",
                                style = MaterialTheme.typography.bodySmall,
                                color = GothicMutedSilver,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Spacer(modifier = Modifier.width(4.dp))
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                            contentDescription = null,
                            tint = GothicMutedSilver,
                        )
                    }
                }
                Surface(
                    onClick = onOpenWhatsNewDialog,
                    modifier = Modifier.fillMaxWidth(),
                    shape = TileCardShape,
                    color = GothicObsidian,

                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text("Release Notes • v${UpdateManager.getCurrentVersionName(LocalContext.current)}", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold))
                        Icon(Icons.AutoMirrored.Rounded.KeyboardArrowRight, contentDescription = null, tint = GothicMutedSilver)
                    }
                }
            }
        }
        return
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
        contentPadding = PaddingValues(bottom = 24.dp),
    ) {
        item(key = "home_hero", contentType = "hero") {
            MinecraftHeroCard(
                selectedVersion = selectedVersion,
                monochromeIcons = settings.monochromeIcons,
                versionReady = versionReady,
                installedSizeMib = installedSizeMib,
                auditGrade = auditGrade,
                rendererLabel = rendererLabel,
                fpsLabel = if (settings.targetFps <= 0) "Uncapped" else "${settings.targetFps} FPS",
                ramLabel = "${settings.memoryMb} MB",
                abiLabel = if (smartMemory.is32Bit) "32-bit" else "64-bit",
                onStartDownloadSetup = onStartDownloadSetup,
                onOpenVerifyDialog = onOpenVerifyDialog,
                onPlayClick = onPlayClick,
            )
        }

        if (launchError != null) {
            item(key = "home_error") {
                Surface(
                    color = MaterialTheme.colorScheme.errorContainer,
                    shape = TileCardShape,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier.padding(14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.ErrorOutline,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onErrorContainer,
                        )
                        Spacer(modifier = Modifier.width(10.dp))
                        Text(
                            text = launchError,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onErrorContainer,
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(onClick = onDismissLaunchError) {
                            Text("OK")
                        }
                    }
                }
            }
        }

        item(key = "home_profile_controls_strip") {
            Surface(
                shape = TileCardShape,
                color = GothicSurface,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .clip(RoundedCornerShape(14.dp))
                            .clickable(onClick = onOpenProfileTab)
                            .padding(vertical = 2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        MinecraftHeadAvatar(
                            account = activeAccount,
                            size = 40.dp,
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = activeAccount?.name ?: "Add Account",
                                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = if (activeAccount?.userType == "msa") "${activeAccount.skinModel} • Microsoft" else if (hasCustomSkin) "Custom Skin • Offline" else "${activeAccount?.skinModel ?: "Classic"} • Offline",
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }

                    FilledTonalButton(
                        onClick = onOpenControlEditorDialog,
                        shape = RoundedCornerShape(14.dp),
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Gamepad,
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text(
                            text = globalTouchSettings.activeLayoutName,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                        )
                    }
                }
            }
        }

        item(key = "home_env_summary") {
            Surface(
                shape = TileCardShape,
                color = GothicObsidian,
                border = BorderStroke(1.dp, GothicBorder),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(10.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Surface(
                            shape = RoundedCornerShape(14.dp),
                            color = GothicSurface,
                            border = BorderStroke(1.dp, GothicBorder),
                            modifier = Modifier.weight(1f),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 12.dp, vertical = 11.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = GothicSurfaceElevated,
                                    modifier = Modifier.size(32.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            imageVector = Icons.Rounded.Extension,
                                            contentDescription = null,
                                            tint = GothicSilver,
                                            modifier = Modifier.size(16.dp),
                                        )
                                    }
                                }
                                Column(
                                    modifier = Modifier.weight(1f),
                                    verticalArrangement = Arrangement.spacedBy(1.dp),
                                ) {
                                    Text(
                                        text = "Active Mods",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = if (modsCount == 0) "None" else "$modsCount enabled",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }

                        Surface(
                            shape = RoundedCornerShape(14.dp),
                            color = GothicSurface,
                            border = BorderStroke(1.dp, GothicBorder),
                            modifier = Modifier.weight(1f),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 12.dp, vertical = 11.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = GothicSurfaceElevated,
                                    modifier = Modifier.size(32.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            imageVector = Icons.Rounded.Memory,
                                            contentDescription = null,
                                            tint = GothicSilver,
                                            modifier = Modifier.size(16.dp),
                                        )
                                    }
                                }
                                Column(
                                    modifier = Modifier.weight(1f),
                                    verticalArrangement = Arrangement.spacedBy(1.dp),
                                ) {
                                    Text(
                                        text = if (settings.autoSmartRam) "Smart RAM" else "Manual RAM",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = "${settings.memoryMb} MB",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }
                    }

                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = GothicSurface,
                        border = BorderStroke(1.dp, if (hasActiveShader) GothicBorderHighlight else GothicBorder),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 11.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            Surface(
                                shape = RoundedCornerShape(10.dp),
                                color = if (hasActiveShader) GothicSilver else GothicSurfaceElevated,
                                modifier = Modifier.size(32.dp),
                            ) {
                                Box(contentAlignment = Alignment.Center) {
                                    Icon(
                                        imageVector = Icons.Rounded.AutoAwesome,
                                        contentDescription = null,
                                        tint = if (hasActiveShader) GothicPitchBlack else GothicMutedSilver,
                                        modifier = Modifier.size(16.dp),
                                    )
                                }
                            }
                            Column(
                                modifier = Modifier.weight(1f),
                                verticalArrangement = Arrangement.spacedBy(1.dp),
                            ) {
                                Text(
                                    text = "Shader",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothicMutedSilver,
                                    maxLines = 1,
                                )
                                Text(
                                    text = cleanShaderLabel,
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            Surface(
                                shape = RoundedCornerShape(50),
                                color = if (hasActiveShader) GothicSilver else GothicSurfaceElevated,
                            ) {
                                Text(
                                    text = if (hasActiveShader) "ACTIVE" else "OFF",
                                    modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp),
                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                    color = if (hasActiveShader) GothicPitchBlack else GothicDimSilver,
                                    maxLines = 1,
                                    softWrap = false,
                                )
                            }
                        }
                    }
                }
            }
        }

        item(key = "home_quick_actions") {
            BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
                val useThreeColumns = maxWidth >= 460.dp
                if (useThreeColumns) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Surface(
                            onClick = { onJumpToSettingsCategory(SettingsCategory.GRAPHICS) },
                            shape = TileCardShape,
                            color = GothicSurfaceElevated,
                            border = BorderStroke(1.dp, GothicBorderHighlight),
                            modifier = Modifier.weight(1f),
                        ) {
                            Column(
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = GothicSilver,
                                    modifier = Modifier.size(34.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            imageVector = Icons.Rounded.Tune,
                                            contentDescription = null,
                                            tint = GothicPitchBlack,
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                                Text(
                                    text = "Video & Drivers",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = settings.customDriverName,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothicMutedSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }

                        Surface(
                            onClick = { onJumpToSettingsCategory(SettingsCategory.CONTROLS) },
                            shape = TileCardShape,
                            color = GothicSurface,
                            border = BorderStroke(1.dp, GothicBorder),
                            modifier = Modifier.weight(1f),
                        ) {
                            Column(
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = GothicSurfaceElevated,
                                    modifier = Modifier.size(34.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            imageVector = Icons.Rounded.Gamepad,
                                            contentDescription = null,
                                            tint = GothicSilver,
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                                Text(
                                    text = "Controls",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "${globalTouchSettings.sensitivityPercent}% sensitivity",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothicMutedSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }

                        Surface(
                            onClick = onOpenDiagnostics,
                            shape = TileCardShape,
                            color = GothicSurface,
                            border = BorderStroke(1.dp, GothicBorder),
                            modifier = Modifier.weight(1f),
                        ) {
                            Column(
                                modifier = Modifier.padding(horizontal = 14.dp, vertical = 14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = GothicSurfaceElevated,
                                    modifier = Modifier.size(34.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            imageVector = Icons.Rounded.Speed,
                                            contentDescription = null,
                                            tint = GothicSilver,
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                                Text(
                                    text = "Diagnostics",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "Perf & GPU report",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothicMutedSilver,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                    }
                } else {
                    Column(
                        modifier = Modifier.fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Surface(
                                onClick = { onJumpToSettingsCategory(SettingsCategory.GRAPHICS) },
                                shape = TileCardShape,
                                color = GothicSurfaceElevated,
                                border = BorderStroke(1.dp, GothicBorderHighlight),
                                modifier = Modifier.weight(1f),
                            ) {
                                Column(
                                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 13.dp),
                                    verticalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Surface(
                                        shape = RoundedCornerShape(10.dp),
                                        color = GothicSilver,
                                        modifier = Modifier.size(32.dp),
                                    ) {
                                        Box(contentAlignment = Alignment.Center) {
                                            Icon(
                                                imageVector = Icons.Rounded.Tune,
                                                contentDescription = null,
                                                tint = GothicPitchBlack,
                                                modifier = Modifier.size(17.dp),
                                            )
                                        }
                                    }
                                    Text(
                                        text = "Video & Drivers",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = settings.customDriverName,
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }

                            Surface(
                                onClick = { onJumpToSettingsCategory(SettingsCategory.CONTROLS) },
                                shape = TileCardShape,
                                color = GothicSurface,
                                border = BorderStroke(1.dp, GothicBorder),
                                modifier = Modifier.weight(1f),
                            ) {
                                Column(
                                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 13.dp),
                                    verticalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Surface(
                                        shape = RoundedCornerShape(10.dp),
                                        color = GothicSurfaceElevated,
                                        modifier = Modifier.size(32.dp),
                                    ) {
                                        Box(contentAlignment = Alignment.Center) {
                                            Icon(
                                                imageVector = Icons.Rounded.Gamepad,
                                                contentDescription = null,
                                                tint = GothicSilver,
                                                modifier = Modifier.size(17.dp),
                                            )
                                        }
                                    }
                                    Text(
                                        text = "Controls",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = "${globalTouchSettings.sensitivityPercent}% sensitivity",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }

                        Surface(
                            onClick = onOpenDiagnostics,
                            shape = TileCardShape,
                            color = GothicSurface,
                            border = BorderStroke(1.dp, GothicBorder),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 14.dp, vertical = 12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(10.dp),
                                    color = GothicSurfaceElevated,
                                    modifier = Modifier.size(34.dp),
                                ) {
                                    Box(contentAlignment = Alignment.Center) {
                                        Icon(
                                            imageVector = Icons.Rounded.Speed,
                                            contentDescription = null,
                                            tint = GothicSilver,
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                                Column(
                                    modifier = Modifier.weight(1f),
                                    verticalArrangement = Arrangement.spacedBy(1.dp),
                                ) {
                                    Text(
                                        text = "Diagnostics",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                        maxLines = 1,
                                    )
                                    Text(
                                        text = "GPU, Vulkan & performance report",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                Icon(
                                    imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                                    contentDescription = null,
                                    tint = GothicMutedSilver,
                                )
                            }
                        }
                    }
                }
            }
        }

        item(key = "home_whats_new") {
            Surface(
                onClick = onOpenWhatsNewDialog,
                modifier = Modifier.fillMaxWidth(),
                shape = TileCardShape,
                color = GothicObsidian,

                border = BorderStroke(1.dp, GothicBorder),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.weight(1f),
                    ) {
                        Surface(
                            modifier = Modifier.size(40.dp),
                            shape = SquircleShape,
                            color = MaterialTheme.colorScheme.tertiaryContainer,
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.AutoAwesome,
                                    contentDescription = "What's New",
                                    tint = MaterialTheme.colorScheme.onTertiaryContainer,
                                    modifier = Modifier.size(20.dp),
                                )
                            }
                        }
                        Spacer(modifier = Modifier.width(12.dp))
                        Column {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(
                                    text = "Release Notes",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = MaterialTheme.colorScheme.onSurface,
                                )
                                Surface(
                                    shape = RoundedCornerShape(50),
                                    color = MaterialTheme.colorScheme.secondaryContainer,
                                ) {
                                    Text(
                                        text = "v${UpdateManager.getCurrentVersionName(LocalContext.current)}",
                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
                                        style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.onSecondaryContainer,
                                    )
                                }
                            }
                            Text(
                                text = "Synced with GitHub Release",
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                        contentDescription = null,
                        tint = GothicMutedSilver,
                    )
                }
            }
        }
    }
}

@Composable
private fun MinecraftHeroCard(
    selectedVersion: DiamondGameVersion,
    monochromeIcons: Boolean,
    versionReady: Boolean,
    installedSizeMib: Float,
    auditGrade: String,
    rendererLabel: String,
    fpsLabel: String,
    ramLabel: String,
    abiLabel: String,
    onStartDownloadSetup: () -> Unit,
    onOpenVerifyDialog: () -> Unit,
    onPlayClick: () -> Unit,
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = HeroCardShape,
        color = GothicSurface,
        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 16.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(1f),
                ) {
                    Image(
                        painter = painterResource(id = R.drawable.img_diamond_logo),
                        contentDescription = "Diamond Launcher ${selectedVersion.versionName}",
                        modifier = Modifier.size(54.dp),
                        contentScale = ContentScale.Fit,
                        colorFilter = if (monochromeIcons) ColorFilter.colorMatrix(ColorMatrix().apply { setToSaturation(0f) }) else null,
                    )

                    Spacer(modifier = Modifier.width(12.dp))

                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Diamond Launcher",
                            style = MaterialTheme.typography.titleLarge.copy(
                                fontWeight = FontWeight.Bold,
                            ),
                            color = MaterialTheme.colorScheme.onSurface,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Spacer(modifier = Modifier.height(4.dp))
                        Surface(
                            shape = RoundedCornerShape(50),
                            color = GothicSurfaceElevated,
                            border = BorderStroke(1.dp, GothicBorderHighlight),
                        ) {
                            Text(
                                text = "Java ${selectedVersion.versionName} (Horizon)",
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp),
                                style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                                color = MaterialTheme.colorScheme.primary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }

                Spacer(modifier = Modifier.width(8.dp))

                if (!versionReady) {
                    Button(
                        onClick = onStartDownloadSetup,
                        shape = RoundedCornerShape(50),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.CloudDownload,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text(
                            text = "Download",
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                        )
                    }
                } else {
                    Button(
                        onClick = onPlayClick,
                        modifier = Modifier.height(46.dp),
                        shape = RoundedCornerShape(50),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.PlayArrow,
                            contentDescription = null,
                            modifier = Modifier.size(20.dp),
                        )
                        Spacer(modifier = Modifier.width(4.dp))
                        Text(
                            text = "Play",
                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        )
                    }
                }
            }

            Spacer(modifier = Modifier.height(12.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                listOf(
                    rendererLabel.substringBefore(" ("),
                    fpsLabel,
                    ramLabel,
                    abiLabel,
                ).forEach { badge ->
                    Surface(
                        shape = RoundedCornerShape(10.dp),
                        color = GothicSurfaceElevated,
                    ) {
                        Text(
                            text = badge,
                            modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.SemiBold,
                            color = GothicMutedSilver,
                            maxLines = 1,
                        )
                    }
                }
            }

            Spacer(modifier = Modifier.height(8.dp))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(1f),
                ) {
                    Box(
                        modifier = Modifier
                            .size(8.dp)
                            .clip(CircleShape)
                            .background(
                                if (versionReady) GothicSuccess else MaterialTheme.colorScheme.tertiary,
                            ),
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    val cleanGrade = auditGrade.substringBefore("•").trim().ifBlank { "A+" }
                    val statusLine = if (versionReady) {
                        if (installedSizeMib > 0.5f) {
                            String.format(Locale.US, "Ready • Grade %s • %.0f MiB", cleanGrade, installedSizeMib)
                        } else {
                            "Ready • Grade $cleanGrade"
                        }
                    } else {
                        "Not installed • Tap Download"
                    }
                    Text(
                        text = statusLine,
                        style = MaterialTheme.typography.labelMedium,
                        color = GothicMutedSilver,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                TextButton(onClick = onOpenVerifyDialog) {
                    Icon(
                        imageVector = Icons.Rounded.Verified,
                        contentDescription = null,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(modifier = Modifier.width(4.dp))
                    Text("Verify")
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun QuickSettingTile(
    modifier: Modifier = Modifier,
    icon: ImageVector,
    title: String,
    value: String,
    selected: Boolean = false,
    onClick: () -> Unit,
) {
    val arrowRotation by animateFloatAsState(
        targetValue = if (selected) 180f else 0f,
        animationSpec = MaterialTheme.motionScheme.fastSpatialSpec(),
        label = "tile_arrow",
    )

    Surface(
        onClick = onClick,
        modifier = modifier.height(72.dp),
        shape = TileCardShape,
        color = if (selected) {
            MaterialTheme.colorScheme.secondaryContainer
        } else {
            GothicObsidian
        },
    ) {
        Row(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Surface(
                modifier = Modifier.size(36.dp),
                shape = CircleShape,
                color = if (selected) {
                    MaterialTheme.colorScheme.primary
                } else {
                    GothicSurface
                },
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = icon,
                        contentDescription = title,
                        tint = if (selected) {
                            MaterialTheme.colorScheme.onPrimary
                        } else {
                            MaterialTheme.colorScheme.primary
                        },
                        modifier = Modifier.size(18.dp),
                    )
                }
            }

            Spacer(modifier = Modifier.width(10.dp))

            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                    color = if (selected) {
                        MaterialTheme.colorScheme.onSecondaryContainer
                    } else {
                        MaterialTheme.colorScheme.onSurface
                    },
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(modifier = Modifier.height(2.dp))
                Text(
                    text = value,
                    style = MaterialTheme.typography.bodySmall,
                    color = if (selected) {
                        MaterialTheme.colorScheme.onSecondaryContainer
                    } else {
                        GothicMutedSilver
                    },
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            Icon(
                imageVector = Icons.Rounded.KeyboardArrowDown,
                contentDescription = null,
                tint = GothicMutedSilver,
                modifier = Modifier
                    .size(18.dp)
                    .graphicsLayer { rotationZ = arrowRotation },
            )
        }
    }
}

@Composable
private fun QuickTileSelectorSheet(
    activeTile: ActiveQuickTile,
    activeAccount: HorizonAccount?,
    gpuInfo: DeviceGpuInfo,
    smartMemory: HorizonEngine.Companion.SmartMemoryProfile,
    settings: HorizonSettings,
    onUpdateSettings: (HorizonSettings) -> Unit,
    onCreateOfflineAccount: () -> Unit,
    onDismiss: () -> Unit,
) {
    if (activeTile == ActiveQuickTile.NONE) return

    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = TileCardShape,
        color = GothicSurface,

        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
        ) {
            val title = when (activeTile) {
                ActiveQuickTile.PROFILE -> "Active Account"
                ActiveQuickTile.RENDERER -> "Graphics API"
                ActiveQuickTile.RAM -> "Heap Memory (-Xmx)"
                ActiveQuickTile.FPS -> "Target FPS"
                ActiveQuickTile.NONE -> ""
            }

            Text(
                text = title,
                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                color = MaterialTheme.colorScheme.primary,
            )

            Spacer(modifier = Modifier.height(8.dp))

            when (activeTile) {
                ActiveQuickTile.PROFILE -> {
                    Text(
                        text = activeAccount?.let { "${it.name} (${it.dashedUuid})" }
                            ?: "No offline account created yet.",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                    Spacer(modifier = Modifier.height(8.dp))
                    FilledTonalButton(
                        onClick = {
                            onDismiss()
                            onCreateOfflineAccount()
                        },
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.PersonAdd,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text(if (activeAccount == null) "Create Offline Account" else "Switch / Add Account")
                    }
                }

                ActiveQuickTile.RENDERER -> {
                    val options = buildList {
                        add("auto" to "Auto")
                        if (gpuInfo.vulkanSupported) {
                            add("vulkan" to gpuInfo.vulkanVersionLabel)
                        }
                        add("opengl" to gpuInfo.openGlEsVersionLabel)
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        options.forEach { (apiKey, label) ->
                            val isSelected = settings.graphicsApi == apiKey
                            FilterChip(
                                selected = isSelected,
                                onClick = {
                                    onUpdateSettings(settings.copy(graphicsApi = apiKey))
                                    onDismiss()
                                },
                                label = { Text(label) },
                                leadingIcon = if (isSelected) {
                                    {
                                        Icon(
                                            imageVector = Icons.Rounded.Check,
                                            contentDescription = null,
                                            modifier = Modifier.size(16.dp),
                                        )
                                    }
                                } else {
                                    null
                                },
                            )
                        }
                    }
                }

                ActiveQuickTile.RAM -> {
                    Text(
                        text = "Detected: ${smartMemory.totalDeviceRamMb} MB Total • ${smartMemory.availableRamMb} MB Free • Best: ${smartMemory.recommendedAllocMb} MB",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                    Spacer(modifier = Modifier.height(6.dp))
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        val isSmartSelected = settings.memoryMb == smartMemory.recommendedAllocMb
                        FilterChip(
                            selected = isSmartSelected,
                            onClick = {
                                onUpdateSettings(settings.copy(memoryMb = smartMemory.recommendedAllocMb))
                                onDismiss()
                            },
                            label = { Text("Smart Best (${smartMemory.recommendedAllocMb} MB)") },
                        )
                        val ramOptions = if (smartMemory.totalDeviceRamMb <= 2560) {
                            listOf(384, 512, 768, 1024)
                        } else {
                            listOf(1024, 1536, 2048, 3072, 4096).filter { it <= smartMemory.maxSafeAllocMb }
                        }
                        ramOptions.forEach { mb ->
                            val isSelected = settings.memoryMb == mb
                            FilterChip(
                                selected = isSelected,
                                onClick = {
                                    onUpdateSettings(settings.copy(memoryMb = mb))
                                    onDismiss()
                                },
                                label = { Text("${mb} MB") },
                            )
                        }
                    }
                }

                ActiveQuickTile.FPS -> {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState()),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        listOf(30, 60, 90, 120, 0).forEach { fps ->
                            val isSelected = settings.targetFps == fps
                            FilterChip(
                                selected = isSelected,
                                onClick = {
                                    val nextPresent = if (fps == 0 && settings.presentMode == "immediate") "vsync" else settings.presentMode
                                    onUpdateSettings(settings.copy(targetFps = fps, presentMode = nextPresent))
                                    onDismiss()
                                },
                                label = { Text(if (fps == 0) "Uncapped" else "$fps FPS") },
                            )
                        }
                    }
                }

                ActiveQuickTile.NONE -> Unit
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun ManagerTabContent(
    engine: HorizonEngine,
    mods: List<ManagedPackItem>,
    shaders: List<ManagedPackItem>,
    resourcePacks: List<ManagedPackItem>,
    settings: HorizonSettings,
    onUpdateSettings: (HorizonSettings) -> Unit,
    modSettings: Map<String, Boolean>,
    onUpdateModSetting: (String, Boolean) -> Unit,
    onTogglePack: (ManagedPackItem, Boolean) -> Unit,
    onDeletePack: (ManagedPackItem) -> Unit,
    onImportPack: (PackKind) -> Unit,
    onOpenSafFiles: () -> Unit,
    onForceRefreshPacks: () -> Unit,
) {
    val selectedVersion = remember(settings.selectedProtocolId) {
        DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
    }
    var instanceRevision by remember(selectedVersion.versionName) { mutableIntStateOf(0) }
    val versionInstances = remember(selectedVersion.versionName, instanceRevision) {
        engine.listInstancesForVersion(selectedVersion.versionName)
    }
    val activeInstance = remember(selectedVersion.versionName, instanceRevision, versionInstances) {
        engine.getActiveInstance(selectedVersion.versionName)
    }
    val activeSummary = remember(selectedVersion.versionName, activeInstance.id, instanceRevision, mods.size, shaders.size, resourcePacks.size) {
        engine.countInstanceSummary(selectedVersion.versionName, activeInstance.id)
    }
    var showCreateInstanceDialog by remember { mutableStateOf(false) }
    var renamingInstance by remember { mutableStateOf<VersionInstance?>(null) }
    var duplicatingInstance by remember { mutableStateOf<VersionInstance?>(null) }
    var deletingInstance by remember { mutableStateOf<VersionInstance?>(null) }
    var showInstanceSettingsDialog by remember { mutableStateOf(false) }
    var categoryIndex by remember { mutableIntStateOf(0) }
    var activeModSettingsItem by remember { mutableStateOf<ManagedPackItem?>(null) }
    val managerContext = LocalContext.current
    val managerScope = rememberCoroutineScope()
    var worldsRevision by remember(selectedVersion.versionName, activeInstance.id) { mutableIntStateOf(0) }
    var worlds by remember(selectedVersion.versionName, activeInstance.id) {
        mutableStateOf<List<SavedWorldInfo>>(emptyList())
    }
    var renamingWorld by remember { mutableStateOf<SavedWorldInfo?>(null) }
    var deletingWorld by remember { mutableStateOf<SavedWorldInfo?>(null) }
    LaunchedEffect(selectedVersion.versionName, activeInstance.id, instanceRevision, worldsRevision) {
        worlds = withContext(Dispatchers.IO) {
            engine.listWorldsForActiveInstance(selectedVersion.versionName)
        }
    }
    val worldImportPicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            managerScope.launch {
                val res = withContext(Dispatchers.IO) {
                    engine.importWorldZipToActiveInstance(uri, selectedVersion.versionName)
                }
                res.onSuccess { importedName ->
                    worldsRevision += 1
                    instanceRevision += 1
                    Toast.makeText(
                        managerContext,
                        "Imported world: $importedName",
                        Toast.LENGTH_SHORT,
                    ).show()
                }.onFailure { err ->
                    Toast.makeText(
                        managerContext,
                        err.message ?: "Failed to import world archive",
                        Toast.LENGTH_LONG,
                    ).show()
                }
            }
        }
    }
    val openActiveInstanceSaf: () -> Unit = {
        val targetDir = engine.instanceRootDir(selectedVersion.versionName)
        runCatching { targetDir.mkdirs() }
        val targetDocUri = DiamondStorageProvider.buildDocumentUriForFile(managerContext, targetDir)
        val openedDir = runCatching {
            val viewDirIntent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(targetDocUri, DocumentsContract.Document.MIME_TYPE_DIR)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            }
            managerContext.startActivity(viewDirIntent)
        }.isSuccess
        if (!openedDir) {
            val openedTree = runCatching {
                val treeIntent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                        putExtra(DocumentsContract.EXTRA_INITIAL_URI, targetDocUri)
                    }
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                }
                managerContext.startActivity(treeIntent)
            }.isSuccess
            if (!openedTree) {
                onOpenSafFiles()
            }
        }
    }
    var dynamicModPages by remember(selectedVersion.versionName, activeInstance.id) {
        mutableStateOf<List<com.logosforgestudios.diamond.engine.DmodDynamicPageEntry>>(emptyList())
    }
    LaunchedEffect(selectedVersion.versionName, activeInstance.id, mods.size) {
        val modsDir = java.io.File(HorizonEngine.instanceDir(managerContext, selectedVersion.versionName), PackKind.MOD.folderName)
        dynamicModPages = withContext(Dispatchers.IO) {
            DmodSettingsEngine.listDynamicSettingsPages(modsDir)
        }
    }
    var activeShaderOptionsItem by remember { mutableStateOf<ManagedPackItem?>(null) }
    var showGoogleFSettings by remember { mutableStateOf(false) }
    var inspectingModDiag by remember { mutableStateOf<Pair<String, DmodValidationReport>?>(null) }
    var migratingPackItem by remember { mutableStateOf<Triple<java.io.File, String, String>?>(null) }
    var googleFPresetSummary by remember(selectedVersion.versionName) {
        mutableStateOf(loadGoogleFShaderConfig(engine).preset)
    }

    LaunchedEffect(selectedVersion.versionName) {
        activeModSettingsItem = null
        activeShaderOptionsItem = null
        inspectingModDiag = null
    }
    var showFilterBar by remember { mutableStateOf(false) }
    var searchQuery by remember { mutableStateOf("") }
    var statusFilter by remember { mutableIntStateOf(0) }
    var refreshSpinCount by remember { mutableIntStateOf(0) }
    var isRefreshing by remember { mutableStateOf(false) }

    LaunchedEffect(refreshSpinCount) {
        if (refreshSpinCount > 0) {
            isRefreshing = true
            delay(540L)
            isRefreshing = false
        }
    }

    val refreshRotation by animateFloatAsState(
        targetValue = refreshSpinCount * 360f,
        animationSpec = tween(durationMillis = 540),
        label = "manager_refresh_rotation",
    )
    val refreshIconTint by animateColorAsState(
        targetValue = if (isRefreshing) GothicAmethystGlow else GothicSilver,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "manager_refresh_tint",
    )
    val filterButtonBg by animateColorAsState(
        targetValue = if (showFilterBar || searchQuery.isNotBlank() || statusFilter != 0) GothicSilver else GothicSurface,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "manager_filter_btn_bg",
    )
    val filterButtonFg by animateColorAsState(
        targetValue = if (showFilterBar || searchQuery.isNotBlank() || statusFilter != 0) GothicPitchBlack else GothicSilver,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "manager_filter_btn_fg",
    )

    if (showGoogleFSettings) {
        GoogleFShaderSettingsDialog(
            engine = engine,
            settings = settings,
            onUpdateSettings = onUpdateSettings,
            onSaved = { cfg ->
                googleFPresetSummary = cfg.preset
                showGoogleFSettings = false
            },
            onDismiss = { showGoogleFSettings = false },
        )
    }
    activeShaderOptionsItem?.let { shaderItem ->
        ShaderPackOptionsDialog(
            engine = engine,
            item = shaderItem,
            onDismiss = { activeShaderOptionsItem = null },
        )
    }
    activeModSettingsItem?.let { modItem ->
        DmodSettingsDialog(
            item = modItem,
            onDismiss = { activeModSettingsItem = null },
        )
    }
    inspectingModDiag?.let { (modTitle, report) ->
        DmodValidationDialog(
            modTitle = modTitle,
            report = report,
            onDismiss = { inspectingModDiag = null },
        )
    }

    migratingPackItem?.let { (mFile, mTitle, mApi) ->
        OutdatedModMigrationDialog(
            modFile = mFile,
            modDisplayName = mTitle,
            detectedApiVersion = mApi,
            onMigrated = {
                migratingPackItem = null
                engine.invalidatePacksCache()
                refreshSpinCount++
            },
            onDismiss = { migratingPackItem = null },
        )
    }
    if (showCreateInstanceDialog) {
        var newInstName by remember { mutableStateOf("${selectedVersion.versionName} Modded") }
        var copyCurrentSettings by remember { mutableStateOf(true) }
        AlertDialog(
            onDismissRequest = { showCreateInstanceDialog = false },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "New ${selectedVersion.versionName} Instance",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = "Each instance has its own isolated worlds, mods, shaders, resource packs, and settings while sharing ${selectedVersion.versionName} core assets.",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                    OutlinedTextField(
                        value = newInstName,
                        onValueChange = { newInstName = it },
                        singleLine = true,
                        label = { Text("Instance Name") },
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(
                            text = "Copy current settings",
                            style = MaterialTheme.typography.bodyMedium,
                            color = GothicSilver,
                        )
                        Switch(
                            checked = copyCurrentSettings,
                            onCheckedChange = { copyCurrentSettings = it },
                        )
                    }
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        engine.createCustomInstance(
                            versionId = selectedVersion.versionName,
                            rawName = newInstName,
                            copySettingsFromCurrent = copyCurrentSettings,
                        )
                        instanceRevision += 1
                        onUpdateSettings(engine.loadSettings())
                        onForceRefreshPacks()
                        showCreateInstanceDialog = false
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicSilver,
                        contentColor = GothicPitchBlack,
                    ),
                ) {
                    Text("Create")
                }
            },
            dismissButton = {
                TextButton(onClick = { showCreateInstanceDialog = false }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    renamingInstance?.let { targetInst ->
        var editName by remember(targetInst.id) { mutableStateOf(targetInst.name) }
        AlertDialog(
            onDismissRequest = { renamingInstance = null },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "Rename Instance",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                OutlinedTextField(
                    value = editName,
                    onValueChange = { editName = it },
                    singleLine = true,
                    label = { Text("Instance Name") },
                    modifier = Modifier.fillMaxWidth(),
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        engine.renameCustomInstance(selectedVersion.versionName, targetInst.id, editName)
                        instanceRevision += 1
                        renamingInstance = null
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicSilver,
                        contentColor = GothicPitchBlack,
                    ),
                ) {
                    Text("Save")
                }
            },
            dismissButton = {
                TextButton(onClick = { renamingInstance = null }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    duplicatingInstance?.let { sourceInst ->
        var copyName by remember(sourceInst.id) { mutableStateOf("${sourceInst.name} Copy") }
        AlertDialog(
            onDismissRequest = { duplicatingInstance = null },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "Duplicate ${sourceInst.name}",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text(
                        text = "Clones mods, shaders, resource packs, worlds, and settings into a new isolated ${selectedVersion.versionName} instance.",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                    OutlinedTextField(
                        value = copyName,
                        onValueChange = { copyName = it },
                        singleLine = true,
                        label = { Text("New Instance Name") },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        val targetName = copyName
                        duplicatingInstance = null
                        managerScope.launch {
                            val updatedSettings = withContext(Dispatchers.IO) {
                                engine.duplicateInstance(selectedVersion.versionName, sourceInst.id, targetName)
                                engine.loadSettings()
                            }
                            instanceRevision += 1
                            onUpdateSettings(updatedSettings)
                            onForceRefreshPacks()
                        }
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicSilver,
                        contentColor = GothicPitchBlack,
                    ),
                ) {
                    Text("Duplicate")
                }
            },
            dismissButton = {
                TextButton(onClick = { duplicatingInstance = null }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    deletingInstance?.let { targetInst ->
        AlertDialog(
            onDismissRequest = { deletingInstance = null },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "Delete ${targetInst.name}?",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                Text(
                    text = "This permanently removes all worlds, mods, shaders, packs, and settings inside '${targetInst.name}'. Other instances and ${selectedVersion.versionName} core files are unaffected.",
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        val toDelete = targetInst
                        deletingInstance = null
                        managerScope.launch {
                            val updatedSettings = withContext(Dispatchers.IO) {
                                engine.deleteCustomInstance(selectedVersion.versionName, toDelete.id)
                                engine.loadSettings()
                            }
                            instanceRevision += 1
                            onUpdateSettings(updatedSettings)
                            onForceRefreshPacks()
                        }
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicCrimson,
                        contentColor = GothicSilver,
                    ),
                ) {
                    Text("Delete")
                }
            },
            dismissButton = {
                TextButton(onClick = { deletingInstance = null }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    renamingWorld?.let { targetWorld ->
        var newWorldName by remember(targetWorld.folderName) { mutableStateOf(targetWorld.displayName) }
        AlertDialog(
            onDismissRequest = { renamingWorld = null },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "Rename World",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = "Updates both the world name in level.dat and its save folder.",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                    OutlinedTextField(
                        value = newWorldName,
                        onValueChange = { newWorldName = it },
                        label = { Text("World Name") },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        val desired = newWorldName.trim()
                        if (desired.isNotEmpty()) {
                            managerScope.launch {
                                val res = withContext(Dispatchers.IO) {
                                    engine.renameWorldInActiveInstance(
                                        folderName = targetWorld.folderName,
                                        newDisplayName = desired,
                                        versionId = selectedVersion.versionName,
                                    )
                                }
                                res.onSuccess {
                                    worldsRevision += 1
                                    instanceRevision += 1
                                    renamingWorld = null
                                    Toast.makeText(managerContext, "Renamed world to $desired", Toast.LENGTH_SHORT).show()
                                }.onFailure { err ->
                                    Toast.makeText(
                                        managerContext,
                                        err.message ?: "Failed to rename world",
                                        Toast.LENGTH_LONG,
                                    ).show()
                                }
                            }
                        }
                    },
                    enabled = newWorldName.isNotBlank(),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicSilver,
                        contentColor = GothicPitchBlack,
                    ),
                ) {
                    Text("Rename")
                }
            },
            dismissButton = {
                TextButton(onClick = { renamingWorld = null }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    deletingWorld?.let { targetWorld ->
        AlertDialog(
            onDismissRequest = { deletingWorld = null },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "Delete ${targetWorld.displayName}?",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                Text(
                    text = "This permanently deletes the world folder '${targetWorld.folderName}' (${String.format(Locale.US, "%.2f MiB", targetWorld.sizeMib)}) from ${activeInstance.name}. This cannot be undone.",
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        managerScope.launch {
                            val ok = withContext(Dispatchers.IO) {
                                engine.deleteWorldInActiveInstance(targetWorld.folderName, selectedVersion.versionName)
                            }
                            if (ok) {
                                worldsRevision += 1
                                instanceRevision += 1
                                Toast.makeText(managerContext, "Deleted ${targetWorld.displayName}", Toast.LENGTH_SHORT).show()
                            }
                            deletingWorld = null
                        }
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicCrimson,
                        contentColor = GothicSilver,
                    ),
                ) {
                    Text("Delete")
                }
            },
            dismissButton = {
                TextButton(onClick = { deletingWorld = null }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    if (showInstanceSettingsDialog) {
        var rd by remember(activeInstance.id, settings.renderDistance) { mutableIntStateOf(settings.renderDistance) }
        var sd by remember(activeInstance.id, settings.simulationDistance) { mutableIntStateOf(settings.simulationDistance) }
        var resScale by remember(activeInstance.id, settings.resolutionScale) { mutableIntStateOf(settings.resolutionScale) }
        var shaderOn by remember(activeInstance.id, settings.builtinShaderEnabled) { mutableStateOf(settings.builtinShaderEnabled) }
        AlertDialog(
            onDismissRequest = { showInstanceSettingsDialog = false },
            containerColor = GothicObsidian,
            titleContentColor = GothicSilver,
            textContentColor = GothicMutedSilver,
            title = {
                Text(
                    text = "Settings • ${activeInstance.name}",
                    style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                )
            },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = "Saved exclusively to instance '${activeInstance.name}' (${selectedVersion.versionName}).",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                    Column {
                        Text("Render Distance: $rd chunks", style = MaterialTheme.typography.labelMedium, color = GothicSilver)
                        Slider(
                            value = rd.toFloat(),
                            onValueChange = { rd = it.toInt().coerceIn(2, 24) },
                            valueRange = 2f..24f,
                        )
                    }
                    Column {
                        Text("Simulation Distance: $sd chunks", style = MaterialTheme.typography.labelMedium, color = GothicSilver)
                        Slider(
                            value = sd.toFloat(),
                            onValueChange = { sd = it.toInt().coerceIn(2, 16) },
                            valueRange = 2f..16f,
                        )
                    }
                    Column {
                        Text("Resolution Scale: $resScale%", style = MaterialTheme.typography.labelMedium, color = GothicSilver)
                        Slider(
                            value = resScale.toFloat(),
                            onValueChange = { resScale = ((it.toInt() / 5) * 5).coerceIn(50, 100) },
                            valueRange = 50f..100f,
                        )
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text("Built-in Mobile PBR Shader", style = MaterialTheme.typography.bodyMedium, color = GothicSilver)
                        Switch(checked = shaderOn, onCheckedChange = { shaderOn = it })
                    }
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        onUpdateSettings(
                            settings.copy(
                                renderDistance = rd,
                                simulationDistance = sd,
                                resolutionScale = resScale,
                                builtinShaderEnabled = shaderOn,
                            ),
                        )
                        showInstanceSettingsDialog = false
                    },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicSilver,
                        contentColor = GothicPitchBlack,
                    ),
                ) {
                    Text("Save Instance")
                }
            },
            dismissButton = {
                TextButton(onClick = { showInstanceSettingsDialog = false }) {
                    Text("Cancel", color = GothicMutedSilver)
                }
            },
        )
    }
    val isWorldsTab = categoryIndex == 3
    val currentKind = when (categoryIndex) {
        0 -> PackKind.MOD
        1 -> PackKind.SHADER
        else -> PackKind.RESOURCE
    }
    val activeItems = when (currentKind) {
        PackKind.MOD -> mods
        PackKind.SHADER -> shaders
        PackKind.RESOURCE -> resourcePacks
    }
    val categoryTitle = when (categoryIndex) {
        0 -> "Mods"
        1 -> "Shaders"
        2 -> "Packs"
        else -> "Worlds"
    }
    val activeCount = when (currentKind) {
        PackKind.MOD -> mods.count { it.enabled }
        PackKind.SHADER -> shaders.count { it.enabled } + if (settings.builtinShaderEnabled) 1 else 0
        PackKind.RESOURCE -> resourcePacks.count { it.enabled }
    }
    val totalWorldsMib = remember(worlds) { worlds.sumOf { it.sizeMib.toDouble() }.toFloat() }
    val trimmedQuery = searchQuery.trim().lowercase(Locale.US)
    val hasActiveFilter = trimmedQuery.isNotEmpty() || (!isWorldsTab && statusFilter != 0)
    val filteredWorlds = remember(worlds, trimmedQuery) {
        if (trimmedQuery.isEmpty()) worlds
        else worlds.filter { w ->
            w.displayName.lowercase(Locale.US).contains(trimmedQuery) ||
                w.folderName.lowercase(Locale.US).contains(trimmedQuery) ||
                w.gameMode.lowercase(Locale.US).contains(trimmedQuery) ||
                w.versionName.lowercase(Locale.US).contains(trimmedQuery)
        }
    }
    val currentFilteredCount = remember(isWorldsTab, activeItems, filteredWorlds, trimmedQuery, statusFilter) {
        if (isWorldsTab) {
            filteredWorlds.size
        } else {
            activeItems.count { item ->
                val matchesQuery = trimmedQuery.isEmpty() ||
                    item.title.lowercase(Locale.US).contains(trimmedQuery) ||
                    item.subtitle.lowercase(Locale.US).contains(trimmedQuery) ||
                    item.fileName.lowercase(Locale.US).contains(trimmedQuery)
                val matchesStatus = when (statusFilter) {
                    1 -> item.enabled
                    2 -> !item.enabled
                    else -> true
                }
                matchesQuery && matchesStatus
            }
        }
    }
    val currentTotalCount = if (isWorldsTab) worlds.size else activeItems.size
    val tabEntries = remember(mods.size, shaders.size, resourcePacks.size, worlds.size) {
        listOf(
            Triple("Mods", mods.size, Icons.Rounded.Extension),
            Triple("Shaders", shaders.size, Icons.Rounded.AutoAwesome),
            Triple("Packs", resourcePacks.size, Icons.Rounded.Layers),
            Triple("Worlds", worlds.size, Icons.Rounded.Public),
        )
    }
    val subTabSlideSpec = MaterialTheme.motionScheme.fastSpatialSpec<IntOffset>()
    val subTabScaleSpec = MaterialTheme.motionScheme.fastSpatialSpec<Float>()
    val subTabFadeSpec = MaterialTheme.motionScheme.fastEffectsSpec<Float>()

    Column(
        modifier = Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Surface(
            shape = TileCardShape,
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorder),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Surface(
                                shape = RoundedCornerShape(8.dp),
                                color = GothicSilver,
                            ) {
                                Text(
                                    text = "MC ${selectedVersion.versionName}",
                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicPitchBlack,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                                )
                            }
                            Text(
                                text = activeInstance.name,
                                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                color = GothicSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Text(
                            text = "${activeSummary.worldsCount} worlds • ${activeSummary.modsCount} mods • ${activeSummary.shadersCount} shaders • ${activeSummary.resourcePacksCount} packs",
                            style = MaterialTheme.typography.labelSmall,
                            color = GothicMutedSilver,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    FilledTonalButton(
                        onClick = { showCreateInstanceDialog = true },
                        shape = RoundedCornerShape(50),
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                        modifier = Modifier.height(34.dp),
                        colors = ButtonDefaults.filledTonalButtonColors(
                            containerColor = GothicSilver,
                            contentColor = GothicPitchBlack,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Add,
                            contentDescription = null,
                            modifier = Modifier.size(15.dp),
                        )
                        Spacer(modifier = Modifier.width(4.dp))
                        Text(
                            text = "New Instance",
                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                        )
                    }
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    versionInstances.forEach { inst ->
                        val isSelectedInst = inst.id == activeInstance.id
                        FilterChip(
                            selected = isSelectedInst,
                            onClick = {
                                if (!isSelectedInst) {
                                    engine.selectInstance(selectedVersion.versionName, inst.id)
                                    instanceRevision += 1
                                    onUpdateSettings(engine.loadSettings())
                                    onForceRefreshPacks()
                                }
                            },
                            label = {
                                Text(
                                    text = if (inst.isDefault) "${inst.name} (Default)" else inst.name,
                                    style = MaterialTheme.typography.labelMedium.copy(
                                        fontWeight = if (isSelectedInst) FontWeight.Bold else FontWeight.Medium,
                                    ),
                                    maxLines = 1,
                                )
                            },
                            colors = FilterChipDefaults.filterChipColors(
                                selectedContainerColor = GothicSilver,
                                selectedLabelColor = GothicPitchBlack,
                                containerColor = GothicSurface,
                                labelColor = GothicMutedSilver,
                            ),
                            border = FilterChipDefaults.filterChipBorder(
                                enabled = true,
                                selected = isSelectedInst,
                                borderColor = GothicBorder,
                                selectedBorderColor = GothicSilver,
                            ),
                        )
                    }
                }

                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    AssistChip(
                        onClick = { showInstanceSettingsDialog = true },
                        label = { Text("Instance Settings", style = MaterialTheme.typography.labelSmall) },
                        leadingIcon = {
                            Icon(Icons.Rounded.Tune, contentDescription = null, modifier = Modifier.size(15.dp))
                        },
                    )
                    AssistChip(
                        onClick = { categoryIndex = 3 },
                        label = { Text("Worlds (${worlds.size.coerceAtLeast(activeSummary.worldsCount)})", style = MaterialTheme.typography.labelSmall) },
                        leadingIcon = {
                            Icon(Icons.Rounded.Public, contentDescription = null, modifier = Modifier.size(15.dp))
                        },
                    )
                    AssistChip(
                        onClick = { duplicatingInstance = activeInstance },
                        label = { Text("Duplicate", style = MaterialTheme.typography.labelSmall) },
                        leadingIcon = {
                            Icon(Icons.Rounded.ContentCopy, contentDescription = null, modifier = Modifier.size(15.dp))
                        },
                    )
                    if (!activeInstance.isDefault) {
                        AssistChip(
                            onClick = { renamingInstance = activeInstance },
                            label = { Text("Rename", style = MaterialTheme.typography.labelSmall) },
                            leadingIcon = {
                                Icon(Icons.Rounded.Edit, contentDescription = null, modifier = Modifier.size(15.dp))
                            },
                        )
                        AssistChip(
                            onClick = { deletingInstance = activeInstance },
                            label = { Text("Delete", style = MaterialTheme.typography.labelSmall, color = GothicCrimson) },
                            leadingIcon = {
                                Icon(
                                    Icons.Rounded.DeleteOutline,
                                    contentDescription = null,
                                    tint = GothicCrimson,
                                    modifier = Modifier.size(15.dp),
                                )
                            },
                        )
                    }
                }
            }
        }

        Surface(
            shape = TileCardShape,
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorder),
            modifier = Modifier
                .fillMaxWidth()
                .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
        ) {
            Column(
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    val headerSubtitle = if (isWorldsTab) {
                        "${worlds.size} saved • ${String.format(Locale.US, "%.1f MiB", totalWorldsMib)}"
                    } else {
                        "${activeItems.size} installed • $activeCount active"
                    }
                    AnimatedContent(
                        targetState = categoryTitle to headerSubtitle,
                        modifier = Modifier.weight(1f),
                        transitionSpec = {
                            (fadeIn(animationSpec = subTabFadeSpec) +
                                scaleIn(initialScale = 0.97f, animationSpec = subTabScaleSpec)) togetherWith
                                fadeOut(animationSpec = subTabFadeSpec)
                        },
                        label = "manager_header_summary",
                    ) { (titleText, subText) ->
                        Column(
                            verticalArrangement = Arrangement.spacedBy(1.dp),
                        ) {
                            Text(
                                text = titleText,
                                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                color = GothicSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = subText,
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }

                    FilledTonalIconButton(
                        onClick = { showFilterBar = !showFilterBar },
                        modifier = Modifier.size(38.dp),
                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                            containerColor = filterButtonBg,
                            contentColor = filterButtonFg,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Search,
                            contentDescription = "Filter packs",
                            modifier = Modifier.size(18.dp),
                        )
                    }

                    FilledTonalIconButton(
                        onClick = {
                            refreshSpinCount += 1
                            worldsRevision += 1
                            instanceRevision += 1
                            onForceRefreshPacks()
                        },
                        modifier = Modifier.size(38.dp),
                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                            containerColor = GothicSurface,
                            contentColor = refreshIconTint,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Refresh,
                            contentDescription = "Refresh list",
                            modifier = Modifier
                                .size(18.dp)
                                .graphicsLayer { rotationZ = refreshRotation },
                        )
                    }

                    FilledTonalIconButton(
                        onClick = openActiveInstanceSaf,
                        modifier = Modifier.size(38.dp),
                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                            containerColor = GothicSurface,
                            contentColor = GothicSilver,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.FolderOpen,
                            contentDescription = "Open Active Instance Folder",
                            modifier = Modifier.size(18.dp),
                        )
                    }

                    Button(
                        onClick = {
                            if (isWorldsTab) {
                                worldImportPicker.launch(arrayOf("application/zip", "application/x-zip-compressed", "application/octet-stream", "*/*"))
                            } else {
                                onImportPack(currentKind)
                            }
                        },
                        shape = RoundedCornerShape(50),
                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                        modifier = Modifier.height(38.dp),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = GothicSilver,
                            contentColor = GothicPitchBlack,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Add,
                            contentDescription = null,
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(modifier = Modifier.width(4.dp))
                        Text(
                            text = "Import",
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                            maxLines = 1,
                            softWrap = false,
                        )
                    }
                }

                HorizontalDivider(
                    thickness = 0.5.dp,
                    color = GothicBorder.copy(alpha = 0.6f),
                    modifier = Modifier.padding(horizontal = 14.dp),
                )

                AnimatedContent(
                    targetState = Triple(selectedVersion, activeInstance, categoryIndex),
                    transitionSpec = {
                        (fadeIn(animationSpec = subTabFadeSpec) +
                            scaleIn(initialScale = 0.96f, animationSpec = subTabScaleSpec)) togetherWith
                            fadeOut(animationSpec = subTabFadeSpec)
                    },
                    label = "manager_active_instance_pill",
                ) { (activeVer, activeInst, activeCatIdx) ->
                    val folderName = engine.instanceFolderNameFor(activeVer.versionName, activeInst.id)
                    val folderSubtitle = when (activeCatIdx) {
                        0 -> "instances/$folderName/mods • Isolated mods, worlds & config"
                        1 -> "instances/$folderName/shaderpacks • Isolated shaders & worlds"
                        2 -> "instances/$folderName/resourcepacks • Isolated packs & worlds"
                        else -> "instances/$folderName/saves • Saved worlds & imports"
                    }
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Surface(
                            shape = RoundedCornerShape(50),
                            color = GothicAmethystGlow.copy(alpha = 0.16f),
                            border = BorderStroke(1.dp, GothicAmethystGlow.copy(alpha = 0.55f)),
                        ) {
                            Row(
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Layers,
                                    contentDescription = null,
                                    tint = GothicAmethystGlow,
                                    modifier = Modifier.size(13.dp),
                                )
                                Text(
                                    text = "Instance: ${activeInst.name}",
                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                    maxLines = 1,
                                    softWrap = false,
                                )
                            }
                        }
                        Text(
                            text = folderSubtitle,
                            style = MaterialTheme.typography.labelSmall,
                            color = GothicMutedSilver,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                    }
                }

                AnimatedVisibility(
                    visible = showFilterBar,
                    enter = fadeIn(animationSpec = subTabFadeSpec) +
                        expandVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                    exit = fadeOut(animationSpec = subTabFadeSpec) +
                        shrinkVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(start = 14.dp, end = 14.dp, bottom = 12.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        HorizontalDivider(
                            thickness = 0.5.dp,
                            color = GothicBorder.copy(alpha = 0.7f),
                        )
                        OutlinedTextField(
                            value = searchQuery,
                            onValueChange = { searchQuery = it },
                            placeholder = {
                                Text(
                                    text = "Search ${categoryTitle.lowercase(Locale.US)}...",
                                    style = MaterialTheme.typography.bodySmall,
                                )
                            },
                            leadingIcon = {
                                Icon(
                                    imageVector = Icons.Rounded.Search,
                                    contentDescription = null,
                                    modifier = Modifier.size(18.dp),
                                )
                            },
                            trailingIcon = {
                                AnimatedVisibility(
                                    visible = searchQuery.isNotEmpty(),
                                    enter = fadeIn(animationSpec = subTabFadeSpec) +
                                        scaleIn(initialScale = 0.85f, animationSpec = subTabScaleSpec),
                                    exit = fadeOut(animationSpec = subTabFadeSpec) +
                                        scaleOut(targetScale = 0.85f, animationSpec = subTabScaleSpec),
                                ) {
                                    IconButton(onClick = { searchQuery = "" }) {
                                        Icon(
                                            imageVector = Icons.Rounded.Close,
                                            contentDescription = "Clear search",
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                            },
                            singleLine = true,
                            shape = RoundedCornerShape(14.dp),
                            modifier = Modifier.fillMaxWidth(),
                        )
                        if (!isWorldsTab) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            listOf("All", "Active", "Off").forEachIndexed { idx, label ->
                                FilterChip(
                                    selected = statusFilter == idx,
                                    onClick = { statusFilter = idx },
                                    label = {
                                        Text(
                                            text = label,
                                            style = MaterialTheme.typography.labelMedium,
                                            fontWeight = if (statusFilter == idx) FontWeight.Bold else FontWeight.Medium,
                                        )
                                    },
                                    colors = FilterChipDefaults.filterChipColors(
                                        containerColor = GothicSurface,
                                        labelColor = GothicMutedSilver,
                                        selectedContainerColor = GothicSilver,
                                        selectedLabelColor = GothicPitchBlack,
                                    ),
                                )
                            }
                        }
                        }
                    }
                }
            }
        }

        AnimatedVisibility(
            visible = hasActiveFilter,
            enter = fadeIn(animationSpec = subTabFadeSpec) +
                expandVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
            exit = fadeOut(animationSpec = subTabFadeSpec) +
                shrinkVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
        ) {
            Surface(
                shape = RoundedCornerShape(14.dp),
                color = GothicSurface,
                border = BorderStroke(1.dp, GothicBorderHighlight),
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 8.dp),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "Showing $currentFilteredCount of $currentTotalCount ${categoryTitle.lowercase(Locale.US)}",
                        style = MaterialTheme.typography.labelSmall,
                        color = GothicSilver,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(
                        onClick = {
                            searchQuery = ""
                            statusFilter = 0
                        },
                        contentPadding = PaddingValues(horizontal = 8.dp, vertical = 0.dp),
                        modifier = Modifier.height(28.dp),
                    ) {
                        Text(
                            text = "Clear",
                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                            color = GothicAmethystGlow,
                        )
                    }
                }
            }
        }

        Spacer(modifier = Modifier.height(10.dp))

        AnimatedContent(
            targetState = categoryIndex,
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth(),
            transitionSpec = {
                val forward = targetState >= initialState
                val enterSlide = slideInHorizontally(animationSpec = subTabSlideSpec) { fullWidth ->
                    if (forward) fullWidth / 6 else -fullWidth / 6
                }
                val exitSlide = slideOutHorizontally(animationSpec = subTabSlideSpec) { fullWidth ->
                    if (forward) -fullWidth / 6 else fullWidth / 6
                }
                (enterSlide +
                    fadeIn(animationSpec = subTabFadeSpec) +
                    scaleIn(initialScale = 0.97f, animationSpec = subTabScaleSpec)) togetherWith
                    (exitSlide +
                        fadeOut(animationSpec = subTabFadeSpec) +
                        scaleOut(targetScale = 0.97f, animationSpec = subTabScaleSpec))
            },
            label = "manager_subtab_transition",
        ) { targetTabIndex ->
            if (targetTabIndex == 3) {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    contentPadding = PaddingValues(bottom = 12.dp),
                ) {
                    if (worlds.isEmpty()) {
                        item(key = "manage_empty_worlds", contentType = "manage_empty") {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                shape = HeroCardShape,
                                color = GothicObsidian,
                                border = BorderStroke(1.dp, GothicBorder),
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Public,
                                        contentDescription = null,
                                        tint = GothicSilver,
                                        modifier = Modifier.size(36.dp),
                                    )
                                    Text(
                                        text = "No worlds in ${activeInstance.name}",
                                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                    )
                                    Text(
                                        text = "Launch ${selectedVersion.versionName} to create a world or import a .zip / .mcworld archive directly into this instance.",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothicMutedSilver,
                                        textAlign = TextAlign.Center,
                                    )
                                    FilledTonalButton(
                                        onClick = {
                                            worldImportPicker.launch(arrayOf("application/zip", "application/x-zip-compressed", "application/octet-stream", "*/*"))
                                        },
                                    ) {
                                        Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                                        Spacer(modifier = Modifier.width(6.dp))
                                        Text("Import World")
                                    }
                                }
                            }
                        }
                    } else if (filteredWorlds.isEmpty()) {
                        item(key = "manage_filtered_empty_worlds", contentType = "manage_filtered_empty") {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                shape = HeroCardShape,
                                color = GothicObsidian,
                                border = BorderStroke(1.dp, GothicBorder),
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Search,
                                        contentDescription = null,
                                        tint = GothicMutedSilver,
                                        modifier = Modifier.size(34.dp),
                                    )
                                    Text(
                                        text = "No matching worlds",
                                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                    )
                                    FilledTonalButton(onClick = { searchQuery = "" }) {
                                        Text("Clear search")
                                    }
                                }
                            }
                        }
                    } else {
                        items(
                            items = filteredWorlds,
                            key = { it.path },
                            contentType = { "managed_world_card" },
                        ) { world ->
                            ManagedWorldCard(
                                world = world,
                                onRename = { renamingWorld = world },
                                onDelete = { deletingWorld = world },
                                modifier = Modifier.animateItem(
                                    fadeInSpec = subTabFadeSpec,
                                    placementSpec = subTabSlideSpec,
                                    fadeOutSpec = subTabFadeSpec,
                                ),
                            )
                        }
                    }
                }
            } else {
            val tabKind = when (targetTabIndex) {
                0 -> PackKind.MOD
                1 -> PackKind.SHADER
                else -> PackKind.RESOURCE
            }
            val tabItems = when (tabKind) {
                PackKind.MOD -> mods
                PackKind.SHADER -> shaders
                PackKind.RESOURCE -> resourcePacks
            }
            val tabFilteredItems = remember(tabItems, trimmedQuery, statusFilter) {
                tabItems.filter { item ->
                    val matchesQuery = trimmedQuery.isEmpty() ||
                        item.title.lowercase(Locale.US).contains(trimmedQuery) ||
                        item.subtitle.lowercase(Locale.US).contains(trimmedQuery) ||
                        item.fileName.lowercase(Locale.US).contains(trimmedQuery)
                    val matchesStatus = when (statusFilter) {
                        1 -> item.enabled
                        2 -> !item.enabled
                        else -> true
                    }
                    matchesQuery && matchesStatus
                }
            }

            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.spacedBy(10.dp),
                contentPadding = PaddingValues(bottom = 12.dp),
            ) {
                if (tabKind == PackKind.SHADER) {
                    item(key = "builtin_googlef_shader_card", contentType = "googlef_shader_card") {
                        GoogleFBuiltInShaderCard(
                            enabled = settings.builtinShaderEnabled,
                            activePreset = googleFPresetSummary,
                            onToggle = { enable ->
                                if (enable) {
                                    shaders.filter { it.enabled }.forEach { onTogglePack(it, false) }
                                }
                                onUpdateSettings(settings.copy(builtinShaderEnabled = enable))
                            },
                            onOpenSettings = { showGoogleFSettings = true },
                            modifier = Modifier.animateItem(
                                fadeInSpec = subTabFadeSpec,
                                placementSpec = subTabSlideSpec,
                                fadeOutSpec = subTabFadeSpec,
                            ),
                        )
                    }
                }

                if (tabItems.isEmpty()) {
                    item(key = "manage_empty_${tabKind.name}", contentType = "manage_empty") {
                        AnimatedVisibility(
                            visible = true,
                            enter = fadeIn(animationSpec = subTabFadeSpec) +
                                expandVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                            exit = fadeOut(animationSpec = subTabFadeSpec) +
                                shrinkVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                            modifier = Modifier.animateItem(
                                fadeInSpec = subTabFadeSpec,
                                placementSpec = subTabSlideSpec,
                                fadeOutSpec = subTabFadeSpec,
                            ),
                        ) {
                            Surface(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                                shape = HeroCardShape,
                                color = GothicObsidian,
                                border = BorderStroke(1.dp, GothicBorder),
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.FolderOpen,
                                        contentDescription = null,
                                        tint = GothicSilver,
                                        modifier = Modifier.size(36.dp),
                                    )
                                    Text(
                                        text = when (tabKind) {
                                            PackKind.MOD -> "No .dmod mods installed"
                                            PackKind.SHADER -> "No external shader packs installed"
                                            PackKind.RESOURCE -> "No resource packs installed"
                                        },
                                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                    )
                                    Text(
                                        text = when (tabKind) {
                                            PackKind.MOD -> "Import a .dmod package for ${selectedVersion.versionName} or install one from Discover."
                                            PackKind.SHADER -> "Enable googleF shader above or install external packs for ${selectedVersion.versionName} from Discover."
                                            PackKind.RESOURCE -> "Install resource packs for ${selectedVersion.versionName} from Discover or import a .zip pack."
                                        },
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothicMutedSilver,
                                        textAlign = TextAlign.Center,
                                    )
                                    FilledTonalButton(onClick = { onImportPack(tabKind) }) {
                                        Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                                        Spacer(modifier = Modifier.width(6.dp))
                                        Text(if (tabKind == PackKind.MOD) "Import .dmod" else "Import File")
                                    }
                                }
                            }
                        }
                    }
                } else if (tabFilteredItems.isEmpty()) {
                    item(key = "manage_filtered_empty_${tabKind.name}", contentType = "manage_filtered_empty") {
                        AnimatedVisibility(
                            visible = true,
                            enter = fadeIn(animationSpec = subTabFadeSpec) +
                                expandVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                            exit = fadeOut(animationSpec = subTabFadeSpec) +
                                shrinkVertically(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                            modifier = Modifier.animateItem(
                                fadeInSpec = subTabFadeSpec,
                                placementSpec = subTabSlideSpec,
                                fadeOutSpec = subTabFadeSpec,
                            ),
                        ) {
                            Surface(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
                                shape = HeroCardShape,
                                color = GothicObsidian,
                                border = BorderStroke(1.dp, GothicBorder),
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                    verticalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Search,
                                        contentDescription = null,
                                        tint = GothicMutedSilver,
                                        modifier = Modifier.size(34.dp),
                                    )
                                    Text(
                                        text = "No matching items",
                                        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                    )
                                    Text(
                                        text = "Try a different search term or reset your status filter.",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothicMutedSilver,
                                        textAlign = TextAlign.Center,
                                    )
                                    FilledTonalButton(
                                        onClick = {
                                            searchQuery = ""
                                            statusFilter = 0
                                        },
                                    ) {
                                        Text("Clear filters")
                                    }
                                }
                            }
                        }
                    }
                } else {
                    if (tabKind == PackKind.MOD && dynamicModPages.isNotEmpty()) {
                        item(key = "dmod_dynamic_pages_${selectedVersion.versionName}", contentType = "dmod_dynamic_pages") {
                            Surface(
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(18.dp),
                                color = GothicObsidian,
                                border = BorderStroke(1.dp, GothicBorder),
                            ) {
                                Column(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(14.dp),
                                    verticalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Text(
                                        text = "Mod Settings Pages",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = GothicSilver,
                                    )
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .horizontalScroll(rememberScrollState()),
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        dynamicModPages.forEach { entry ->
                                            AssistChip(
                                                onClick = {
                                                    val target = tabItems.firstOrNull { pack ->
                                                        pack.id.equals(entry.modId, ignoreCase = true) ||
                                                            pack.title.equals(entry.modName, ignoreCase = true) ||
                                                            pack.fileName.contains(entry.modId, ignoreCase = true)
                                                    }
                                                    if (target != null) {
                                                        activeModSettingsItem = target
                                                    }
                                                },
                                                label = {
                                                    Text(
                                                        text = "${entry.modName}: ${entry.page.title}",
                                                        maxLines = 1,
                                                        overflow = TextOverflow.Ellipsis,
                                                    )
                                                },
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }
                    items(
                        items = tabFilteredItems,
                        key = { "${selectedVersion.versionName}_${it.kind.name}_${it.id}" },
                        contentType = { "pack_card_${it.kind.name}" },
                    ) { item ->
                        val rep = if (tabKind == PackKind.MOD) item.validation else null
                        val modFile = remember(item.filePath) { java.io.File(item.filePath) }
                        val modApiVer = remember(item.filePath, rep?.apiVersion) {
                            if (tabKind == PackKind.MOD) {
                                rep?.apiVersion?.takeIf { it.isNotBlank() }
                                    ?: DmodValidator.readManifestApiVersion(modFile).orEmpty()
                            } else {
                                ""
                            }
                        }
                        val isOutdatedMod = tabKind == PackKind.MOD && (
                            DmodValidator.isOutdatedApiVersion(modApiVer) ||
                                (rep?.errors?.any { it.contains("api_version", ignoreCase = true) || it.contains("api version", ignoreCase = true) } == true)
                            )
                        val badgeText = when {
                            isOutdatedMod -> "Migrate"
                            rep?.status == DmodValidationStatus.ERROR -> "${rep.errors.size} Err"
                            rep?.status == DmodValidationStatus.WARN -> "${rep.warnings.size} Warn"
                            rep?.status == DmodValidationStatus.OK -> "1.0.1.00 OK"
                            else -> null
                        }
                        val showOptions = (tabKind == PackKind.SHADER && item.fileName.endsWith(".zip", ignoreCase = true)) ||
                            tabKind == PackKind.MOD
                        ManagedPackCard(
                            title = item.title,
                            subtitle = item.subtitle,
                            sizeText = item.sizeText,
                            fileName = item.fileName,
                            iconPath = item.iconPath,
                            kind = item.kind,
                            enabled = item.enabled,
                            validationStatus = rep?.status,
                            validationBadgeText = badgeText,
                            showOptionsButton = showOptions,
                            onToggle = { checked -> onTogglePack(item, checked) },
                            onClickValidation = {
                                if (isOutdatedMod) {
                                    migratingPackItem = Triple(modFile, item.title, modApiVer)
                                } else if (rep != null) {
                                    inspectingModDiag = item.title to rep
                                }
                            },
                            onClickOptions = {
                                if (tabKind == PackKind.SHADER) {
                                    activeShaderOptionsItem = item
                                } else if (tabKind == PackKind.MOD) {
                                    activeModSettingsItem = item
                                }
                            },
                            onDelete = { onDeletePack(item) },
                            modifier = Modifier.animateItem(
                                fadeInSpec = subTabFadeSpec,
                                placementSpec = subTabSlideSpec,
                                fadeOutSpec = subTabFadeSpec,
                            ),
                        )
                    }
                }
            }
            }
        }

        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .padding(top = 6.dp, bottom = 10.dp),
            shape = RoundedCornerShape(50),
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorder),
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(4.dp),
                horizontalArrangement = Arrangement.spacedBy(4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                tabEntries.forEachIndexed { index, (label, count, icon) ->
                    val selected = categoryIndex == index
                    val tabInteraction = remember(index) { MutableInteractionSource() }
                    val isTabPressed by tabInteraction.collectIsPressedAsState()
                    val tabScale by animateFloatAsState(
                        targetValue = if (isTabPressed) 0.95f else 1f,
                        animationSpec = spring(
                            dampingRatio = Spring.DampingRatioMediumBouncy,
                            stiffness = Spring.StiffnessMedium,
                        ),
                        label = "manager_subtab_press_$index",
                    )
                    val pillBg by animateColorAsState(
                        targetValue = if (selected) GothicSilver else Color.Transparent,
                        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
                        label = "manager_subtab_bg_$index",
                    )
                    val pillContent by animateColorAsState(
                        targetValue = if (selected) GothicPitchBlack else GothicMutedSilver,
                        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
                        label = "manager_subtab_fg_$index",
                    )
                    val badgeBg by animateColorAsState(
                        targetValue = if (selected) GothicPitchBlack.copy(alpha = 0.14f) else GothicSurfaceElevated,
                        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
                        label = "manager_subtab_badge_bg_$index",
                    )
                    val badgeFg by animateColorAsState(
                        targetValue = if (selected) GothicPitchBlack else GothicSilver,
                        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
                        label = "manager_subtab_badge_fg_$index",
                    )
                    Surface(
                        onClick = { categoryIndex = index },
                        interactionSource = tabInteraction,
                        shape = RoundedCornerShape(50),
                        color = pillBg,
                        modifier = Modifier
                            .weight(1f)
                            .height(40.dp)
                            .graphicsLayer {
                                scaleX = tabScale
                                scaleY = tabScale
                            },
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(horizontal = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(3.dp, Alignment.CenterHorizontally),
                        ) {
                            Icon(
                                imageVector = icon,
                                contentDescription = null,
                                tint = pillContent,
                                modifier = Modifier.size(13.dp),
                            )
                            Text(
                                text = label,
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                color = pillContent,
                                maxLines = 1,
                                softWrap = false,
                            )
                            Surface(
                                shape = RoundedCornerShape(50),
                                color = badgeBg,
                            ) {
                                Text(
                                    text = "$count",
                                    modifier = Modifier.padding(horizontal = 4.dp, vertical = 1.dp),
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = FontWeight.Bold,
                                    color = badgeFg,
                                    maxLines = 1,
                                    softWrap = false,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ManagedWorldCard(
    world: SavedWorldInfo,
    onRename: () -> Unit,
    onDelete: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val iconCacheKey = world.iconPath?.let { "file:$it@160" }
    var worldBitmap by remember(world.iconPath, world.lastModifiedMillis) {
        mutableStateOf(iconCacheKey?.let { RemoteImageCache.peek(it) })
    }
    LaunchedEffect(world.iconPath, world.lastModifiedMillis) {
        val path = world.iconPath
        if (path != null) {
            worldBitmap = RemoteImageCache.loadLocalFile(path, maxDimPx = 160)
        } else {
            worldBitmap = null
        }
    }
    val lastPlayedText = remember(world.lastPlayedMillis, world.lastModifiedMillis) {
        val ts = world.lastPlayedMillis.takeIf { it > 0L } ?: world.lastModifiedMillis
        if (ts > 0L) {
            java.text.SimpleDateFormat("MMM d, yyyy • HH:mm", Locale.US).format(java.util.Date(ts))
        } else {
            "Never"
        }
    }
    val createdText = remember(world.createdMillis) {
        if (world.createdMillis > 0L) {
            java.text.SimpleDateFormat("MMM d, yyyy", Locale.US).format(java.util.Date(world.createdMillis))
        } else {
            "Unknown"
        }
    }
    val sizeText = remember(world.sizeMib) {
        if (world.sizeMib >= 1024f) {
            String.format(Locale.US, "%.2f GiB", world.sizeMib / 1024f)
        } else {
            String.format(Locale.US, "%.2f MiB", world.sizeMib)
        }
    }

    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = TileCardShape,
        color = GothicObsidian,
        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Surface(
                shape = RoundedCornerShape(12.dp),
                color = GothicSurfaceElevated,
                border = BorderStroke(1.dp, GothicBorderHighlight),
                modifier = Modifier.size(56.dp),
            ) {
                Box(contentAlignment = Alignment.Center, modifier = Modifier.fillMaxSize()) {
                    val bmp = worldBitmap
                    if (bmp != null) {
                        Image(
                            bitmap = bmp,
                            contentDescription = world.displayName,
                            contentScale = ContentScale.Crop,
                            modifier = Modifier.fillMaxSize(),
                        )
                    } else {
                        Icon(
                            imageVector = Icons.Rounded.Public,
                            contentDescription = null,
                            tint = GothicMutedSilver,
                            modifier = Modifier.size(26.dp),
                        )
                    }
                }
            }

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(3.dp),
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text(
                        text = world.displayName,
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        color = GothicSilver,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false),
                    )
                    if (world.gameMode.isNotBlank()) {
                        Surface(
                            shape = RoundedCornerShape(50),
                            color = GothicSurfaceElevated,
                            border = BorderStroke(0.5.dp, GothicBorderHighlight),
                        ) {
                            Text(
                                text = world.gameMode,
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicSilver,
                                maxLines = 1,
                                modifier = Modifier.padding(horizontal = 6.dp, vertical = 1.dp),
                            )
                        }
                    }
                }
                Text(
                    text = "Last played: $lastPlayedText",
                    style = MaterialTheme.typography.labelSmall,
                    color = GothicMutedSilver,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = buildString {
                        append("Created: ")
                        append(createdText)
                        append(" • ")
                        append(sizeText)
                        if (world.versionName.isNotBlank()) {
                            append(" • ")
                            append(world.versionName)
                        }
                    },
                    style = MaterialTheme.typography.labelSmall,
                    color = GothicMutedSilver.copy(alpha = 0.85f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (!world.folderName.equals(world.displayName, ignoreCase = false)) {
                    Text(
                        text = "Folder: ${world.folderName}",
                        style = MaterialTheme.typography.labelSmall,
                        color = GothicMutedSilver.copy(alpha = 0.65f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }

            Column(
                horizontalAlignment = Alignment.End,
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                FilledTonalIconButton(
                    onClick = onRename,
                    modifier = Modifier.size(34.dp),
                    colors = IconButtonDefaults.filledTonalIconButtonColors(
                        containerColor = GothicSurface,
                        contentColor = GothicSilver,
                    ),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Edit,
                        contentDescription = "Rename world",
                        modifier = Modifier.size(16.dp),
                    )
                }
                FilledTonalIconButton(
                    onClick = onDelete,
                    modifier = Modifier.size(34.dp),
                    colors = IconButtonDefaults.filledTonalIconButtonColors(
                        containerColor = GothicSurface,
                        contentColor = GothicCrimson,
                    ),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.DeleteOutline,
                        contentDescription = "Delete world",
                        modifier = Modifier.size(16.dp),
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun ManagedPackCard(
    title: String,
    subtitle: String,
    sizeText: String,
    fileName: String,
    iconPath: String?,
    kind: PackKind,
    enabled: Boolean,
    validationStatus: DmodValidationStatus?,
    validationBadgeText: String?,
    showOptionsButton: Boolean,
    onToggle: (Boolean) -> Unit,
    onClickValidation: () -> Unit,
    onClickOptions: () -> Unit,
    onDelete: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val cardInteractionSource = remember { MutableInteractionSource() }
    val isPressed by cardInteractionSource.collectIsPressedAsState()
    val pressScale by animateFloatAsState(
        targetValue = if (isPressed) 0.982f else 1f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMedium,
        ),
        label = "managed_pack_press_scale",
    )
    val cardContainerColor by animateColorAsState(
        targetValue = if (enabled) GothicSurface else GothicObsidian,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "managed_pack_container_color",
    )
    val cardBorderColor by animateColorAsState(
        targetValue = if (enabled) GothicBorderHighlight else GothicBorder,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "managed_pack_border_color",
    )
    val cardBorderWidth by animateDpAsState(
        targetValue = if (enabled) 1.5.dp else 1.dp,
        animationSpec = MaterialTheme.motionScheme.fastSpatialSpec(),
        label = "managed_pack_border_width",
    )
    val cardTonalElevation by animateDpAsState(
        targetValue = if (enabled) 3.dp else 0.dp,
        animationSpec = MaterialTheme.motionScheme.fastSpatialSpec(),
        label = "managed_pack_tonal_elevation",
    )
    val statusBadgeBg by animateColorAsState(
        targetValue = if (enabled) GothicSilver else GothicSurfaceElevated,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "managed_pack_badge_bg",
    )
    val statusBadgeFg by animateColorAsState(
        targetValue = if (enabled) GothicPitchBlack else GothicDimSilver,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "managed_pack_badge_fg",
    )
    val dividerColor by animateColorAsState(
        targetValue = if (enabled) GothicBorderHighlight.copy(alpha = 0.55f) else GothicBorder.copy(alpha = 0.7f),
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "managed_pack_divider_color",
    )
    val badgeFadeSpec = MaterialTheme.motionScheme.fastEffectsSpec<Float>()
    val badgeScaleSpec = MaterialTheme.motionScheme.fastSpatialSpec<Float>()

    Surface(
        onClick = { onToggle(!enabled) },
        interactionSource = cardInteractionSource,
        modifier = modifier
            .fillMaxWidth()
            .graphicsLayer {
                scaleX = pressScale
                scaleY = pressScale
            }
            .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
        shape = TileCardShape,
        color = cardContainerColor,
        tonalElevation = cardTonalElevation,
        border = BorderStroke(cardBorderWidth, cardBorderColor),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp)
                .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                LocalPackIconImage(
                    iconPath = iconPath,
                    kind = kind,
                    enabled = enabled,
                    size = 48.dp,
                )

                Spacer(modifier = Modifier.width(12.dp))

                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        color = GothicSilver,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = subtitle,
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Spacer(modifier = Modifier.width(8.dp))

                Switch(
                    checked = enabled,
                    onCheckedChange = onToggle,
                )
            }

            HorizontalDivider(
                thickness = 0.5.dp,
                color = dividerColor,
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Surface(
                    shape = RoundedCornerShape(50),
                    color = statusBadgeBg,
                ) {
                    AnimatedContent(
                        targetState = enabled,
                        transitionSpec = {
                            (fadeIn(animationSpec = badgeFadeSpec) +
                                scaleIn(initialScale = 0.92f, animationSpec = badgeScaleSpec)) togetherWith
                                (fadeOut(animationSpec = badgeFadeSpec) +
                                    scaleOut(targetScale = 0.92f, animationSpec = badgeScaleSpec))
                        },
                        label = "managed_pack_status_label",
                    ) { isActive ->
                        Text(
                            text = if (isActive) "ACTIVE" else "OFF",
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp),
                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                            color = statusBadgeFg,
                            maxLines = 1,
                            softWrap = false,
                        )
                    }
                }

                Surface(
                    shape = RoundedCornerShape(50),
                    color = GothicSurfaceElevated,
                    modifier = Modifier.weight(1f, fill = false),
                ) {
                    Text(
                        text = "$sizeText • $fileName",
                        modifier = Modifier.padding(horizontal = 9.dp, vertical = 4.dp),
                        style = MaterialTheme.typography.labelSmall,
                        color = GothicMutedSilver,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }

                Spacer(modifier = Modifier.weight(0.001f))

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    AnimatedVisibility(
                        visible = validationStatus != null && validationBadgeText != null,
                        enter = fadeIn(animationSpec = badgeFadeSpec) +
                            scaleIn(initialScale = 0.92f, animationSpec = badgeScaleSpec),
                        exit = fadeOut(animationSpec = badgeFadeSpec) +
                            scaleOut(targetScale = 0.92f, animationSpec = badgeScaleSpec),
                    ) {
                        if (validationStatus != null && validationBadgeText != null) {
                            val (badgeBg, badgeFg) = when (validationStatus) {
                                DmodValidationStatus.ERROR -> MaterialTheme.colorScheme.errorContainer to MaterialTheme.colorScheme.onErrorContainer
                                DmodValidationStatus.WARN -> MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer
                                DmodValidationStatus.OK -> MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer
                            }
                            Surface(
                                shape = RoundedCornerShape(10.dp),
                                color = badgeBg,
                                modifier = Modifier
                                    .height(34.dp)
                                    .clip(RoundedCornerShape(10.dp))
                                    .clickable(onClick = onClickValidation),
                            ) {
                                Row(
                                    modifier = Modifier.padding(horizontal = 9.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                                ) {
                                    Icon(
                                        imageVector = if (validationStatus == DmodValidationStatus.OK) Icons.Rounded.CheckCircle else Icons.Rounded.ErrorOutline,
                                        contentDescription = null,
                                        tint = badgeFg,
                                        modifier = Modifier.size(14.dp),
                                    )
                                    Text(
                                        text = validationBadgeText,
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.Bold,
                                        color = badgeFg,
                                        maxLines = 1,
                                        softWrap = false,
                                    )
                                }
                            }
                        }
                    }
                    AnimatedVisibility(
                        visible = showOptionsButton,
                        enter = fadeIn(animationSpec = badgeFadeSpec) +
                            scaleIn(initialScale = 0.92f, animationSpec = badgeScaleSpec),
                        exit = fadeOut(animationSpec = badgeFadeSpec) +
                            scaleOut(targetScale = 0.92f, animationSpec = badgeScaleSpec),
                    ) {
                        FilledTonalButton(
                            onClick = onClickOptions,
                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                            modifier = Modifier.height(34.dp),
                            shape = RoundedCornerShape(10.dp),
                        ) {
                            Icon(Icons.Rounded.Tune, contentDescription = null, modifier = Modifier.size(15.dp))
                            Spacer(modifier = Modifier.width(4.dp))
                            Text(
                                text = "Options",
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.SemiBold,
                                maxLines = 1,
                                softWrap = false,
                            )
                        }
                    }
                    IconButton(
                        onClick = onDelete,
                        modifier = Modifier.size(34.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.DeleteOutline,
                            contentDescription = "Delete",
                            tint = GothicMutedSilver,
                            modifier = Modifier.size(19.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun DmodSettingsDialog(
    item: ManagedPackItem,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val gameDir = remember(context, item.filePath) {
        DmodSettingsEngine.resolveGameDirForMod(
            HorizonEngine.instanceDir(context),
            java.io.File(item.filePath),
        )
    }
    var schema by remember(item.filePath) { mutableStateOf<DmodConfigSchema?>(null) }
    var valuesMap by remember(item.filePath) { mutableStateOf<Map<String, String>>(emptyMap()) }
    var loading by remember(item.filePath) { mutableStateOf(true) }

    LaunchedEffect(item.filePath) {
        loading = true
        val loaded = withContext(Dispatchers.IO) {
            DmodSettingsEngine.loadSchema(gameDir, java.io.File(item.filePath))
        }
        schema = loaded
        valuesMap = loaded.values
        loading = false
    }

    val saveField: (DmodSettingField, String) -> Unit = { field, nextVal ->
        val activeSchema = schema
        if (activeSchema != null) {
            valuesMap = valuesMap + (field.key to nextVal)
            scope.launch(Dispatchers.IO) {
                DmodSettingsEngine.saveSetting(
                    gameDir = gameDir,
                    modId = activeSchema.modId,
                    key = field.key,
                    value = nextVal,
                    type = field.type,
                    dmodPath = item.filePath,
                )
            }
        }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.92f)
                .heightIn(max = 620.dp),
            shape = RoundedCornerShape(24.dp),
            color = GothicObsidian,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(18.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = schema?.displayName ?: item.title,
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = "Mod Configuration",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                    IconButton(onClick = onDismiss) {
                        Icon(Icons.Rounded.Close, contentDescription = "Close")
                    }
                }

                HorizontalDivider()

                if (loading) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 32.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        CircularProgressIndicator()
                    }
                } else {
                    val activeSchema = schema
                    if (activeSchema == null || activeSchema.fields.isEmpty()) {
                        Text(
                            text = "No configurable settings synced yet. If this .dmod registers options dynamically inside Minecraft, launch the game once and they will appear here automatically.",
                            style = MaterialTheme.typography.bodyMedium,
                            color = GothicMutedSilver,
                            modifier = Modifier.padding(vertical = 20.dp),
                        )
                    } else {
                        LazyColumn(
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f, fill = false),
                            verticalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            items(
                                items = activeSchema.fields,
                                key = { it.key },
                                contentType = { "dmod_setting_${it.type.name}" },
                            ) { field ->
                                val currentVal = valuesMap[field.key] ?: field.defaultValue
                                DmodSettingFieldRow(
                                    field = field,
                                    currentValue = currentVal,
                                    onCommitValue = { next -> saveField(field, next) },
                                )
                            }
                        }
                    }
                }

                HorizontalDivider()

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    TextButton(
                        enabled = schema != null && !loading,
                        onClick = {
                            val activeSchema = schema ?: return@TextButton
                            scope.launch {
                                val reset = withContext(Dispatchers.IO) {
                                    DmodSettingsEngine.resetDefaults(gameDir, activeSchema)
                                }
                                schema = reset
                                valuesMap = reset.values
                            }
                        },
                    ) {
                        Text("Reset Defaults")
                    }
                    FilledTonalButton(onClick = onDismiss) {
                        Text("Done")
                    }
                }
            }
        }
    }
}

@Composable
private fun DmodSettingFieldRow(
    field: DmodSettingField,
    currentValue: String,
    onCommitValue: (String) -> Unit,
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(16.dp),
        color = GothicSurface,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            when (field.type) {
                DmodSettingType.TOGGLE -> {
                    val checked = currentValue.equals("true", ignoreCase = true) || currentValue == "1"
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(field.label, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold)
                            if (field.description.isNotBlank()) {
                                Text(field.description, style = MaterialTheme.typography.bodySmall, color = GothicMutedSilver)
                            }
                        }
                        Spacer(modifier = Modifier.width(8.dp))
                        Switch(
                            checked = checked,
                            onCheckedChange = { next -> onCommitValue(next.toString()) },
                        )
                    }
                }

                DmodSettingType.INT_SLIDER -> {
                    val minF = field.min.toFloat()
                    val maxF = field.max.toFloat().coerceAtLeast(minF + 1f)
                    val parsed = (currentValue.toDoubleOrNull() ?: field.defaultValue.toDoubleOrNull() ?: field.min)
                        .toFloat()
                        .coerceIn(minF, maxF)
                    var localVal by remember(currentValue) { mutableStateOf(parsed) }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(field.label, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
                        Text("${localVal.roundToInt()}", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                    }
                    if (field.description.isNotBlank()) {
                        Text(field.description, style = MaterialTheme.typography.bodySmall, color = GothicMutedSilver)
                    }
                    Slider(
                        value = localVal,
                        onValueChange = { localVal = it },
                        onValueChangeFinished = { onCommitValue(localVal.roundToInt().toString()) },
                        valueRange = minF..maxF,
                    )
                }

                DmodSettingType.FLOAT_SLIDER -> {
                    val minF = field.min.toFloat()
                    val maxF = field.max.toFloat().coerceAtLeast(minF + 0.01f)
                    val parsed = (currentValue.toDoubleOrNull() ?: field.defaultValue.toDoubleOrNull() ?: field.min)
                        .toFloat()
                        .coerceIn(minF, maxF)
                    var localVal by remember(currentValue) { mutableStateOf(parsed) }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(field.label, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
                        Text(String.format(Locale.US, "%.2f", localVal), style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                    }
                    if (field.description.isNotBlank()) {
                        Text(field.description, style = MaterialTheme.typography.bodySmall, color = GothicMutedSilver)
                    }
                    Slider(
                        value = localVal,
                        onValueChange = { localVal = it },
                        onValueChangeFinished = { onCommitValue(String.format(Locale.US, "%.2f", localVal)) },
                        valueRange = minF..maxF,
                    )
                }

                DmodSettingType.SELECT -> {
                    Text(field.label, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold)
                    if (field.description.isNotBlank()) {
                        Text(field.description, style = MaterialTheme.typography.bodySmall, color = GothicMutedSilver)
                    }
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        items(
                            items = field.options,
                            key = { it },
                            contentType = { "dmod_select_chip" },
                        ) { option ->
                            FilterChip(
                                selected = currentValue == option,
                                onClick = { onCommitValue(option) },
                                label = { Text(option, maxLines = 1, softWrap = false) },
                            )
                        }
                    }
                }

                DmodSettingType.TEXT -> {
                    var localText by remember(currentValue) { mutableStateOf(currentValue) }
                    Text(field.label, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold)
                    if (field.description.isNotBlank()) {
                        Text(field.description, style = MaterialTheme.typography.bodySmall, color = GothicMutedSilver)
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        OutlinedTextField(
                            value = localText,
                            onValueChange = { localText = it },
                            singleLine = true,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(14.dp),
                        )
                        FilledTonalIconButton(onClick = { onCommitValue(localText) }) {
                            Icon(Icons.Rounded.Check, contentDescription = "Save")
                        }
                    }
                }

                DmodSettingType.COLOR -> {
                    var localHex by remember(currentValue) { mutableStateOf(currentValue) }
                    val swatchColors = remember {
                        listOf("#4FD8EB", "#6DD58C", "#FFB951", "#FF6B6B", "#D0BCFF", "#FFFFFF")
                    }
                    val parsedColor = remember(localHex) {
                        runCatching { Color(android.graphics.Color.parseColor(localHex)) }.getOrDefault(Color(0xFF4FD8EB))
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(field.label, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold)
                        Box(
                            modifier = Modifier
                                .size(22.dp)
                                .clip(CircleShape)
                                .background(parsedColor)
                                .border(1.dp, MaterialTheme.colorScheme.outline, CircleShape),
                        )
                    }
                    if (field.description.isNotBlank()) {
                        Text(field.description, style = MaterialTheme.typography.bodySmall, color = GothicMutedSilver)
                    }
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(
                            items = swatchColors,
                            key = { it },
                            contentType = { "dmod_color_swatch" },
                        ) { hex ->
                            val swatch = remember(hex) { Color(android.graphics.Color.parseColor(hex)) }
                            Box(
                                modifier = Modifier
                                    .size(28.dp)
                                    .clip(CircleShape)
                                    .background(swatch)
                                    .border(
                                        width = if (localHex.equals(hex, ignoreCase = true)) 2.5.dp else 1.dp,
                                        color = if (localHex.equals(hex, ignoreCase = true)) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outline,
                                        shape = CircleShape,
                                    )
                                    .clickable {
                                        localHex = hex
                                        onCommitValue(hex)
                                    },
                            )
                        }
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        OutlinedTextField(
                            value = localHex,
                            onValueChange = { localHex = it },
                            singleLine = true,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(14.dp),
                        )
                        FilledTonalIconButton(onClick = { onCommitValue(localHex) }) {
                            Icon(Icons.Rounded.Check, contentDescription = "Apply Color")
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ProfileTabContent(
    activeAccount: HorizonAccount?,
    accounts: List<HorizonAccount>,
    versionReady: Boolean,
    modsCount: Int,
    activeShader: String,
    onOpenCreateOfflineAccount: () -> Unit,
    onOpenMicrosoftComingSoon: () -> Unit,
    onSelectAccount: (String) -> Unit,
    onUpdateSkinModel: (String, String) -> Unit,
    onRemoveAccount: (String) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        if (activeAccount == null) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = HeroCardShape,
                color = GothicSurface,

                border = BorderStroke(1.dp, GothicBorder),
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(22.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Surface(
                        modifier = Modifier.size(72.dp),
                        shape = CircleShape,
                        color = MaterialTheme.colorScheme.secondaryContainer,
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                imageVector = Icons.Rounded.Person,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSecondaryContainer,
                                modifier = Modifier.size(36.dp),
                            )
                        }
                    }

                    Text(
                        text = "No accounts logged in",
                        style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                        color = MaterialTheme.colorScheme.onSurface,
                    )

                    Text(
                        text = "Create an Offline Java Account so Minecraft can read your profile and session.",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                        textAlign = TextAlign.Center,
                    )

                    Button(
                        onClick = onOpenCreateOfflineAccount,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(48.dp),
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.PersonAdd,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Text(
                            text = "Create Offline Account",
                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        )
                    }

                    OutlinedButton(
                        onClick = onOpenMicrosoftComingSoon,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(48.dp),
                        shape = RoundedCornerShape(16.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Lock,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Text(
                            text = "Login Microsoft Account (Coming Soon)",
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.SemiBold),
                        )
                    }
                }
            }
        } else {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = HeroCardShape,
                color = GothicSurface,

                border = BorderStroke(1.dp, GothicBorder),
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(18.dp),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                text = "@${activeAccount.name}",
                                style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.ExtraBold),
                                color = MaterialTheme.colorScheme.onSurface,
                            )
                            Spacer(modifier = Modifier.width(6.dp))
                            Icon(
                                imageVector = Icons.Rounded.Verified,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.size(18.dp),
                            )
                        }

                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            FilledTonalIconButton(
                                onClick = onOpenCreateOfflineAccount,
                                modifier = Modifier.size(36.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.PersonAdd,
                                    contentDescription = "Add Account",
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                            FilledTonalIconButton(
                                onClick = { onRemoveAccount(activeAccount.uuid) },
                                modifier = Modifier.size(36.dp),
                                colors = IconButtonDefaults.filledTonalIconButtonColors(
                                    containerColor = MaterialTheme.colorScheme.errorContainer,
                                    contentColor = MaterialTheme.colorScheme.onErrorContainer,
                                ),
                            ) {
                                Icon(
                                    imageVector = Icons.AutoMirrored.Rounded.Logout,
                                    contentDescription = "Log out",
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(74.dp)
                                .clip(CircleShape)
                                .border(3.dp, MaterialTheme.colorScheme.primary, CircleShape)
                                .background(MaterialTheme.colorScheme.primaryContainer),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = activeAccount.name.take(2).uppercase(Locale.US),
                                style = MaterialTheme.typography.headlineSmall.copy(fontWeight = FontWeight.ExtraBold),
                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                            )
                        }

                        Spacer(modifier = Modifier.width(12.dp))

                        Row(
                            modifier = Modifier.weight(1f),
                            horizontalArrangement = Arrangement.SpaceEvenly,
                        ) {
                            SocialCounterColumn(count = "0", label = "Friends")
                            SocialCounterColumn(count = "0", label = "Followers")
                            SocialCounterColumn(count = "0", label = "Following")
                        }
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                        Text(
                            text = "${activeAccount.name} • ${if (activeAccount.userType == "msa") "Microsoft Java Edition" else "Offline Java Edition"}",
                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        )
                        Text(
                            text = "UUID v3: ${activeAccount.dashedUuid}",
                            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        FilledTonalButton(
                            onClick = {
                                val nextModel = if (activeAccount.skinModel.startsWith("Classic")) {
                                    "Slim (Alex)"
                                } else {
                                    "Classic (Steve)"
                                }
                                onUpdateSkinModel(activeAccount.uuid, nextModel)
                            },
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(12.dp),
                        ) {
                            Text(activeAccount.skinModel.substringBefore(" "))
                        }

                        OutlinedButton(
                            onClick = onOpenMicrosoftComingSoon,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(12.dp),
                        ) {
                            Text("MS Login (Soon)")
                        }
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                StatBadgeCard(
                    modifier = Modifier.weight(1f),
                    label = "MC $HORIZON_MC_VERSION",
                    value = if (versionReady) "Ready" else "Not Setup",
                )
                StatBadgeCard(
                    modifier = Modifier.weight(1f),
                    label = "Mods",
                    value = "$modsCount",
                )
                StatBadgeCard(
                    modifier = Modifier.weight(1f),
                    label = "Shader",
                    value = activeShader.substringBefore(" "),
                )
            }

            if (accounts.size > 1) {
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = TileCardShape,
                    color = GothicObsidian,

                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Column(
                        modifier = Modifier.padding(14.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Text(
                            text = "Saved Accounts",
                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                        )
                        accounts.forEach { acc ->
                            val isSelected = acc.uuid == activeAccount.uuid
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(10.dp))
                                    .clickable { onSelectAccount(acc.uuid) }
                                    .padding(vertical = 6.dp, horizontal = 8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Text(
                                    text = acc.name,
                                    style = MaterialTheme.typography.bodyMedium.copy(
                                        fontWeight = if (isSelected) FontWeight.Bold else FontWeight.Normal,
                                    ),
                                )
                                if (isSelected) {
                                    Text(
                                        text = "Active",
                                        style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SocialCounterColumn(count: String, label: String) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Text(
            text = count,
            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.ExtraBold),
            color = MaterialTheme.colorScheme.onSurface,
        )
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = GothicMutedSilver,
        )
    }
}

@Composable
private fun StatBadgeCard(modifier: Modifier = Modifier, label: String, value: String) {
    Surface(
        modifier = modifier,
        shape = TileCardShape,
        color = GothicObsidian,

        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Column(
            modifier = Modifier.padding(vertical = 12.dp, horizontal = 8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text(
                text = value,
                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                color = MaterialTheme.colorScheme.primary,
                maxLines = 1,
            )
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                color = GothicMutedSilver,
            )
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun SettingsTabContent(
    activeAccount: HorizonAccount?,
    accounts: List<HorizonAccount>,
    modsCount: Int,
    activeShader: String,
    onOpenCreateOfflineAccount: () -> Unit,
    onOpenMicrosoftComingSoon: () -> Unit,
    onSelectAccount: (String) -> Unit,
    onUpdateSkinModel: (String, String) -> Unit,
    onRemoveAccount: (String) -> Unit,
    activeCategory: SettingsCategory?,
    onSelectCategory: (SettingsCategory?) -> Unit,
    gpuInfo: DeviceGpuInfo,
    settings: HorizonSettings,
    onUpdateSettings: (HorizonSettings) -> Unit,
    smartMemory: HorizonEngine.Companion.SmartMemoryProfile,
    globalTouchSettings: GlobalTouchSettings,
    availableControlLayouts: List<TouchControlLayout>,
    onUpdateTouchSettings: (GlobalTouchSettings) -> Unit,
    onOpenControlEditorDialog: () -> Unit,
    onOpenVerifyDialog: () -> Unit,
    onOpenWhatsNewDialog: () -> Unit,
    onOpenSafFiles: () -> Unit,
    onOpenCrashInspector: () -> Unit,
    onOpenDiagnostics: () -> Unit,
    onReverifyGameFiles: () -> Unit,
    customDrivers: List<String>,
    hasCustomSkin: Boolean,
    onImportDriverZip: () -> Unit,
    onDeleteDriver: (String) -> Unit,
    onImportSkinPng: () -> Unit,
) {
    val context = LocalContext.current
    val cpuCores = remember { Runtime.getRuntime().availableProcessors().coerceAtLeast(1) }

    val settingsSlideSpec = MaterialTheme.motionScheme.defaultSpatialSpec<IntOffset>()
    val settingsFadeInSpec = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    val settingsFadeOutSpec = MaterialTheme.motionScheme.fastEffectsSpec<Float>()
    AnimatedContent(
        targetState = activeCategory,
        modifier = Modifier.fillMaxSize(),
        transitionSpec = {
            if (targetState != null) {
                (slideInHorizontally(settingsSlideSpec) { it / 6 } + fadeIn(settingsFadeInSpec)) togetherWith
                    fadeOut(settingsFadeOutSpec)
            } else {
                (slideInHorizontally(settingsSlideSpec) { -it / 6 } + fadeIn(settingsFadeInSpec)) togetherWith
                    fadeOut(settingsFadeOutSpec)
            }
        },
        label = "settings_category_transition",
    ) { category ->
        if (category == null) {
            val categoryBadges = mapOf(
                SettingsCategory.CONTROLS to globalTouchSettings.activeLayoutName,
                SettingsCategory.GRAPHICS to (if (settings.customDriverName != "System Default") settings.customDriverName else if (settings.targetFps <= 0) "Uncapped" else "${settings.targetFps} FPS"),
                SettingsCategory.CULLING to (if (settings.gpuCulling) "GPU Early-Z" else "Leaf ${settings.leafCulling}"),
                SettingsCategory.MEMORY to (if (settings.autoSmartRam) "Auto • ${settings.memoryMb} MB" else "${settings.memoryMb} MB"),
                SettingsCategory.STORAGE to "SAF Ready",
                SettingsCategory.APPEARANCE to when (settings.themeMode) {
                    "material_you" -> "Material You"
                    "custom" -> "Custom ${settings.customAccentHex}"
                    else -> "Main"
                },
                SettingsCategory.ABOUT to "v${UpdateManager.getCurrentVersionName(context)}",
            )
            val orderedCategories = listOf(
                "Gameplay & Display" to listOf(
                    SettingsCategory.CONTROLS,
                    SettingsCategory.GRAPHICS,
                    SettingsCategory.CULLING,
                    SettingsCategory.MEMORY,
                ),
                "Storage, Logs & App" to listOf(
                    SettingsCategory.STORAGE,
                    SettingsCategory.APPEARANCE,
                    SettingsCategory.ABOUT,
                ),
            )
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                var profileExpanded by remember { mutableStateOf(false) }
                Card(
                    shape = HeroCardShape,
                    colors = CardDefaults.cardColors(
                        containerColor = GothicSurface,
                    ),
                    modifier = Modifier
                        .fillMaxWidth()
                        .animateContentSize(MaterialTheme.motionScheme.defaultSpatialSpec()),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { profileExpanded = !profileExpanded },
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                                modifier = Modifier.weight(1f),
                            ) {
                                MinecraftHeadAvatar(
                                    account = activeAccount,
                                    size = 46.dp,
                                )
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = activeAccount?.name ?: "No Account Selected",
                                        style = MaterialTheme.typography.titleMedium,
                                        fontWeight = FontWeight.Bold,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = "${if (activeAccount?.userType == "msa") "Microsoft" else "Offline"} • ${activeAccount?.skinModel ?: "Classic"} • ${if (activeAccount?.userType == "msa") "Official Skin" else if (hasCustomSkin) "Custom Skin" else "Default Skin"} • $modsCount mods",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothicMutedSilver,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                            FilledTonalButton(
                                onClick = { ProfileManagerActivity.launch(context, startMsaLogin = false) },
                                shape = RoundedCornerShape(12.dp),
                            ) {
                                Text("3D Studio", maxLines = 1, softWrap = false)
                            }
                        }
                        if (profileExpanded) {
                            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.5f))
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = "Custom Offline Skin (.png)",
                                        style = MaterialTheme.typography.labelLarge,
                                        fontWeight = FontWeight.SemiBold,
                                        color = MaterialTheme.colorScheme.onSurface,
                                    )
                                    Text(
                                        text = if (hasCustomSkin) "Saved as horizon-skin.png" else "Import a 64x64 Minecraft skin texture",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = GothicMutedSilver,
                                    )
                                }
                                FilledTonalButton(
                                    onClick = onImportSkinPng,
                                    shape = RoundedCornerShape(12.dp),
                                ) {
                                    Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(16.dp))
                                    Spacer(modifier = Modifier.width(4.dp))
                                    Text(if (hasCustomSkin) "Replace" else "Import PNG", maxLines = 1, softWrap = false)
                                }
                            }
                            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.4f))
                            Text(
                                text = "Accounts & Skin Model",
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = FontWeight.SemiBold,
                                color = MaterialTheme.colorScheme.primary,
                            )
                            accounts.forEach { acc ->
                                val isSelected = acc.uuid == activeAccount?.uuid
                                Surface(
                                    shape = SquircleShape,
                                    color = if (isSelected) MaterialTheme.colorScheme.secondaryContainer else GothicObsidian,
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clickable { onSelectAccount(acc.uuid) },
                                ) {
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(horizontal = 12.dp, vertical = 8.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text(
                                                text = acc.name,
                                                style = MaterialTheme.typography.bodyMedium,
                                                fontWeight = if (isSelected) FontWeight.Bold else FontWeight.Medium,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                            Text(
                                                text = "${if (acc.userType == "msa") "Microsoft" else "Offline"} • ${acc.skinModel}",
                                                style = MaterialTheme.typography.labelSmall,
                                                color = GothicMutedSilver,
                                            )
                                        }
                                        Row(verticalAlignment = Alignment.CenterVertically) {
                                            TextButton(
                                                onClick = {
                                                    val nextSkin = if (acc.skinModel == "slim") "classic" else "slim"
                                                    onUpdateSkinModel(acc.uuid, nextSkin)
                                                },
                                            ) {
                                                Text(if (acc.skinModel == "slim") "Slim" else "Classic", maxLines = 1, softWrap = false)
                                            }
                                            IconButton(onClick = { onRemoveAccount(acc.uuid) }) {
                                                Icon(Icons.Rounded.DeleteOutline, contentDescription = "Remove")
                                            }
                                        }
                                    }
                                }
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Button(
                                    onClick = onOpenCreateOfflineAccount,
                                    modifier = Modifier.weight(1f),
                                    shape = RoundedCornerShape(12.dp),
                                ) {
                                    Icon(Icons.Rounded.PersonAdd, contentDescription = null, modifier = Modifier.size(16.dp))
                                    Spacer(modifier = Modifier.width(6.dp))
                                    Text("Add Offline", maxLines = 1, softWrap = false)
                                }
                                OutlinedButton(
                                    onClick = onOpenMicrosoftComingSoon,
                                    modifier = Modifier.weight(1f),
                                    shape = RoundedCornerShape(12.dp),
                                ) {
                                    Icon(Icons.Rounded.Verified, contentDescription = null, modifier = Modifier.size(16.dp))
                                    Spacer(modifier = Modifier.width(6.dp))
                                    Text("Microsoft", maxLines = 1, softWrap = false)
                                }
                            }
                        }
                    }
                }

                Surface(
                    onClick = onOpenDiagnostics,
                    modifier = Modifier.fillMaxWidth(),
                    shape = TileCardShape,
                    color = MaterialTheme.colorScheme.secondaryContainer,
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                            modifier = Modifier.weight(1f),
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Speed,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onSecondaryContainer,
                            )
                            Column {
                                Text(
                                    text = "Full Diagnostics & Performance Report",
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.Bold,
                                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                                )
                                Text(
                                    text = "Hardware, GPU, RAM headroom, active mods & log timings",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSecondaryContainer.copy(alpha = 0.8f),
                                )
                            }
                        }
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSecondaryContainer,
                        )
                    }
                }

                orderedCategories.forEach { (sectionTitle, cats) ->
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text(
                            text = sectionTitle,
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(horizontal = 6.dp),
                        )
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = HeroCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(modifier = Modifier.fillMaxWidth()) {
                                cats.forEachIndexed { idx, cat ->
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .clickable { onSelectCategory(cat) }
                                            .padding(horizontal = 16.dp, vertical = if (settings.compactDensity) 12.dp else 15.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Surface(
                                            modifier = Modifier.size(42.dp),
                                            shape = SquircleShape,
                                            color = MaterialTheme.colorScheme.secondaryContainer,
                                        ) {
                                            Box(contentAlignment = Alignment.Center) {
                                                Icon(
                                                    imageVector = cat.icon,
                                                    contentDescription = cat.title,
                                                    tint = MaterialTheme.colorScheme.onSecondaryContainer,
                                                    modifier = Modifier.size(21.dp),
                                                )
                                            }
                                        }
                                        Spacer(modifier = Modifier.width(14.dp))
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text(
                                                text = cat.title,
                                                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                                color = MaterialTheme.colorScheme.onSurface,
                                            )
                                            Spacer(modifier = Modifier.height(2.dp))
                                            Text(
                                                text = cat.subtitle,
                                                style = MaterialTheme.typography.bodySmall,
                                                color = GothicMutedSilver,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                        Spacer(modifier = Modifier.width(8.dp))
                                        Surface(
                                            shape = RoundedCornerShape(50),
                                            color = GothicSurfaceElevated,
                                        ) {
                                            Text(
                                                text = categoryBadges[cat] ?: "",
                                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                                color = MaterialTheme.colorScheme.primary,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                        Spacer(modifier = Modifier.width(4.dp))
                                        Icon(
                                            imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                                            contentDescription = null,
                                            tint = GothicMutedSilver,
                                        )
                                    }
                                    if (idx < cats.lastIndex) {
                                        HorizontalDivider(
                                            modifier = Modifier.padding(start = 72.dp, end = 16.dp),
                                            color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.45f),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
                Surface(
                    onClick = onOpenWhatsNewDialog,
                    modifier = Modifier.fillMaxWidth(),
                    shape = TileCardShape,
                    color = GothicObsidian,

                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Surface(
                            modifier = Modifier.size(42.dp),
                            shape = SquircleShape,
                            color = MaterialTheme.colorScheme.primaryContainer,
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.NewReleases,
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.primary,
                                )
                            }
                        }
                        Spacer(modifier = Modifier.width(14.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = "Release Notes",
                                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                color = MaterialTheme.colorScheme.onSurface,
                            )
                            Spacer(modifier = Modifier.height(2.dp))
                            Text(
                                text = "GitHub release changelog for this version",
                                style = MaterialTheme.typography.bodySmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Spacer(modifier = Modifier.width(8.dp))
                        Surface(
                            shape = RoundedCornerShape(50),
                            color = MaterialTheme.colorScheme.primaryContainer,
                        ) {
                            Text(
                                text = "v${UpdateManager.getCurrentVersionName(LocalContext.current)}",
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Spacer(modifier = Modifier.width(4.dp))
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                            contentDescription = null,
                            tint = GothicMutedSilver,
                        )
                    }
                }
                Spacer(modifier = Modifier.height(28.dp))
            }
        } else {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = TileCardShape,
                    color = GothicObsidian,

                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 10.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        FilledTonalIconButton(onClick = { onSelectCategory(null) }) {
                            Icon(
                                imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                                contentDescription = "Back to Settings",
                            )
                        }
                        Spacer(modifier = Modifier.width(10.dp))
                        Surface(
                            modifier = Modifier.size(36.dp),
                            shape = SquircleShape,
                            color = MaterialTheme.colorScheme.primaryContainer,
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = category.icon,
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.onPrimaryContainer,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                        Spacer(modifier = Modifier.width(10.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = category.title,
                                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                            )
                            Text(
                                text = category.subtitle,
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }

                when (category) {
                    SettingsCategory.GRAPHICS -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Text(
                                    text = "Graphics API",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                val apiChoices = buildList {
                                    add(
                                        Triple(
                                            "auto",
                                            "Auto",
                                            "Uses ${if (gpuInfo.vulkanSupported) gpuInfo.vulkanVersionLabel else gpuInfo.openGlEsVersionLabel} with fallback",
                                        ),
                                    )
                                    if (gpuInfo.vulkanSupported) {
                                        add(
                                            Triple(
                                                "vulkan",
                                                gpuInfo.vulkanVersionLabel,
                                                "Native hardware Vulkan backend detected on this device",
                                            ),
                                        )
                                    }
                                    add(
                                        Triple(
                                            "opengl",
                                            gpuInfo.openGlEsVersionLabel,
                                            "OpenGL ES backend for compatibility",
                                        ),
                                    )
                                }
                                apiChoices.forEach { (key, label, desc) ->
                                    val selected = settings.graphicsApi == key
                                    Surface(
                                        onClick = { onUpdateSettings(settings.copy(graphicsApi = key)) },
                                        shape = RoundedCornerShape(14.dp),
                                        color = if (selected) {
                                            MaterialTheme.colorScheme.primaryContainer
                                        } else {
                                            GothicSurface
                                        },
                                    ) {
                                        Row(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .padding(horizontal = 14.dp, vertical = 10.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                        ) {
                                            Column(modifier = Modifier.weight(1f)) {
                                                Text(
                                                    text = label,
                                                    style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Bold),
                                                )
                                                Text(
                                                    text = desc,
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = GothicMutedSilver,
                                                )
                                            }
                                            if (selected) {
                                                Icon(
                                                    imageVector = Icons.Rounded.CheckCircle,
                                                    contentDescription = null,
                                                    tint = MaterialTheme.colorScheme.primary,
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = "Custom Vulkan Driver (.zip)",
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        )
                                        Text(
                                            text = "Load PanVK, Turnip, or custom Vulkan ICD driver packages",
                                            style = MaterialTheme.typography.labelSmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                    FilledTonalButton(
                                        onClick = onImportDriverZip,
                                        shape = RoundedCornerShape(12.dp),
                                    ) {
                                        Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(16.dp))
                                        Spacer(modifier = Modifier.width(4.dp))
                                        Text("Import ZIP", maxLines = 1, softWrap = false)
                                    }
                                }

                                val allDriverNames = (listOf("System Default") + customDrivers).distinct()
                                allDriverNames.forEach { drv ->
                                    val isSel = settings.customDriverName == drv
                                    Surface(
                                        onClick = { onUpdateSettings(settings.copy(customDriverName = drv)) },
                                        shape = RoundedCornerShape(14.dp),
                                        color = if (isSel) {
                                            MaterialTheme.colorScheme.secondaryContainer
                                        } else {
                                            GothicSurface
                                        },
                                    ) {
                                        Row(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .padding(horizontal = 14.dp, vertical = 10.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                        ) {
                                            Column(modifier = Modifier.weight(1f)) {
                                                Text(
                                                    text = drv,
                                                    style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Bold),
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                )
                                                Text(
                                                    text = if (drv == "System Default") "Built-in device GPU driver" else "Custom imported Vulkan ICD",
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = GothicMutedSilver,
                                                )
                                            }
                                            Row(verticalAlignment = Alignment.CenterVertically) {
                                                if (isSel) {
                                                    Icon(
                                                        imageVector = Icons.Rounded.CheckCircle,
                                                        contentDescription = null,
                                                        tint = MaterialTheme.colorScheme.primary,
                                                    )
                                                }
                                                if (drv != "System Default") {
                                                    IconButton(onClick = { onDeleteDriver(drv) }) {
                                                        Icon(
                                                            imageVector = Icons.Rounded.DeleteOutline,
                                                            contentDescription = "Delete driver",
                                                        )
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Text(
                                    text = "Target Frame Rate",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf(30, 60, 90, 120, 0).forEach { fps ->
                                        FilterChip(
                                            selected = settings.targetFps == fps,
                                            onClick = {
                                                val nextPresent = if (fps == 0 && settings.presentMode == "immediate") "vsync" else settings.presentMode
                                                onUpdateSettings(settings.copy(targetFps = fps, presentMode = nextPresent))
                                            },
                                            label = { Text(if (fps == 0) "Uncapped" else "$fps FPS") },
                                        )
                                    }
                                }

                                Text(
                                    text = "Swapchain Present Mode",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf("vsync" to "VSync", "mailbox" to "Mailbox", "immediate" to "Immediate").forEach { (k, l) ->
                                        FilterChip(
                                            selected = settings.presentMode == k,
                                            onClick = { onUpdateSettings(settings.copy(presentMode = k)) },
                                            label = { Text(l) },
                                        )
                                    }
                                }

                                Text(
                                    text = "Frame Pacing",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf("efficient" to "Efficient", "low_latency" to "Low Latency", "throughput" to "Max Throughput").forEach { (k, l) ->
                                        FilterChip(
                                            selected = settings.framePacing == k,
                                            onClick = { onUpdateSettings(settings.copy(framePacing = k)) },
                                            label = { Text(l) },
                                        )
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Resolution Scale",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${settings.resolutionScale}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.resolutionScale.toFloat(),
                                    onValueChange = {
                                        val s = ((it / 5f).roundToInt() * 5).coerceIn(50, 125)
                                        onUpdateSettings(settings.copy(resolutionScale = s))
                                    },
                                    valueRange = 50f..125f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Render Distance",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${settings.renderDistance} chunks",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.renderDistance.toFloat(),
                                    onValueChange = {
                                        onUpdateSettings(settings.copy(renderDistance = it.roundToInt().coerceIn(2, 24)))
                                    },
                                    valueRange = 2f..24f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Simulation Distance",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${settings.simulationDistance} chunks",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.simulationDistance.toFloat().coerceIn(2f, 16f),
                                    onValueChange = {
                                        onUpdateSettings(settings.copy(simulationDistance = it.roundToInt().coerceIn(2, 16)))
                                    },
                                    valueRange = 2f..16f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Distant LOD Chunks",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = if (settings.lodDistance == 0) "Off" else "${settings.lodDistance} chunks",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.lodDistance.toFloat(),
                                    onValueChange = {
                                        val v = ((it / 8f).roundToInt() * 8).coerceIn(0, 128)
                                        onUpdateSettings(settings.copy(lodDistance = v))
                                    },
                                    valueRange = 0f..128f,
                                )

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Text(
                                    text = "Display Aspect Ratio",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf("Fullscreen", "16:9", "16:10", "4:3", "21:9").forEach { preset ->
                                        FilterChip(
                                            selected = settings.windowAspectPreset == preset,
                                            onClick = { onUpdateSettings(settings.copy(windowAspectPreset = preset)) },
                                            label = { Text(preset) },
                                        )
                                    }
                                }
                            }
                        }

                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "Stretch Viewport to Fullscreen",
                            subtitle = "Stretch non-native aspect ratios edge to edge",
                            checked = settings.stretchToFullscreen,
                            onCheckedChange = { onUpdateSettings(settings.copy(stretchToFullscreen = it)) },
                        )
                    }

                    SettingsCategory.CONTROLS -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = HeroCardShape,
                            color = MaterialTheme.colorScheme.primaryContainer,
                        ) {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(18.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                                ) {
                                    Surface(
                                        modifier = Modifier.size(44.dp),
                                        shape = CircleShape,
                                        color = MaterialTheme.colorScheme.primary,
                                    ) {
                                        Box(contentAlignment = Alignment.Center) {
                                            Icon(
                                                imageVector = Icons.Rounded.Gamepad,
                                                contentDescription = null,
                                                tint = MaterialTheme.colorScheme.onPrimary,
                                            )
                                        }
                                    }
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = "Control Editor",
                                            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.ExtraBold),
                                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                                        )
                                        Text(
                                            text = "Active: ${globalTouchSettings.activeLayoutName} • Saved in SAF Touch_Controls/",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                                        )
                                    }
                                }

                                Button(
                                    onClick = onOpenControlEditorDialog,
                                    modifier = Modifier.fillMaxWidth(),
                                    shape = RoundedCornerShape(14.dp),
                                    colors = ButtonDefaults.buttonColors(
                                        containerColor = MaterialTheme.colorScheme.primary,
                                        contentColor = MaterialTheme.colorScheme.onPrimary,
                                    ),
                                ) {
                                    Icon(Icons.Rounded.Tune, contentDescription = null, modifier = Modifier.size(18.dp))
                                    Spacer(modifier = Modifier.width(8.dp))
                                    Text("Open Control Editor", fontWeight = FontWeight.Bold)
                                }
                            }
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Text(
                                    text = "Active Control Layout",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    availableControlLayouts.forEach { layout ->
                                        val isSel = globalTouchSettings.activeLayoutName.equals(layout.name, ignoreCase = true)
                                        FilterChip(
                                            selected = isSel,
                                            onClick = {
                                                onUpdateTouchSettings(globalTouchSettings.copy(activeLayoutName = layout.name))
                                            },
                                            label = { Text(layout.name) },
                                        )
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Sensitivity",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${globalTouchSettings.sensitivityPercent}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = globalTouchSettings.sensitivityPercent.toFloat(),
                                    onValueChange = { v ->
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(sensitivityPercent = v.roundToInt().coerceIn(10, 300)),
                                        )
                                    },
                                    valueRange = 10f..300f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Control Size",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${globalTouchSettings.controlSizePercent}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = globalTouchSettings.controlSizePercent.toFloat(),
                                    onValueChange = { v ->
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(controlSizePercent = v.roundToInt().coerceIn(50, 150)),
                                        )
                                    },
                                    valueRange = 50f..150f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Control Opacity",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${globalTouchSettings.controlOpacityPercent}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = globalTouchSettings.controlOpacityPercent.toFloat(),
                                    onValueChange = { v ->
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(controlOpacityPercent = v.roundToInt().coerceIn(10, 100)),
                                        )
                                    },
                                    valueRange = 10f..100f,
                                )
                            }
                        }

                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "Inverted Y",
                            subtitle = "Invert vertical camera look movement",
                            checked = globalTouchSettings.invertedY,
                            onCheckedChange = { inv ->
                                onUpdateTouchSettings(globalTouchSettings.copy(invertedY = inv))
                            },
                        )

                        SettingsToggleRow(
                            icon = Icons.Rounded.TouchApp,
                            title = "Touch Tap Gestures",
                            subtitle = "Tap screen to Right-Click (place/use) • Hold to Left-Click (break)",
                            checked = globalTouchSettings.tapGesturesEnabled,
                            onCheckedChange = { enabled ->
                                onUpdateTouchSettings(globalTouchSettings.copy(tapGesturesEnabled = enabled))
                            },
                        )

                        val pointerScope = rememberCoroutineScope()
                        val customPointerLauncher = rememberLauncherForActivityResult(
                            contract = ActivityResultContracts.OpenDocument(),
                        ) { uri ->
                            if (uri != null) {
                                pointerScope.launch {
                                    val savedPath = withContext(Dispatchers.IO) {
                                        TouchControlsManager.saveCustomPointerPng(context, uri)
                                    }
                                    if (!savedPath.isNullOrBlank()) {
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(
                                                pointerStyle = "custom_png",
                                                customPointerPath = savedPath,
                                            ),
                                        )
                                        Toast.makeText(context, "Custom pointer PNG imported", Toast.LENGTH_SHORT).show()
                                    } else {
                                        Toast.makeText(context, "Failed to import custom pointer PNG", Toast.LENGTH_SHORT).show()
                                    }
                                }
                            }
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Text(
                                    text = "Virtual Mouse Pointer",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                val pointerStyles = listOf(
                                    "diamond_arrow" to "Diamond Arrow",
                                    "classic_arrow" to "Classic Arrow",
                                    "dot_ring" to "Dot Ring",
                                    "pixel_crosshair" to "Pixel Crosshair",
                                    "minecraft_cross" to "MC Cross",
                                    "custom_png" to "Custom PNG",
                                )
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    pointerStyles.forEach { (styleKey, styleLabel) ->
                                        FilterChip(
                                            selected = globalTouchSettings.pointerStyle.equals(styleKey, ignoreCase = true),
                                            onClick = {
                                                onUpdateTouchSettings(globalTouchSettings.copy(pointerStyle = styleKey))
                                            },
                                            label = { Text(styleLabel) },
                                        )
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Pointer Size",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${globalTouchSettings.pointerSizePercent}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = globalTouchSettings.pointerSizePercent.coerceIn(50, 200).toFloat(),
                                    onValueChange = { v ->
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(pointerSizePercent = v.roundToInt().coerceIn(50, 200)),
                                        )
                                    },
                                    valueRange = 50f..200f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Pointer Opacity",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${globalTouchSettings.pointerOpacityPercent}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = globalTouchSettings.pointerOpacityPercent.coerceIn(25, 100).toFloat(),
                                    onValueChange = { v ->
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(pointerOpacityPercent = v.roundToInt().coerceIn(25, 100)),
                                        )
                                    },
                                    valueRange = 25f..100f,
                                )

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Pointer Speed",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${globalTouchSettings.pointerSpeedPercent}%",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = globalTouchSettings.pointerSpeedPercent.coerceIn(30, 250).toFloat(),
                                    onValueChange = { v ->
                                        onUpdateTouchSettings(
                                            globalTouchSettings.copy(pointerSpeedPercent = v.roundToInt().coerceIn(30, 250)),
                                        )
                                    },
                                    valueRange = 30f..250f,
                                )

                                Text(
                                    text = "Pointer Color",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                val pointerColors = listOf(
                                    "#FFFFFF",
                                    "#00E5FF",
                                    "#FFD740",
                                    "#FF5252",
                                    "#69F0AE",
                                    "#E040FB",
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    pointerColors.forEach { hex ->
                                        val swatchColor = runCatching {
                                            Color(android.graphics.Color.parseColor(hex))
                                        }.getOrDefault(Color.White)
                                        val isSelected = globalTouchSettings.pointerColorHex.equals(hex, ignoreCase = true)
                                        Box(
                                            modifier = Modifier
                                                .size(36.dp)
                                                .clip(CircleShape)
                                                .background(swatchColor)
                                                .border(
                                                    width = if (isSelected) 3.dp else 1.dp,
                                                    color = if (isSelected) {
                                                        MaterialTheme.colorScheme.primary
                                                    } else {
                                                        MaterialTheme.colorScheme.outline
                                                    },
                                                    shape = CircleShape,
                                                )
                                                .clickable {
                                                    onUpdateTouchSettings(globalTouchSettings.copy(pointerColorHex = hex))
                                                },
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            if (isSelected) {
                                                Icon(
                                                    imageVector = Icons.Rounded.Check,
                                                    contentDescription = null,
                                                    tint = if (hex == "#FFFFFF" || hex == "#FFD740" || hex == "#69F0AE") {
                                                        Color.Black
                                                    } else {
                                                        Color.White
                                                    },
                                                    modifier = Modifier.size(18.dp),
                                                )
                                            }
                                        }
                                    }
                                }

                                FilledTonalButton(
                                    onClick = { customPointerLauncher.launch(arrayOf("image/png")) },
                                    modifier = Modifier.fillMaxWidth(),
                                    shape = RoundedCornerShape(14.dp),
                                ) {
                                    Icon(Icons.Rounded.FileUpload, contentDescription = null, modifier = Modifier.size(18.dp))
                                    Spacer(modifier = Modifier.width(8.dp))
                                    Text("Import Custom PNG", fontWeight = FontWeight.Bold)
                                }
                            }
                        }

                        val settingsInputDetector = remember(context) { HardwareInputDetector(context) }
                        DisposableEffect(settingsInputDetector) {
                            settingsInputDetector.start()
                            onDispose { settingsInputDetector.stop() }
                        }
                        val settingsHardwareState by settingsInputDetector.state.collectAsState()
                        var gamepadSettingsState by remember { mutableStateOf(GamepadConfigStore.loadSettings(context)) }
                        var settingsCalibratingGamepad by remember { mutableStateOf<DetectedGamepad?>(null) }

                        GamepadAndKbmSettingsSection(
                            context = context,
                            hardwareState = settingsHardwareState,
                            gamepadSettings = gamepadSettingsState,
                            onUpdateGamepadSettings = { updated ->
                                gamepadSettingsState = updated
                                GamepadConfigStore.saveSettings(context, updated)
                            },
                            onRequestCalibrate = { gp ->
                                settingsCalibratingGamepad = gp
                            },
                        )

                        settingsCalibratingGamepad?.let { gp ->
                            ControllerCalibrationDialog(
                                context = context,
                                gamepad = gp,
                                onCompleted = {
                                    settingsCalibratingGamepad = null
                                    Toast.makeText(context, "Controller calibrated: ${gp.name}", Toast.LENGTH_SHORT).show()
                                },
                                onSkipped = {
                                    settingsCalibratingGamepad = null
                                },
                            )
                        }
                    }

                    SettingsCategory.CULLING -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Text(
                                    text = "Leaf Culling Mode",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf("off" to "Off", "hollow" to "Hollow", "solid_aggressive" to "Aggressive").forEach { (k, l) ->
                                        FilterChip(
                                            selected = settings.leafCulling == k,
                                            onClick = { onUpdateSettings(settings.copy(leafCulling = k)) },
                                            label = { Text(l) },
                                        )
                                    }
                                }

                                Text(
                                    text = "Particle Culling",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf("off" to "Off", "sync" to "Sync", "async" to "Async").forEach { (k, l) ->
                                        FilterChip(
                                            selected = settings.particleCulling == k,
                                            onClick = { onUpdateSettings(settings.copy(particleCulling = k)) },
                                            label = { Text(l) },
                                        )
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Text(
                                    text = "Chunk Updates per Frame",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf(1, 2, 4, 8).forEach { n ->
                                        FilterChip(
                                            selected = settings.chunkUpdates == n,
                                            onClick = { onUpdateSettings(settings.copy(chunkUpdates = n)) },
                                            label = { Text("$n / frame") },
                                        )
                                    }
                                }

                                Text(
                                    text = "GPU Texture Budget",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf(64, 128, 256, 512).forEach { mib ->
                                        FilterChip(
                                            selected = settings.textureBudgetMiB == mib,
                                            onClick = { onUpdateSettings(settings.copy(textureBudgetMiB = mib)) },
                                            label = { Text("$mib MiB") },
                                        )
                                    }
                                }

                                Text(
                                    text = "Mesh Upload Budget",
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf(256, 512, 1024).forEach { kib ->
                                        FilterChip(
                                            selected = settings.uploadBudgetKiB == kib,
                                            onClick = { onUpdateSettings(settings.copy(uploadBudgetKiB = kib)) },
                                            label = { Text("$kib KiB") },
                                        )
                                    }
                                }
                            }
                        }

                        SettingsToggleRow(
                            icon = Icons.Rounded.Speed,
                            title = "GPU Frustum Culling",
                            subtitle = "Skip off-screen chunk sections on the GPU",
                            checked = settings.gpuCulling,
                            onCheckedChange = { onUpdateSettings(settings.copy(gpuCulling = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Layers,
                            title = "Cave Culling",
                            subtitle = "Skip underground geometry when above ground",
                            checked = settings.caveCulling,
                            onCheckedChange = { onUpdateSettings(settings.copy(caveCulling = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Bolt,
                            title = "Entity Culling",
                            subtitle = "Skip occluded mobs and block-entities",
                            checked = settings.entityCulling,
                            onCheckedChange = { onUpdateSettings(settings.copy(entityCulling = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.AutoAwesome,
                            title = "Batch Translucent Geometry",
                            subtitle = "Merge water, glass & ice draw calls",
                            checked = settings.batchTranslucent,
                            onCheckedChange = { onUpdateSettings(settings.copy(batchTranslucent = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Layers,
                            title = "Opaque Ice",
                            subtitle = "Render ice blocks as opaque for faster fill rate",
                            checked = settings.opaqueIce,
                            onCheckedChange = { onUpdateSettings(settings.copy(opaqueIce = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.AutoAwesome,
                            title = "Animated Textures",
                            subtitle = "Animate water, lava, portal & fire textures",
                            checked = settings.animatedTextures,
                            onCheckedChange = { onUpdateSettings(settings.copy(animatedTextures = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "Render Sky",
                            subtitle = "Draw sky dome, sun, moon & clouds",
                            checked = settings.skyEnabled,
                            onCheckedChange = { onUpdateSettings(settings.copy(skyEnabled = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "Render Fog",
                            subtitle = "Smooth atmospheric distance & biome fog",
                            checked = settings.fogEnabled,
                            onCheckedChange = { onUpdateSettings(settings.copy(fogEnabled = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "Render Weather",
                            subtitle = "Draw rain & snow precipitation passes",
                            checked = settings.weatherEnabled,
                            onCheckedChange = { onUpdateSettings(settings.copy(weatherEnabled = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Bolt,
                            title = "Shadow Cache",
                            subtitle = "Reuse shadow map frames for higher shader FPS",
                            checked = settings.shadowCache,
                            onCheckedChange = { onUpdateSettings(settings.copy(shadowCache = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "Water Reflections & Specular",
                            subtitle = "Animated water normal ripples, sky Fresnel reflection & sun glints",
                            checked = settings.shaderWaterReflections,
                            onCheckedChange = { onUpdateSettings(settings.copy(shaderWaterReflections = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Tune,
                            title = "FXAA Anti-Aliasing",
                            subtitle = "Fast edge smoothing pass",
                            checked = settings.fxaa,
                            onCheckedChange = { onUpdateSettings(settings.copy(fxaa = it)) },
                        )
                    }

                    SettingsCategory.MEMORY -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Text(
                                    text = smartMemory.tierLabel,
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = MaterialTheme.colorScheme.primary,
                                )
                                Text(
                                    text = "Device Total RAM: ${smartMemory.totalDeviceRamMb} MB • Available Now: ${smartMemory.availableRamMb} MB • Recommended Heap: ${smartMemory.recommendedAllocMb} MB",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = GothicMutedSilver,
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = "Auto Smart RAM (Real-Time)",
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        )
                                        Text(
                                            text = "Automatically tunes heap to ${smartMemory.recommendedAllocMb} MB before every launch",
                                            style = MaterialTheme.typography.labelSmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                    Spacer(modifier = Modifier.width(8.dp))
                                    Switch(
                                        checked = settings.autoSmartRam,
                                        onCheckedChange = { enabled ->
                                            val nextMb = if (enabled) smartMemory.recommendedAllocMb else settings.memoryMb
                                            onUpdateSettings(settings.copy(autoSmartRam = enabled, memoryMb = nextMb))
                                        },
                                    )
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = if (settings.autoSmartRam) "Memory Allocation (Auto-Managed)" else "Manual Memory Allocation",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = if (settings.autoSmartRam) GothicMutedSilver else MaterialTheme.colorScheme.onSurface,
                                    )
                                    Text(
                                        text = "${settings.memoryMb} MB",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.memoryMb.toFloat().coerceIn(512f, 6144f),
                                    enabled = !settings.autoSmartRam,
                                    onValueChange = {
                                        val s = ((it / 256f).roundToInt() * 256).coerceIn(512, 6144)
                                        onUpdateSettings(settings.copy(memoryMb = s))
                                    },
                                    valueRange = 512f..6144f,
                                )
                            }
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(
                                        text = "CPU Core Affinity",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Surface(
                                        shape = RoundedCornerShape(50),
                                        color = MaterialTheme.colorScheme.secondaryContainer,
                                    ) {
                                        Text(
                                            text = "$cpuCores cores detected",
                                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp),
                                            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                            color = MaterialTheme.colorScheme.onSecondaryContainer,
                                        )
                                    }
                                }
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .horizontalScroll(rememberScrollState()),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf("All Cores", "Performance", "Efficiency").forEach { preset ->
                                        FilterChip(
                                            selected = settings.cpuCorePreset == preset,
                                            onClick = {
                                                val suggestedWorkers = when (preset) {
                                                    "Performance" -> (cpuCores / 2).coerceIn(2, 8)
                                                    "Efficiency" -> 2
                                                    else -> (cpuCores - 2).coerceIn(2, 8)
                                                }
                                                onUpdateSettings(settings.copy(cpuCorePreset = preset, workerThreads = suggestedWorkers))
                                            },
                                            label = { Text(preset) },
                                        )
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Chunk Worker Threads",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${settings.workerThreads} / $cpuCores",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.workerThreads.toFloat().coerceIn(1f, cpuCores.coerceAtLeast(2).toFloat()),
                                    onValueChange = {
                                        onUpdateSettings(settings.copy(workerThreads = it.roundToInt().coerceIn(1, cpuCores.coerceAtLeast(2))))
                                    },
                                    valueRange = 1f..cpuCores.coerceAtLeast(2).toFloat(),
                                )
                            }
                        }

                        SettingsToggleRow(
                            icon = Icons.Rounded.Memory,
                            title = "Low-RAM Image Cache",
                            subtitle = "Shrink launcher thumbnail memory pool for extra game headroom",
                            checked = settings.lowRamImageCache,
                            onCheckedChange = { low ->
                                RemoteImageCache.configure(context, low || smartMemory.isLowRamDevice)
                                onUpdateSettings(settings.copy(lowRamImageCache = low))
                            },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Bolt,
                            title = "Battery Saver Mode",
                            subtitle = "Limit background chunk updates on battery",
                            checked = settings.batteryMode,
                            onCheckedChange = { onUpdateSettings(settings.copy(batteryMode = it)) },
                        )
                    }

                    SettingsCategory.STORAGE -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,

                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(
                                        text = "Concurrent Download Threads",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    )
                                    Text(
                                        text = "${settings.downloadThreads}",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                                Slider(
                                    value = settings.downloadThreads.toFloat(),
                                    onValueChange = {
                                        onUpdateSettings(settings.copy(downloadThreads = it.roundToInt().coerceIn(1, 8)))
                                    },
                                    valueRange = 1f..8f,
                                    steps = 6,
                                )

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = "Verify & Grade MC $HORIZON_MC_VERSION Setup",
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        )
                                        Text(
                                            text = "Audit all game files, assets & Horizon tables with grade report",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                    FilledTonalButton(onClick = onOpenVerifyDialog) {
                                        Text("Verify")
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = "SAF File Manager Access (Google Files)",
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        )
                                        Text(
                                            text = "Read and write instance/ & Touch_Controls/ directly in Google Files",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                    FilledTonalButton(onClick = onOpenSafFiles) {
                                        Text("Open SAF")
                                    }
                                }

                                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            text = "Crash Detector & Logcat Window",
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        )
                                        Text(
                                            text = "Inspect latest.log, native crash reports & export .txt via SAF",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = GothicMutedSilver,
                                        )
                                    }
                                    FilledTonalButton(onClick = onOpenCrashInspector) {
                                        Text("Logs")
                                    }
                                }
                            }
                        }
                    }

                    SettingsCategory.APPEARANCE -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = HeroCardShape,
                            color = GothicObsidian,
                            border = BorderStroke(1.dp, GothicBorderHighlight),
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                GothicCursiveBrandTitle(
                                    text = when (settings.themeMode) {
                                        "material_you" -> "Material You"
                                        "custom" -> "Custom Palette"
                                        else -> "Main"
                                    },
                                    fontSize = 24.sp,
                                )
                                Text(
                                    text = "Choose Main pure monochrome, Material You dynamic colors, or craft your own color palette across every screen.",
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = GothicMutedSilver,
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf(
                                        Triple("control_editor", "Main", false),
                                        Triple("material_you", "Material You", true),
                                        Triple("custom", "Custom", false),
                                    ).forEach { (modeKey, modeLabel, isDyn) ->
                                        val selected = settings.themeMode.equals(modeKey, ignoreCase = true)
                                        Surface(
                                            onClick = {
                                                onUpdateSettings(
                                                    settings.copy(
                                                        themeMode = modeKey,
                                                        dynamicColor = isDyn,
                                                    ),
                                                )
                                            },
                                            shape = RoundedCornerShape(12.dp),
                                            color = if (selected) GothicAmethyst else GothicSurface,
                                            border = BorderStroke(
                                                if (selected) 1.5.dp else 1.dp,
                                                if (selected) GothicAmethyst else GothicBorder,
                                            ),
                                            modifier = Modifier.weight(1f),
                                        ) {
                                            Text(
                                                text = modeLabel,
                                                fontFamily = DiamondSansFontFamily,
                                                style = MaterialTheme.typography.labelMedium.copy(
                                                    fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                                ),
                                                color = if (selected) {
                                                    if (GothicAmethyst.luminance() > 0.48f) GothicPitchBlack else Color.White
                                                } else {
                                                    GothicSilver
                                                },
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                                textAlign = TextAlign.Center,
                                                modifier = Modifier.padding(vertical = 10.dp, horizontal = 6.dp),
                                            )
                                        }
                                    }
                                }
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf(
                                        "Pitch" to GothicPitchBlack,
                                        "Obsidian" to GothicObsidian,
                                        "White" to GothicAmethyst,
                                        "Ash" to GothicMutedSilver,
                                        "Silver" to GothicSilver,
                                    ).forEach { (label, swatch) ->
                                        Surface(
                                            shape = RoundedCornerShape(12.dp),
                                            color = GothicSurface,
                                            border = BorderStroke(1.dp, GothicBorder),
                                            modifier = Modifier.weight(1f),
                                        ) {
                                            Column(
                                                modifier = Modifier.padding(vertical = 8.dp, horizontal = 4.dp),
                                                horizontalAlignment = Alignment.CenterHorizontally,
                                                verticalArrangement = Arrangement.spacedBy(4.dp),
                                            ) {
                                                Box(
                                                    modifier = Modifier
                                                        .size(16.dp)
                                                        .clip(RoundedCornerShape(4.dp))
                                                        .background(swatch)
                                                        .border(1.dp, GothicBorderHighlight, RoundedCornerShape(4.dp)),
                                                )
                                                Text(
                                                    text = label,
                                                    fontFamily = DiamondSansFontFamily,
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = GothicMutedSilver,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = TileCardShape,
                            color = GothicObsidian,
                            border = BorderStroke(1.dp, GothicBorder),
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Text(
                                    text = "Accent Highlight",
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                                    color = Color.White,
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    listOf(
                                        "Pure White" to Color(0xFFFFFFFF),
                                        "Silver Mist" to Color(0xFFD8D8D8),
                                        "Ash" to Color(0xFFA0A0A0),
                                        "Moonlight" to Color(0xFFC8C8E0),
                                        "Crimson" to Color(0xFFE05263),
                                    ).forEach { (name, toneColor) ->
                                        val selected = settings.accentColorName.equals(name, ignoreCase = true) ||
                                            (name == "Pure White" && settings.accentColorName.equals("Diamond", ignoreCase = true))
                                        Surface(
                                            onClick = { onUpdateSettings(settings.copy(accentColorName = name)) },
                                            shape = RoundedCornerShape(12.dp),
                                            color = if (selected) GothicSurfaceElevated else GothicSurface,
                                            border = BorderStroke(if (selected) 1.5.dp else 1.dp, if (selected) toneColor else GothicBorder),
                                            modifier = Modifier.weight(1f),
                                        ) {
                                            Column(
                                                modifier = Modifier.padding(vertical = 8.dp, horizontal = 4.dp),
                                                horizontalAlignment = Alignment.CenterHorizontally,
                                                verticalArrangement = Arrangement.spacedBy(4.dp),
                                            ) {
                                                Box(
                                                    modifier = Modifier
                                                        .size(16.dp)
                                                        .clip(RoundedCornerShape(4.dp))
                                                        .background(toneColor),
                                                )
                                                Text(
                                                    text = name.substringBefore(" "),
                                                    fontFamily = DiamondSansFontFamily,
                                                    style = MaterialTheme.typography.labelSmall,
                                                    color = if (selected) Color.White else GothicMutedSilver,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        SettingsToggleRow(
                            icon = Icons.Rounded.DarkMode,
                            title = "Pure Pitch OLED Black",
                            subtitle = "Use true #000000 canvas for AMOLED displays (off for soft obsidian charcoal)",
                            checked = settings.amoledDark,
                            onCheckedChange = { onUpdateSettings(settings.copy(amoledDark = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.AutoAwesome,
                            title = "Cursive Gothic Brand Title",
                            subtitle = "Display calligraphic gothic script in the launcher header",
                            checked = settings.cursiveBrandTitle,
                            onCheckedChange = { onUpdateSettings(settings.copy(cursiveBrandTitle = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Palette,
                            title = "Monochrome Block Icons",
                            subtitle = "Desaturate launcher block artwork to match the monochrome theme",
                            checked = settings.monochromeIcons,
                            onCheckedChange = { onUpdateSettings(settings.copy(monochromeIcons = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Contrast,
                            title = "High-Contrast Card Borders",
                            subtitle = "Brighter hairline outlines around cards, tiles, and dialogs",
                            checked = settings.highContrastBorders,
                            onCheckedChange = { onUpdateSettings(settings.copy(highContrastBorders = it)) },
                        )
                        SettingsToggleRow(
                            icon = Icons.Rounded.Speed,
                            title = "Expressive Spring Motion",
                            subtitle = "Use Material 3 Expressive springs (turn off for minimal motion)",
                            checked = settings.expressiveMotion,
                            onCheckedChange = { onUpdateSettings(settings.copy(expressiveMotion = it)) },
                        )
                        if (settings.themeMode.equals("custom", ignoreCase = true)) {
                            DiamondColorWheelPicker(
                                initialHex = settings.customAccentHex,
                                onSaveColor = { hex ->
                                    onUpdateSettings(
                                        settings.copy(
                                            themeMode = "custom",
                                            customAccentHex = hex,
                                            dynamicColor = false,
                                        ),
                                    )
                                },
                            )
                        }

                        SettingsToggleRow(
                            icon = Icons.Rounded.GridView,
                            title = "Compact List Density",
                            subtitle = "Tighter vertical spacing across settings & lists",
                            checked = settings.compactDensity,
                            onCheckedChange = { onUpdateSettings(settings.copy(compactDensity = it)) },
                        )
                    }

                    SettingsCategory.ABOUT -> {
                        var aboutUpdateRelease by remember { mutableStateOf<UpdateReleaseInfo?>(null) }
                        DiamondAboutSection(
                            onUpdateFound = { release ->
                                aboutUpdateRelease = release
                            },
                        )
                        aboutUpdateRelease?.let { releaseInfo ->
                            DiamondUpdateDialog(
                                release = releaseInfo,
                                onDismiss = { aboutUpdateRelease = null },
                            )
                        }
                    }
                }
                Spacer(modifier = Modifier.height(28.dp))
            }
        }
    }
}

@Composable
private fun SettingsToggleRow(
    icon: ImageVector,
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Surface(
        onClick = { onCheckedChange(!checked) },
        modifier = Modifier.fillMaxWidth(),
        shape = TileCardShape,
        color = GothicObsidian,

        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Surface(
                modifier = Modifier.size(38.dp),
                shape = CircleShape,
                color = MaterialTheme.colorScheme.secondaryContainer,
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = icon,
                        contentDescription = title,
                        tint = MaterialTheme.colorScheme.onSecondaryContainer,
                        modifier = Modifier.size(19.dp),
                    )
                }
            }

            Spacer(modifier = Modifier.width(12.dp))

            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                )
            }

            Switch(
                checked = checked,
                onCheckedChange = onCheckedChange,
            )
        }
    }
}


@Composable
private fun VersionsAndProfilesTabContent(
    versionReady: Boolean,
    installedSizeMib: Float,
    auditGrade: String,
    rendererLabel: String,
    settings: HorizonSettings,
    smartMemory: HorizonEngine.Companion.SmartMemoryProfile,
    modsCount: Int,
    onSelectGameVersion: (DiamondGameVersion) -> Unit,
    onPlayClick: () -> Unit,
    onReverifyGameFiles: () -> Unit,
) {
    val activeVersion = DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
    val cleanGrade = auditGrade.substringBefore("•").trim().ifBlank { "A+" }
    val sizeBadge = if (installedSizeMib > 0.5f) {
        String.format(Locale.US, "%.0f MiB", installedSizeMib)
    } else if (versionReady) {
        "Verified"
    } else {
        "Not Setup"
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(vertical = 4.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "versions_title_row") {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Minecraft Versions",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.secondaryContainer,
                ) {
                    Text(
                        text = if (versionReady) "${DiamondGameVersion.entries.size} Profiles Ready" else "Setup Needed",
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = FontWeight.Bold,
                        color = MaterialTheme.colorScheme.onSecondaryContainer,
                    )
                }
            }
        }

        item(key = "instance_26_3") {
            Card(
                shape = HeroCardShape,
                colors = CardDefaults.cardColors(
                    containerColor = GothicSurface,
                ),
            ) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Image(
                            painter = painterResource(id = R.drawable.img_diamond_logo),
                            contentDescription = "Minecraft ${activeVersion.versionName}",
                            modifier = Modifier.size(48.dp),
                            contentScale = ContentScale.Fit,
                            colorFilter = if (settings.monochromeIcons) ColorFilter.colorMatrix(ColorMatrix().apply { setToSaturation(0f) }) else null,
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(
                                    text = "Minecraft ${activeVersion.versionName}",
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.ExtraBold,
                                    color = MaterialTheme.colorScheme.onSurface,
                                )
                                Surface(
                                    shape = CircleShape,
                                    color = MaterialTheme.colorScheme.primaryContainer,
                                ) {
                                    Text(
                                        text = if (versionReady) "P${activeVersion.protocolId}" else "SETUP",
                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.Bold,
                                        color = MaterialTheme.colorScheme.onPrimaryContainer,
                                    )
                                }
                            }
                            Text(
                                text = "Horizon Rust • $rendererLabel • $modsCount mods • $sizeBadge",
                                style = MaterialTheme.typography.bodySmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Button(
                            onClick = onPlayClick,
                            modifier = Modifier.weight(1f),
                            shape = RoundedCornerShape(14.dp),
                        ) {
                            Icon(Icons.Rounded.PlayArrow, contentDescription = null, modifier = Modifier.size(18.dp))
                            Spacer(modifier = Modifier.width(6.dp))
                            Text(if (versionReady) "Launch ${activeVersion.versionName}" else "Install ${activeVersion.versionName}", maxLines = 1, softWrap = false)
                        }
                        OutlinedButton(
                            onClick = onReverifyGameFiles,
                            shape = RoundedCornerShape(14.dp),
                        ) {
                            Icon(Icons.Rounded.Verified, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(modifier = Modifier.width(6.dp))
                            Text("Audit $cleanGrade", maxLines = 1, softWrap = false)
                        }
                    }
                }
            }
        }

        item(key = "multi_version_header") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(top = 4.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Multi-Version Profiles",
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Text(
                    text = "Protocol ${activeVersion.protocolId}",
                    style = MaterialTheme.typography.labelMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
        }

        items(
            items = DiamondGameVersion.entries,
            key = { version -> "game_version_${version.protocolId}" },
        ) { version ->
            val isSelected = version.protocolId == activeVersion.protocolId
            val cardShape = RoundedCornerShape(20.dp)
            Surface(
                shape = cardShape,
                color = if (isSelected) {
                    MaterialTheme.colorScheme.primaryContainer
                } else {
                    GothicSurface
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(cardShape)
                    .border(
                        width = if (isSelected) 2.dp else 1.dp,
                        color = if (isSelected) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.5f)
                        },
                        shape = cardShape,
                    )
                    .clickable { onSelectGameVersion(version) },
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = if (isSelected) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            GothicSurfaceElevated
                        },
                        modifier = Modifier.size(44.dp),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(
                                text = if (version.versionName.count { it == '.' } <= 1) version.versionName else version.versionName.substringBeforeLast("."),
                                style = MaterialTheme.typography.labelLarge,
                                fontWeight = FontWeight.ExtraBold,
                                color = if (isSelected) {
                                    MaterialTheme.colorScheme.onPrimary
                                } else {
                                    MaterialTheme.colorScheme.primary
                                },
                                maxLines = 1,
                            )
                        }
                    }

                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = "Minecraft ${version.versionName}",
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.ExtraBold,
                                color = if (isSelected) {
                                    MaterialTheme.colorScheme.onPrimaryContainer
                                } else {
                                    MaterialTheme.colorScheme.onSurface
                                },
                            )
                            Surface(
                                shape = CircleShape,
                                color = if (version == DiamondGameVersion.V26_4_1 || version == DiamondGameVersion.V26_4) {
                                    MaterialTheme.colorScheme.primary
                                } else if (version.isLegacyPvp) {
                                    MaterialTheme.colorScheme.tertiaryContainer
                                } else if (isSelected) {
                                    MaterialTheme.colorScheme.primary.copy(alpha = 0.18f)
                                } else {
                                    MaterialTheme.colorScheme.secondaryContainer
                                },
                            ) {
                                Text(
                                    text = version.badge,
                                    modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = FontWeight.Bold,
                                    color = if (version == DiamondGameVersion.V26_4_1 || version == DiamondGameVersion.V26_4) {
                                        MaterialTheme.colorScheme.onPrimary
                                    } else if (version.isLegacyPvp) {
                                        MaterialTheme.colorScheme.onTertiaryContainer
                                    } else if (isSelected) {
                                        MaterialTheme.colorScheme.onPrimaryContainer
                                    } else {
                                        MaterialTheme.colorScheme.onSecondaryContainer
                                    },
                                )
                            }
                        }
                        Text(
                            text = "${version.subtitle} • P${version.protocolId}",
                            style = MaterialTheme.typography.bodySmall,
                            color = if (isSelected) {
                                MaterialTheme.colorScheme.onPrimaryContainer.copy(alpha = 0.85f)
                            } else {
                                GothicMutedSilver
                            },
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }

                    if (isSelected) {
                        Icon(
                            imageVector = Icons.Rounded.CheckCircle,
                            contentDescription = "Selected version",
                            tint = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.size(24.dp),
                        )
                    } else {
                        Surface(
                            shape = CircleShape,
                            color = GothicSurfaceElevated,
                        ) {
                            Text(
                                text = "Select",
                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                                style = MaterialTheme.typography.labelSmall,
                                fontWeight = FontWeight.Bold,
                                color = GothicMutedSilver,
                            )
                        }
                    }
                }
            }
        }

        item(key = "runtime_environment_row") {
            Surface(
                shape = TileCardShape,
                color = GothicObsidian,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            text = "Runtime Profile",
                            style = MaterialTheme.typography.labelLarge,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        Text(
                            text = "${smartMemory.tierLabel} • ${settings.memoryMb} MB alloc",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Surface(
                        shape = RoundedCornerShape(10.dp),
                        color = GothicSurfaceElevated,
                    ) {
                        Text(
                            text = if (smartMemory.is32Bit) "ARMv7 32-bit" else "ARM64",
                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = FontWeight.Bold,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                }
            }
        }
    }
}

private enum class DiscoverProvider(val label: String) {
    MODRINTH("Modrinth"),
    DIAMOND_HUB("DiamondHUB"),
}

private enum class ModrinthSection(
    val label: String,
    val modrinthType: String,
    val subFolder: String,
    val worldsOnly: Boolean,
    val categories: List<String>,
) {
    SHADERS("Shaders", "shader", "shaderpacks", false, listOf("All", "Realistic", "Vanilla-like", "Fantasy", "Potato")),
    RESOURCE_PACKS("Resource Packs", "resourcepack", "resourcepacks", false, listOf("All", "16x", "32x", "64x", "Simplistic", "Combat")),
    WORLDS("Worlds", "datapack", "saves", true, listOf("All", "Worldgen", "Adventure")),
}

@Composable
private fun RemoteCachedImage(
    url: String?,
    contentDescription: String?,
    modifier: Modifier = Modifier,
    maxDimPx: Int = 256,
    contentScale: ContentScale = ContentScale.Crop,
    fallbackIcon: ImageVector = Icons.Rounded.AutoAwesome,
) {
    val cacheKey = remember(url) { url?.takeIf { it.isNotBlank() } }
    var bitmap by remember(cacheKey) {
        mutableStateOf(cacheKey?.let { RemoteImageCache.peek(it) })
    }
    LaunchedEffect(cacheKey) {
        if (!url.isNullOrBlank() && bitmap == null) {
            bitmap = RemoteImageCache.loadRemote(url, maxDimPx = maxDimPx)
        }
    }
    val img = bitmap
    if (img != null) {
        Image(
            bitmap = img,
            contentDescription = contentDescription,
            modifier = modifier,
            contentScale = contentScale,
        )
    } else {
        Box(
            modifier = modifier.background(GothicSurfaceElevated),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = fallbackIcon,
                contentDescription = contentDescription,
                tint = MaterialTheme.colorScheme.primary.copy(alpha = 0.7f),
                modifier = Modifier.size(22.dp),
            )
        }
    }
}

@Composable
private fun LocalPackIconImage(
    iconPath: String?,
    kind: PackKind,
    enabled: Boolean,
    size: Dp = 48.dp,
) {
    val cacheKey = remember(iconPath) { iconPath?.takeIf { it.isNotBlank() }?.let { "file_$it" } }
    var bitmap by remember(cacheKey) {
        mutableStateOf(cacheKey?.let { RemoteImageCache.peek(it) })
    }
    LaunchedEffect(cacheKey) {
        if (!iconPath.isNullOrBlank() && bitmap == null) {
            bitmap = RemoteImageCache.loadLocalFile(iconPath, maxDimPx = 128)
        }
    }
    Surface(
        modifier = Modifier.size(size),
        shape = RoundedCornerShape(14.dp),
        color = if (enabled) {
            MaterialTheme.colorScheme.primaryContainer
        } else {
            GothicSurfaceElevated
        },
    ) {
        val img = bitmap
        if (img != null) {
            Image(
                bitmap = img,
                contentDescription = null,
                modifier = Modifier.fillMaxSize(),
                contentScale = ContentScale.Crop,
            )
        } else {
            Box(contentAlignment = Alignment.Center) {
                Icon(
                    imageVector = when (kind) {
                        PackKind.MOD -> Icons.Rounded.Extension
                        PackKind.SHADER -> Icons.Rounded.AutoAwesome
                        PackKind.RESOURCE -> Icons.Rounded.Layers
                    },
                    contentDescription = null,
                    tint = if (enabled) {
                        MaterialTheme.colorScheme.onPrimaryContainer
                    } else {
                        GothicMutedSilver
                    },
                    modifier = Modifier.size(22.dp),
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun DiscoverBrowserTabContent(
    engine: HorizonEngine,
    preloadedShaders: List<ModrinthProjectHit>,
    installedPackKeys: Set<String>,
    onRefreshPacks: () -> Unit,
    onImportDmod: () -> Unit,
    onImportShader: () -> Unit,
    onImportResourcePack: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var provider by remember { mutableStateOf(DiscoverProvider.MODRINTH) }
    var modrinthSection by remember { mutableStateOf(ModrinthSection.SHADERS) }
    var sortOption by remember { mutableStateOf(ModrinthSortOption.DOWNLOADS) }
    var mcVersionFilter by remember { mutableStateOf("Any") }
    var categoryFilter by remember { mutableStateOf("All") }
    var filtersExpanded by remember { mutableStateOf(false) }
    var searchQuery by remember { mutableStateOf("") }
    var currentPage by remember { mutableStateOf(1) }
    var hits by remember { mutableStateOf(preloadedShaders) }
    var isLoading by remember { mutableStateOf(false) }
    var errorMessage by remember { mutableStateOf<String?>(null) }
    var downloadingId by remember { mutableStateOf<String?>(null) }
    var sessionInstalledIds by remember { mutableStateOf(emptySet<String>()) }
    LaunchedEffect(engine) {
        sessionInstalledIds = withContext(Dispatchers.IO) {
            engine.loadInstalledModrinthProjectIds()
        }
    }
    val installedHitIds = remember(hits, sessionInstalledIds, installedPackKeys) {
        buildSet {
            for (hit in hits) {
                if (sessionInstalledIds.contains(hit.projectId)) {
                    add(hit.projectId)
                } else {
                    val slugLower = hit.slug.lowercase(Locale.US)
                    val titlePrefix = hit.title.lowercase(Locale.US).take(12)
                    if (installedPackKeys.any { k -> k.contains(slugLower) || k.contains(titlePrefix) }) {
                        add(hit.projectId)
                    }
                }
            }
        }
    }
    var installStatus by remember { mutableStateOf<String?>(null) }
    var selectedProject by remember { mutableStateOf<ModrinthProjectHit?>(null) }

    val mcVersionChoices = remember { listOf("Any", "26.4.1", "26.4", "26.3", "1.21.4", "1.21.1", "1.20.1", "1.19.2") }

    LaunchedEffect(provider, modrinthSection, sortOption, mcVersionFilter, categoryFilter, searchQuery) {
        currentPage = 1
    }

    LaunchedEffect(provider, modrinthSection, sortOption, mcVersionFilter, categoryFilter, searchQuery, currentPage, preloadedShaders) {
        val pageOffset = (currentPage - 1) * 24
        if (provider == DiscoverProvider.DIAMOND_HUB) {
            if (searchQuery.isNotBlank()) delay(220L)
            isLoading = true
            errorMessage = null
            val hubSort = when (sortOption) {
                ModrinthSortOption.NEWEST -> "newest"
                ModrinthSortOption.UPDATED -> "updated"
                ModrinthSortOption.FOLLOWS -> "followers"
                else -> "popular"
            }
            val res = DiamondHubClient.searchProjects(
                query = searchQuery,
                category = "mod",
                sort = hubSort,
                mcVersion = mcVersionFilter,
                limit = 24,
                offset = pageOffset,
            )
            res.onSuccess { list ->
                hits = list
            }.onFailure { err ->
                errorMessage = err.message ?: "Unable to reach DiamondHUB"
                hits = emptyList()
            }
            isLoading = false
            return@LaunchedEffect
        }
        val isDefaultShaders = currentPage == 1 &&
            modrinthSection == ModrinthSection.SHADERS &&
            sortOption == ModrinthSortOption.DOWNLOADS &&
            mcVersionFilter == "Any" &&
            categoryFilter == "All" &&
            searchQuery.isBlank()
        if (isDefaultShaders && preloadedShaders.isNotEmpty()) {
            hits = preloadedShaders
            errorMessage = null
            isLoading = false
            return@LaunchedEffect
        }
        if (searchQuery.isNotBlank()) delay(220L)
        isLoading = true
        errorMessage = null
        val res = ModrinthClient.searchProjects(
            query = searchQuery,
            projectType = modrinthSection.modrinthType,
            sortIndex = sortOption.apiIndex,
            mcVersion = mcVersionFilter,
            category = categoryFilter,
            worldsOnly = modrinthSection.worldsOnly,
            limit = 24,
            offset = pageOffset,
        )
        res.onSuccess { list ->
            hits = list
        }.onFailure { err ->
            errorMessage = err.message ?: "Unable to reach Modrinth"
            hits = emptyList()
        }
        isLoading = false
    }

    selectedProject?.let { hit ->
        val isHub = provider == DiscoverProvider.DIAMOND_HUB
        val activeSubFolder = if (isHub) "mods" else modrinthSection.subFolder
        ModrinthProjectDetailDialog(
            engine = engine,
            hit = hit,
            subFolder = activeSubFolder,
            zipOnly = !isHub && modrinthSection.worldsOnly,
            isDiamondHub = isHub,
            onDismiss = { selectedProject = null },
            onInstalled = { savedName ->
                sessionInstalledIds = sessionInstalledIds + hit.projectId
                installStatus = "Installed $savedName into $activeSubFolder/"
                onRefreshPacks()
            },
        )
    }

    val listState = rememberLazyListState()
    LaunchedEffect(currentPage) {
        listState.scrollToItem(0)
    }

    Box(modifier = Modifier.fillMaxSize()) {
    LazyColumn(
        state = listState,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 4.dp, bottom = 78.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item(key = "discover_provider_bar", contentType = "provider_bar") {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                SingleChoiceSegmentedButtonRow(modifier = Modifier.weight(1f)) {
                    DiscoverProvider.entries.forEachIndexed { idx, prov ->
                        SegmentedButton(
                            shape = SegmentedButtonDefaults.itemShape(index = idx, count = DiscoverProvider.entries.size),
                            selected = provider == prov,
                            onClick = {
                                provider = prov
                                installStatus = null
                            },
                        ) {
                            Text(
                                text = prov.label,
                                fontWeight = if (provider == prov) FontWeight.Bold else FontWeight.Medium,
                                maxLines = 1,
                                softWrap = false,
                            )
                        }
                    }
                }
                if (provider == DiscoverProvider.MODRINTH) {
                    FilledTonalIconButton(
                        onClick = { filtersExpanded = !filtersExpanded },
                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                            containerColor = if (filtersExpanded || mcVersionFilter != "Any" || categoryFilter != "All" || sortOption != ModrinthSortOption.DOWNLOADS) {
                                MaterialTheme.colorScheme.primaryContainer
                            } else {
                                GothicSurface
                            },
                        ),
                    ) {
                        Icon(Icons.Rounded.Tune, contentDescription = "Filters")
                    }
                }
            }
        }

        if (provider == DiscoverProvider.MODRINTH) {
            item(key = "modrinth_sections", contentType = "sections") {
                LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    items(ModrinthSection.entries, key = { it.name }, contentType = { "section_chip" }) { sec ->
                        FilterChip(
                            selected = modrinthSection == sec,
                            onClick = {
                                modrinthSection = sec
                                categoryFilter = "All"
                                installStatus = null
                            },
                            label = { Text(sec.label, maxLines = 1, softWrap = false) },
                        )
                    }
                }
            }

            item(key = "modrinth_filters_drawer", contentType = "filters") {
                AnimatedVisibility(
                    visible = filtersExpanded,
                    enter = expandVertically(MaterialTheme.motionScheme.defaultSpatialSpec()) +
                        fadeIn(MaterialTheme.motionScheme.defaultEffectsSpec()),
                    exit = shrinkVertically(MaterialTheme.motionScheme.fastSpatialSpec()) +
                        fadeOut(MaterialTheme.motionScheme.fastEffectsSpec()),
                ) {
                    Surface(
                        shape = TileCardShape,
                        color = GothicSurface,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(12.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text("Sort By", style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                items(ModrinthSortOption.entries, key = { it.name }, contentType = { "sort_chip" }) { opt ->
                                    FilterChip(
                                        selected = sortOption == opt,
                                        onClick = { sortOption = opt },
                                        label = { Text(opt.label, style = MaterialTheme.typography.labelSmall, maxLines = 1) },
                                    )
                                }
                            }
                            Text("Minecraft Version", style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                items(mcVersionChoices, key = { it }, contentType = { "version_chip" }) { ver ->
                                    FilterChip(
                                        selected = mcVersionFilter == ver,
                                        onClick = { mcVersionFilter = ver },
                                        label = { Text(ver, style = MaterialTheme.typography.labelSmall, maxLines = 1) },
                                    )
                                }
                            }
                            Text("Category", style = MaterialTheme.typography.labelMedium, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary)
                            LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                items(modrinthSection.categories, key = { it }, contentType = { "category_chip" }) { cat ->
                                    FilterChip(
                                        selected = categoryFilter == cat,
                                        onClick = { categoryFilter = cat },
                                        label = { Text(cat, style = MaterialTheme.typography.labelSmall, maxLines = 1) },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }

        item(key = "discover_search", contentType = "search") {
            OutlinedTextField(
                value = searchQuery,
                onValueChange = { searchQuery = it },
                modifier = Modifier.fillMaxWidth(),
                placeholder = {
                    Text(
                        text = if (provider == DiscoverProvider.DIAMOND_HUB) {
                            "Search DiamondHUB .dmod packages..."
                        } else {
                            "Search ${modrinthSection.label} on Modrinth..."
                        },
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                },
                leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null) },
                trailingIcon = {
                    if (searchQuery.isNotEmpty()) {
                        IconButton(onClick = { searchQuery = "" }) {
                            Icon(Icons.Rounded.Close, contentDescription = "Clear")
                        }
                    }
                },
                singleLine = true,
                shape = RoundedCornerShape(22.dp),
            )
        }

        if (installStatus != null) {
            item(key = "discover_status", contentType = "status") {
                Surface(
                    shape = TileCardShape,
                    color = MaterialTheme.colorScheme.primaryContainer,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Text(
                            text = installStatus ?: "",
                            style = MaterialTheme.typography.bodySmall,
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                            modifier = Modifier.weight(1f),
                        )
                        IconButton(onClick = { installStatus = null }, modifier = Modifier.size(28.dp)) {
                            Icon(
                                imageVector = Icons.Rounded.Close,
                                contentDescription = "Dismiss",
                                tint = MaterialTheme.colorScheme.onPrimaryContainer,
                                modifier = Modifier.size(16.dp),
                            )
                        }
                    }
                }
            }
        }

        if (provider == DiscoverProvider.DIAMOND_HUB) {
            item(key = "diamondhub_actions", contentType = "diamondhub") {
                Surface(
                    shape = HeroCardShape,
                    color = GothicSurface,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Icon(Icons.Rounded.Extension, contentDescription = null, tint = MaterialTheme.colorScheme.primary)
                                Text("DiamondHUB (.dmod)", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                            }
                            Surface(
                                shape = CircleShape,
                                color = MaterialTheme.colorScheme.secondaryContainer,
                            ) {
                                Text(
                                    text = "Live",
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 3.dp),
                                    style = MaterialTheme.typography.labelSmall,
                                    fontWeight = FontWeight.Bold,
                                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                                )
                            }
                        }
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Button(
                                onClick = onImportDmod,
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(14.dp),
                            ) {
                                Icon(Icons.Rounded.CloudDownload, contentDescription = null, modifier = Modifier.size(17.dp))
                                Spacer(modifier = Modifier.width(6.dp))
                                Text("Import .dmod", maxLines = 1, softWrap = false)
                            }
                            OutlinedButton(
                                onClick = onImportShader,
                                shape = RoundedCornerShape(14.dp),
                            ) {
                                Text("Shader", maxLines = 1, softWrap = false)
                            }
                            OutlinedButton(
                                onClick = onImportResourcePack,
                                shape = RoundedCornerShape(14.dp),
                            ) {
                                Text("Pack", maxLines = 1, softWrap = false)
                            }
                        }
                    }
                }
            }
        }
        if (isLoading) {
            item(key = "modrinth_loading", contentType = "loading") {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 36.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    CircularProgressIndicator()
                }
            }
        } else if (errorMessage != null) {
            item(key = "modrinth_error", contentType = "error") {
                Card(
                    shape = TileCardShape,
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.errorContainer),
                ) {
                    Text(
                        text = errorMessage ?: "Network error",
                        modifier = Modifier.padding(16.dp),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onErrorContainer,
                    )
                }
            }
        } else if (hits.isEmpty()) {
            item(key = "modrinth_empty", contentType = "empty") {
                Card(
                    shape = TileCardShape,
                    colors = CardDefaults.cardColors(containerColor = GothicObsidian),
                ) {
                    Text(
                        text = if (provider == DiscoverProvider.DIAMOND_HUB) "No .dmod mods published on DiamondHUB yet. Upload one at diamondhub-7lg.pages.dev!" else "No matching ${modrinthSection.label.lowercase(Locale.US)} found for these filters.",
                        modifier = Modifier.padding(18.dp),
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                }
            }
        } else {
            items(
                items = hits,
                key = { it.projectId },
                contentType = { "project_card" },
            ) { hit ->
                val isDownloading = downloadingId == hit.projectId
                val isInstalled = installedHitIds.contains(hit.projectId)
                val fallbackIcon = when (modrinthSection) {
                    ModrinthSection.SHADERS -> Icons.Rounded.AutoAwesome
                    ModrinthSection.RESOURCE_PACKS -> Icons.Rounded.Layers
                    ModrinthSection.WORLDS -> Icons.Rounded.Explore
                }
                DiscoverProjectCard(
                    title = hit.title,
                    author = hit.author,
                    downloadsText = ModrinthClient.formatDownloads(hit.downloads),
                    description = hit.description,
                    iconUrl = hit.iconUrl,
                    fallbackIcon = fallbackIcon,
                    isInstalled = isInstalled,
                    isDownloading = isDownloading,
                    canInstall = !isInstalled && !isDownloading && downloadingId == null,
                    onClick = { selectedProject = hit },
                    onInstallClick = {
                        downloadingId = hit.projectId
                        installStatus = null
                        scope.launch {
                            val isHub = provider == DiscoverProvider.DIAMOND_HUB
                            val activeSub = if (isHub) "mods" else modrinthSection.subFolder
                            val targetDir = java.io.File(HorizonEngine.instanceDir(context), activeSub)
                            val res = if (isHub) {
                                DiamondHubClient.downloadLatestProjectFile(
                                    slug = hit.slug,
                                    targetDir = targetDir,
                                )
                            } else {
                                ModrinthClient.downloadLatestProjectFile(
                                    projectId = hit.projectId,
                                    targetDir = targetDir,
                                    zipOnly = modrinthSection.worldsOnly,
                                )
                            }
                            res.onSuccess { saved ->
                                withContext(Dispatchers.IO) {
                                    engine.recordInstalledModrinthProject(hit.projectId, saved.name)
                                    engine.invalidatePacksCache()
                                    hit.iconUrl?.let { iconUrl ->
                                        ModrinthClient.downloadIconToFile(iconUrl, engine.packIconCacheFile(saved.name))
                                    }
                                }
                                sessionInstalledIds = sessionInstalledIds + hit.projectId
                                installStatus = "Installed ${saved.name} into $activeSub/"
                                onRefreshPacks()
                            }.onFailure { err ->
                                installStatus = "Download failed: ${err.message}"
                            }
                            downloadingId = null
                        }
                    },
                )
            }
        }
    }
    if (hits.isNotEmpty() || currentPage > 1) {
        Surface(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(horizontal = 12.dp, vertical = 10.dp),
            shape = RoundedCornerShape(24.dp),
            color = GothicObsidian.copy(alpha = 0.94f),
            border = BorderStroke(1.dp, GothicBorder),
            shadowElevation = 8.dp,
            tonalElevation = 4.dp,
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                OutlinedButton(
                    onClick = { if (currentPage > 1) currentPage -= 1 },
                    enabled = currentPage > 1 && !isLoading,
                    shape = RoundedCornerShape(18.dp),
                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
                ) {
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                        contentDescription = "Previous page",
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(Modifier.width(4.dp))
                    Text("Prev", style = MaterialTheme.typography.labelMedium)
                }
                Text(
                    text = "Page $currentPage",
                    style = MaterialTheme.typography.labelLarge,
                    color = GothicSilver,
                    fontWeight = FontWeight.SemiBold,
                )
                OutlinedButton(
                    onClick = { currentPage += 1 },
                    enabled = !isLoading && (hits.size >= 16 || (provider == DiscoverProvider.MODRINTH && modrinthSection.worldsOnly && hits.isNotEmpty())),
                    shape = RoundedCornerShape(18.dp),
                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp),
                ) {
                    Text("Next", style = MaterialTheme.typography.labelMedium)
                    Spacer(Modifier.width(4.dp))
                    Icon(
                        imageVector = Icons.AutoMirrored.Rounded.ArrowForward,
                        contentDescription = "Next page",
                        modifier = Modifier.size(16.dp),
                    )
                }
            }
        }
    }
    }
}

@Composable
private fun DiscoverProjectCard(
    title: String,
    author: String,
    downloadsText: String,
    description: String,
    iconUrl: String?,
    fallbackIcon: ImageVector,
    isInstalled: Boolean,
    isDownloading: Boolean,
    canInstall: Boolean,
    onClick: () -> Unit,
    onInstallClick: () -> Unit,
) {
    val btnState = when {
        isDownloading -> 1
        isInstalled -> 2
        else -> 0
    }
    Surface(
        onClick = onClick,
        shape = TileCardShape,
        color = GothicObsidian,
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                RemoteCachedImage(
                    url = iconUrl,
                    contentDescription = title,
                    maxDimPx = 128,
                    modifier = Modifier
                        .size(50.dp)
                        .clip(RoundedCornerShape(14.dp)),
                    fallbackIcon = fallbackIcon,
                )
                Spacer(modifier = Modifier.width(12.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleSmall,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = "by $author • $downloadsText",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.primary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Spacer(modifier = Modifier.width(8.dp))
                FilledTonalButton(
                    enabled = canInstall,
                    onClick = onInstallClick,
                    shape = RoundedCornerShape(12.dp),
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    AnimatedContent(targetState = btnState, label = "install_btn_morph") { st ->
                        when (st) {
                            1 -> CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                            2 -> Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(Icons.Rounded.Check, contentDescription = null, modifier = Modifier.size(15.dp))
                                Spacer(modifier = Modifier.width(4.dp))
                                Text("Installed", maxLines = 1, softWrap = false, fontWeight = FontWeight.Bold)
                            }
                            else -> Text("Install", maxLines = 1, softWrap = false, fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
            if (description.isNotBlank()) {
                Text(
                    text = description,
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}


private sealed interface MdBlock {
    data class Heading(val level: Int, val text: String) : MdBlock
    data class Paragraph(val text: String) : MdBlock
    data class ImageBlock(val alt: String, val url: String) : MdBlock
    data class ChecklistItem(val checked: Boolean, val text: String) : MdBlock
    data class BulletItem(val prefix: String, val text: String) : MdBlock
    data class CodeBlock(val code: String) : MdBlock
    data class Quote(val text: String) : MdBlock
    data class TableBlock(val headers: List<String>, val rows: List<List<String>>) : MdBlock
}

private fun parseMarkdownBlocks(raw: String): List<MdBlock> {
    val lines = raw.replace("\r\n", "\n").split("\n")
    val blocks = mutableListOf<MdBlock>()
    val imgRegex = Regex("^!\\[([^\\]]*)\\]\\(([^)\\s]+)\\)$")
    val checkRegex = Regex("^[-*]\\s+\\[([ xX])\\]\\s+(.*)$")
    val bulletRegex = Regex("^[-*+]\\s+(.*)$")
    val numRegex = Regex("^(\\d+\\.)\\s+(.*)$")
    val headingRegex = Regex("^(#{1,4})\\s+(.*)$")
    val sepRowRegex = Regex("^\\|?[\\s:-]+(\\|[\\s:-]+)+\\|?$")

    var i = 0
    while (i < lines.size) {
        val line = lines[i].trim()
        if (line.isEmpty() || line == "---" || line == "***") {
            i++
            continue
        }
        if (line.startsWith("```")) {
            val sb = StringBuilder()
            i++
            while (i < lines.size && !lines[i].trim().startsWith("```")) {
                if (sb.isNotEmpty()) sb.append("\n")
                sb.append(lines[i])
                i++
            }
            if (i < lines.size) i++
            blocks.add(MdBlock.CodeBlock(sb.toString()))
            continue
        }
        imgRegex.matchEntire(line)?.let { m ->
            blocks.add(MdBlock.ImageBlock(m.groupValues[1], m.groupValues[2]))
            i++
            continue
        }
        headingRegex.matchEntire(line)?.let { m ->
            blocks.add(MdBlock.Heading(m.groupValues[1].length, m.groupValues[2].trim()))
            i++
            continue
        }
        if (line.startsWith(">")) {
            val sb = StringBuilder()
            while (i < lines.size && lines[i].trim().startsWith(">")) {
                if (sb.isNotEmpty()) sb.append("\n")
                sb.append(lines[i].trim().removePrefix(">").trim())
                i++
            }
            blocks.add(MdBlock.Quote(sb.toString()))
            continue
        }
        if (line.contains("|") && i + 1 < lines.size && sepRowRegex.matches(lines[i + 1].trim())) {
            val headers = line.trim('|').split("|").map { it.trim() }
            i += 2
            val rows = mutableListOf<List<String>>()
            while (i < lines.size && lines[i].trim().contains("|")) {
                val row = lines[i].trim().trim('|').split("|").map { it.trim() }
                rows.add(row)
                i++
            }
            blocks.add(MdBlock.TableBlock(headers, rows))
            continue
        }
        checkRegex.matchEntire(line)?.let { m ->
            blocks.add(MdBlock.ChecklistItem(m.groupValues[1].equals("x", ignoreCase = true), m.groupValues[2]))
            i++
            continue
        }
        bulletRegex.matchEntire(line)?.let { m ->
            blocks.add(MdBlock.BulletItem("•", m.groupValues[1]))
            i++
            continue
        }
        numRegex.matchEntire(line)?.let { m ->
            blocks.add(MdBlock.BulletItem(m.groupValues[1], m.groupValues[2]))
            i++
            continue
        }
        val para = StringBuilder(line)
        i++
        while (i < lines.size) {
            val next = lines[i].trim()
            if (next.isEmpty() || next.startsWith("#") || next.startsWith("```") || next.startsWith(">") ||
                imgRegex.matches(next) || checkRegex.matches(next) || bulletRegex.matches(next) || numRegex.matches(next)
            ) break
            para.append(" ").append(next)
            i++
        }
        blocks.add(MdBlock.Paragraph(para.toString()))
    }
    return blocks
}

@Composable
private fun buildInlineMarkdownString(
    text: String,
    linkColor: Color,
    codeBg: Color,
    onOpenUrl: (String) -> Unit,
): AnnotatedString {
    val tokenRegex = Regex(
        "\\[([^\\]]+)\\]\\((https?://[^)\\s]+)\\)|\\*\\*([^*]+)\\*\\*|`([^`]+)`|\\*([^*]+)\\*|(https?://[^\\s<]+)"
    )
    return remember(text, linkColor, codeBg) {
        buildAnnotatedString {
            var lastIdx = 0
            for (m in tokenRegex.findAll(text)) {
                if (m.range.first > lastIdx) {
                    append(text.substring(lastIdx, m.range.first))
                }
                when {
                    m.groupValues[1].isNotEmpty() && m.groupValues[2].isNotEmpty() -> {
                        val url = m.groupValues[2]
                        withLink(
                            LinkAnnotation.Clickable(
                                tag = url,
                                styles = TextLinkStyles(
                                    style = SpanStyle(
                                        color = linkColor,
                                        fontWeight = FontWeight.SemiBold,
                                        textDecoration = TextDecoration.Underline,
                                    )
                                ),
                                linkInteractionListener = { onOpenUrl(url) },
                            )
                        ) {
                            append(m.groupValues[1])
                        }
                    }
                    m.groupValues[3].isNotEmpty() -> {
                        withStyle(SpanStyle(fontWeight = FontWeight.Bold, color = Color.White)) {
                            append(m.groupValues[3])
                        }
                    }
                    m.groupValues[4].isNotEmpty() -> {
                        withStyle(SpanStyle(fontFamily = FontFamily.Monospace, background = codeBg, color = Color.White)) {
                            append(" ${m.groupValues[4]} ")
                        }
                    }
                    m.groupValues[5].isNotEmpty() -> {
                        withStyle(SpanStyle(fontStyle = FontStyle.Italic)) {
                            append(m.groupValues[5])
                        }
                    }
                    m.groupValues[6].isNotEmpty() -> {
                        val url = m.groupValues[6].trimEnd('.', ',', ')')
                        withLink(
                            LinkAnnotation.Clickable(
                                tag = url,
                                styles = TextLinkStyles(
                                    style = SpanStyle(
                                        color = linkColor,
                                        textDecoration = TextDecoration.Underline,
                                    )
                                ),
                                linkInteractionListener = { onOpenUrl(url) },
                            )
                        ) {
                            append(url)
                        }
                    }
                }
                lastIdx = m.range.last + 1
            }
            if (lastIdx < text.length) {
                append(text.substring(lastIdx))
            }
        }
    }
}

@Composable
private fun RichMarkdownDescription(
    markdown: String,
    expanded: Boolean,
    onToggleExpand: () -> Unit,
    onImageClick: (String) -> Unit,
    onOpenUrl: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val blocks = remember(markdown) { parseMarkdownBlocks(markdown) }
    val collapsedLimit = 6
    val visibleBlocks = if (expanded || blocks.size <= collapsedLimit) blocks else blocks.take(collapsedLimit)
    val linkColor = MaterialTheme.colorScheme.primary
    val codeBg = GothicObsidian

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        if (visibleBlocks.isEmpty()) {
            Text(
                text = "No description provided.",
                style = MaterialTheme.typography.bodyMedium,
                color = GothicMutedSilver,
            )
        }
        visibleBlocks.forEach { block ->
            when (block) {
                is MdBlock.Heading -> {
                    val style = when (block.level) {
                        1 -> MaterialTheme.typography.titleMedium
                        2 -> MaterialTheme.typography.titleSmall
                        else -> MaterialTheme.typography.labelLarge
                    }
                    Text(
                        text = buildInlineMarkdownString(block.text, linkColor, codeBg, onOpenUrl),
                        style = style.copy(fontWeight = FontWeight.ExtraBold),
                        color = Color.White,
                    )
                }
                is MdBlock.Paragraph -> {
                    Text(
                        text = buildInlineMarkdownString(block.text, linkColor, codeBg, onOpenUrl),
                        style = MaterialTheme.typography.bodyMedium,
                        color = GothicMutedSilver,
                    )
                }
                is MdBlock.ImageBlock -> {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        RemoteCachedImage(
                            url = block.url,
                            contentDescription = block.alt.ifBlank { "Mod image" },
                            maxDimPx = 720,
                            contentScale = ContentScale.Crop,
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(180.dp)
                                .clip(RoundedCornerShape(14.dp))
                                .clickable { onImageClick(block.url) },
                        )
                        if (block.alt.isNotBlank()) {
                            Text(
                                text = block.alt,
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicMutedSilver.copy(alpha = 0.75f),
                            )
                        }
                    }
                }
                is MdBlock.ChecklistItem -> {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.Top,
                    ) {
                        Icon(
                            imageVector = if (block.checked) Icons.Rounded.CheckCircle else Icons.Rounded.RadioButtonUnchecked,
                            contentDescription = null,
                            tint = if (block.checked) Color(0xFF34D399) else GothicMutedSilver,
                            modifier = Modifier.padding(top = 2.dp).size(16.dp),
                        )
                        Text(
                            text = buildInlineMarkdownString(block.text, linkColor, codeBg, onOpenUrl),
                            style = MaterialTheme.typography.bodyMedium,
                            color = if (block.checked) Color.White else GothicMutedSilver,
                        )
                    }
                }
                is MdBlock.BulletItem -> {
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.Top,
                    ) {
                        Text(
                            text = block.prefix,
                            style = MaterialTheme.typography.bodyMedium,
                            fontWeight = FontWeight.Bold,
                            color = linkColor,
                        )
                        Text(
                            text = buildInlineMarkdownString(block.text, linkColor, codeBg, onOpenUrl),
                            style = MaterialTheme.typography.bodyMedium,
                            color = GothicMutedSilver,
                        )
                    }
                }
                is MdBlock.CodeBlock -> {
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = GothicObsidian,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(
                            text = block.code,
                            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
                            color = Color(0xFFE5E7EB),
                            modifier = Modifier.padding(12.dp),
                        )
                    }
                }
                is MdBlock.Quote -> {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(10.dp))
                            .background(GothicObsidian.copy(alpha = 0.7f))
                            .padding(10.dp),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .width(3.dp)
                                .height(20.dp)
                                .background(linkColor, RoundedCornerShape(2.dp))
                        )
                        Text(
                            text = buildInlineMarkdownString(block.text, linkColor, codeBg, onOpenUrl),
                            style = MaterialTheme.typography.bodySmall.copy(fontStyle = FontStyle.Italic),
                            color = GothicMutedSilver,
                        )
                    }
                }
                is MdBlock.TableBlock -> {
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = GothicObsidian,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Column(modifier = Modifier.padding(10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                block.headers.forEach { h ->
                                    Text(
                                        text = h,
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.Bold,
                                        color = Color.White,
                                        modifier = Modifier.weight(1f),
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                            HorizontalDivider(color = Color.White.copy(alpha = 0.08f))
                            block.rows.forEach { row ->
                                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    row.forEach { cell ->
                                        Text(
                                            text = cell,
                                            style = MaterialTheme.typography.labelSmall,
                                            color = GothicMutedSilver,
                                            modifier = Modifier.weight(1f),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if (blocks.size > collapsedLimit) {
            TextButton(
                onClick = onToggleExpand,
                contentPadding = PaddingValues(horizontal = 4.dp, vertical = 0.dp),
            ) {
                Text(
                    text = if (expanded) "Show less" else "Read more (${blocks.size - collapsedLimit} more sections)",
                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun ModrinthProjectDetailDialog(
    engine: HorizonEngine,
    hit: ModrinthProjectHit,
    subFolder: String,
    zipOnly: Boolean = false,
    isDiamondHub: Boolean = false,
    onDismiss: () -> Unit,
    onInstalled: (String) -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var details by remember(hit.projectId) { mutableStateOf<ModrinthProjectDetails?>(null) }
    var versions by remember(hit.projectId) { mutableStateOf<List<ModrinthVersionEntry>>(emptyList()) }
    var loadingDetails by remember(hit.projectId) { mutableStateOf(true) }
    var downloadingVersionId by remember { mutableStateOf<String?>(null) }
    var dialogStatus by remember { mutableStateOf<String?>(null) }
    var previewGalleryUrl by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(hit.projectId) {
        loadingDetails = true
        val dRes = if (isDiamondHub) DiamondHubClient.fetchProjectDetails(hit.slug) else ModrinthClient.fetchProjectDetails(hit.projectId)
        val vRes = if (isDiamondHub) DiamondHubClient.fetchProjectVersions(hit.slug) else ModrinthClient.fetchProjectVersions(hit.projectId, zipOnly = zipOnly)
        dRes.onSuccess { details = it }
        vRes.onSuccess { versions = it }
        loadingDetails = false
    }

    val uriHandler = LocalUriHandler.current
    val bannerUrl = details?.gallery?.firstOrNull { it.featured }?.url
        ?: details?.gallery?.firstOrNull()?.url
        ?: hit.featuredGalleryUrl
        ?: details?.iconUrl
        ?: hit.iconUrl


    var installedFileNames by remember(subFolder) { mutableStateOf(emptySet<String>()) }
    LaunchedEffect(subFolder) {
        installedFileNames = withContext(Dispatchers.IO) {
            java.io.File(HorizonEngine.instanceDir(context), subFolder)
                .listFiles()
                ?.map { it.name.lowercase(Locale.US) }
                ?.toSet()
                .orEmpty()
        }
    }

    val downloadFile: (String, ModrinthVersionFile) -> Unit = { versionId, file ->
        downloadingVersionId = versionId
        dialogStatus = null
        scope.launch {
            val targetDir = java.io.File(HorizonEngine.instanceDir(context), subFolder)
            (if (isDiamondHub) DiamondHubClient.downloadVersionFile(file, targetDir) else ModrinthClient.downloadVersionFile(file, targetDir)).onSuccess { saved ->
                withContext(Dispatchers.IO) {
                    engine.recordInstalledModrinthProject(hit.projectId, saved.name)
                    engine.invalidatePacksCache()
                    hit.iconUrl?.let { iconUrl ->
                        ModrinthClient.downloadIconToFile(iconUrl, engine.packIconCacheFile(saved.name))
                    }
                }
                installedFileNames = installedFileNames + saved.name.lowercase(Locale.US)
                dialogStatus = "Installed ${saved.name}"
                onInstalled(saved.name)
            }.onFailure { err ->
                dialogStatus = "Download failed: ${err.message}"
            }
            downloadingVersionId = null
        }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.94f)
                .fillMaxHeight(0.88f),
            shape = RoundedCornerShape(24.dp),
            color = GothicObsidian,
        ) {
            Box(modifier = Modifier.fillMaxSize()) {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(bottom = 24.dp),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    item(key = "detail_hero", contentType = "detail_hero") {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(190.dp),
                        ) {
                            RemoteCachedImage(
                                url = bannerUrl,
                                contentDescription = hit.title,
                                maxDimPx = 640,
                                contentScale = ContentScale.Crop,
                                modifier = Modifier.fillMaxSize(),
                            )
                            Box(
                                modifier = Modifier
                                    .fillMaxSize()
                                    .background(
                                        Brush.verticalGradient(
                                            colors = listOf(
                                                Color.Black.copy(alpha = 0.25f),
                                                Color.Black.copy(alpha = 0.85f),
                                            ),
                                        ),
                                    ),
                            )
                            FilledTonalIconButton(
                                onClick = onDismiss,
                                modifier = Modifier
                                    .align(Alignment.TopEnd)
                                    .padding(12.dp)
                                    .size(36.dp),
                            ) {
                                Icon(Icons.Rounded.Close, contentDescription = "Close", modifier = Modifier.size(18.dp))
                            }
                            Row(
                                modifier = Modifier
                                    .align(Alignment.BottomStart)
                                    .fillMaxWidth()
                                    .padding(16.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                RemoteCachedImage(
                                    url = details?.iconUrl ?: hit.iconUrl,
                                    contentDescription = hit.title,
                                    maxDimPx = 160,
                                    modifier = Modifier
                                        .size(60.dp)
                                        .clip(RoundedCornerShape(16.dp))
                                        .border(1.5.dp, Color.White.copy(alpha = 0.25f), RoundedCornerShape(16.dp)),
                                )
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = hit.title,
                                        style = MaterialTheme.typography.titleLarge,
                                        fontWeight = FontWeight.ExtraBold,
                                        color = Color.White,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    val dlCount = details?.downloads ?: hit.downloads
                                    val followersText = details?.let { " • ${ModrinthClient.formatDownloads(it.followers)} followers" }.orEmpty()
                                    Text(
                                        text = "by ${hit.author} • ${ModrinthClient.formatDownloads(dlCount)} downloads$followersText",
                                        style = MaterialTheme.typography.labelMedium,
                                        color = Color.White.copy(alpha = 0.82f),
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }
                    }

                    item(key = "detail_latest_action", contentType = "detail_latest_action") {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            val latestVer = versions.firstOrNull { it.primaryFile != null }
                            val isLatestInstalled = latestVer?.primaryFile?.filename?.lowercase(Locale.US) in installedFileNames
                            val isDownloadingLatest = downloadingVersionId == "latest"
                            val sizeLabel = latestVer?.primaryFile?.let { ModrinthClient.formatFileSize(it.sizeBytes) }.orEmpty()
                            val mcBadge = latestVer?.gameVersions?.firstOrNull().orEmpty()
                            Surface(
                                shape = RoundedCornerShape(18.dp),
                                color = GothicSurface,
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = 14.dp, vertical = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                                ) {
                                    Column(
                                        modifier = Modifier.weight(1f),
                                        verticalArrangement = Arrangement.spacedBy(2.dp),
                                    ) {
                                        Text(
                                            text = latestVer?.versionNumber ?: "Latest Release",
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                            color = MaterialTheme.colorScheme.onSurface,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        Text(
                                            text = listOfNotNull(
                                                mcBadge.takeIf { it.isNotBlank() }?.let { "MC $it" },
                                                sizeLabel.takeIf { it.isNotBlank() },
                                            ).joinToString(" • ").ifBlank { "Fetching release metadata..." },
                                            style = MaterialTheme.typography.labelSmall,
                                            color = GothicMutedSilver,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                    Button(
                                        onClick = {
                                            val file = latestVer?.primaryFile
                                            if (file != null) {
                                                downloadFile("latest", file)
                                            }
                                        },
                                        enabled = latestVer?.primaryFile != null && downloadingVersionId == null,
                                        shape = RoundedCornerShape(50),
                                        contentPadding = PaddingValues(horizontal = 18.dp, vertical = 10.dp),
                                    ) {
                                        if (isDownloadingLatest) {
                                            CircularProgressIndicator(
                                                modifier = Modifier.size(16.dp),
                                                strokeWidth = 2.dp,
                                                color = MaterialTheme.colorScheme.onPrimary,
                                            )
                                            Spacer(modifier = Modifier.width(8.dp))
                                            Text("Installing", fontWeight = FontWeight.Bold, maxLines = 1)
                                        } else if (isLatestInstalled) {
                                            Icon(Icons.Rounded.Check, contentDescription = null, modifier = Modifier.size(18.dp))
                                            Spacer(modifier = Modifier.width(6.dp))
                                            Text("Installed", fontWeight = FontWeight.Bold, maxLines = 1)
                                        } else {
                                            Icon(Icons.Rounded.CloudDownload, contentDescription = null, modifier = Modifier.size(18.dp))
                                            Spacer(modifier = Modifier.width(6.dp))
                                            Text("Install", fontWeight = FontWeight.Bold, maxLines = 1)
                                        }
                                    }
                                }
                            }

                            if (dialogStatus != null) {
                                Surface(
                                    shape = RoundedCornerShape(14.dp),
                                    color = MaterialTheme.colorScheme.primaryContainer,
                                    modifier = Modifier.fillMaxWidth(),
                                ) {
                                    Text(
                                        text = dialogStatus ?: "",
                                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
                                        style = MaterialTheme.typography.labelMedium,
                                        fontWeight = FontWeight.SemiBold,
                                        color = MaterialTheme.colorScheme.onPrimaryContainer,
                                    )
                                }
                            }
                        }
                    }

                    val galleryItems = details?.gallery.orEmpty()
                    if (galleryItems.isNotEmpty()) {
                        item(key = "detail_gallery", contentType = "detail_gallery") {
                            Column(
                                modifier = Modifier.fillMaxWidth(),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(
                                    text = "Gallery (${galleryItems.size})",
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.Bold,
                                    modifier = Modifier.padding(horizontal = 16.dp),
                                )
                                LazyRow(
                                    contentPadding = PaddingValues(horizontal = 16.dp),
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    items(galleryItems, key = { it.url }, contentType = { "gallery_thumb" }) { gItem ->
                                        Box(
                                            modifier = Modifier
                                                .width(230.dp)
                                                .height(132.dp)
                                                .clip(RoundedCornerShape(16.dp))
                                                .clickable { previewGalleryUrl = gItem.url },
                                        ) {
                                            RemoteCachedImage(
                                                url = gItem.url,
                                                contentDescription = gItem.title,
                                                maxDimPx = 480,
                                                contentScale = ContentScale.Crop,
                                                modifier = Modifier.fillMaxSize(),
                                            )
                                            if (gItem.title.isNotBlank() && !gItem.title.equals("null", ignoreCase = true)) {
                                                Box(
                                                    modifier = Modifier
                                                        .align(Alignment.BottomStart)
                                                        .fillMaxWidth()
                                                        .background(Color.Black.copy(alpha = 0.55f))
                                                        .padding(horizontal = 10.dp, vertical = 5.dp),
                                                ) {
                                                    Text(
                                                        text = gItem.title,
                                                        style = MaterialTheme.typography.labelSmall,
                                                        color = Color.White,
                                                        maxLines = 1,
                                                        overflow = TextOverflow.Ellipsis,
                                                    )
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    item(key = "detail_links", contentType = "detail_links") {
                        val pageUrl = details?.projectUrl ?: if (isDiamondHub) {
                            "${DiamondHubClient.SITE_URL}/project/${hit.slug}"
                        } else {
                            "https://modrinth.com/${hit.projectType}/${hit.slug}"
                        }
                        val linkChips = buildList {
                            add((if (isDiamondHub) "Open on DiamondHUB" else "Open on Modrinth") to pageUrl)
                            details?.sourceUrl?.let { add("Source" to it) }
                            details?.issuesUrl?.let { add("Issues" to it) }
                            details?.wikiUrl?.let { add("Wiki" to it) }
                            details?.discordUrl?.let { add("Discord" to it) }
                        }
                        LazyRow(
                            contentPadding = PaddingValues(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            items(linkChips, key = { it.first }) { (label, url) ->
                                Surface(
                                    shape = RoundedCornerShape(50),
                                    color = GothicSurface,
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(50))
                                        .clickable { runCatching { uriHandler.openUri(url) } },
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = 13.dp, vertical = 8.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        Icon(
                                            imageVector = Icons.Rounded.Public,
                                            contentDescription = null,
                                            tint = MaterialTheme.colorScheme.primary,
                                            modifier = Modifier.size(15.dp),
                                        )
                                        Text(
                                            text = label,
                                            style = MaterialTheme.typography.labelMedium,
                                            fontWeight = FontWeight.SemiBold,
                                            color = MaterialTheme.colorScheme.onSurface,
                                            maxLines = 1,
                                        )
                                    }
                                }
                            }
                        }
                    }

                    item(key = "detail_description", contentType = "detail_description") {
                        var descExpanded by remember { mutableStateOf(false) }
                        val rawText = details?.body?.takeIf { it.isNotBlank() } ?: hit.description
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = "About",
                                style = MaterialTheme.typography.titleSmall,
                                fontWeight = FontWeight.Bold,
                            )
                            Surface(
                                shape = RoundedCornerShape(18.dp),
                                color = GothicSurface,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .animateContentSize(MaterialTheme.motionScheme.defaultSpatialSpec()),
                            ) {
                                RichMarkdownDescription(
                                    markdown = rawText,
                                    expanded = descExpanded,
                                    onToggleExpand = { descExpanded = !descExpanded },
                                    onImageClick = { previewGalleryUrl = it },
                                    onOpenUrl = { runCatching { uriHandler.openUri(it) } },
                                    modifier = Modifier.padding(16.dp),
                                )
                            }
                        }
                    }

                    item(key = "detail_versions_header", contentType = "detail_versions_header") {
                        Text(
                            text = "Versions (${versions.size})",
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.Bold,
                            modifier = Modifier.padding(horizontal = 16.dp),
                        )
                    }

                    if (loadingDetails && versions.isEmpty()) {
                        item(key = "detail_versions_loading", contentType = "detail_versions_loading") {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(vertical = 20.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                CircularProgressIndicator(modifier = Modifier.size(26.dp), strokeWidth = 2.5.dp)
                            }
                        }
                    } else {
                        items(versions.take(25), key = { it.id }, contentType = { "version_row" }) { ver ->
                            val isThisDownloading = downloadingVersionId == ver.id
                            val isVerInstalled = ver.primaryFile?.filename?.lowercase(Locale.US) in installedFileNames
                            val mcTags = ver.gameVersions.take(3).joinToString(", ")
                            val sizeLabel = ver.primaryFile?.let { ModrinthClient.formatFileSize(it.sizeBytes) }.orEmpty()
                            Surface(
                                shape = RoundedCornerShape(16.dp),
                                color = if (isVerInstalled) MaterialTheme.colorScheme.secondaryContainer else GothicObsidian,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp),
                            ) {
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(horizontal = 14.dp, vertical = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                        Text(
                                            text = ver.name,
                                            style = MaterialTheme.typography.bodyMedium,
                                            fontWeight = FontWeight.Bold,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        val meta = listOfNotNull(
                                            ver.versionNumber.takeIf { it.isNotBlank() },
                                            mcTags.takeIf { it.isNotBlank() },
                                            sizeLabel.takeIf { it.isNotBlank() },
                                            ver.datePublished.takeIf { it.isNotBlank() },
                                        ).joinToString(" • ")
                                        Text(
                                            text = meta,
                                            style = MaterialTheme.typography.labelSmall,
                                            color = GothicMutedSilver,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                    FilledTonalButton(
                                        enabled = ver.primaryFile != null && downloadingVersionId == null,
                                        onClick = {
                                            ver.primaryFile?.let { f -> downloadFile(ver.id, f) }
                                        },
                                        shape = RoundedCornerShape(12.dp),
                                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                                    ) {
                                        if (isThisDownloading) {
                                            CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                                        } else if (isVerInstalled) {
                                            Icon(Icons.Rounded.Check, contentDescription = null, modifier = Modifier.size(16.dp))
                                            Spacer(modifier = Modifier.width(4.dp))
                                            Text("Installed", maxLines = 1, softWrap = false, fontWeight = FontWeight.Bold)
                                        } else {
                                            Icon(Icons.Rounded.CloudDownload, contentDescription = null, modifier = Modifier.size(16.dp))
                                            Spacer(modifier = Modifier.width(5.dp))
                                            Text("Get", maxLines = 1, softWrap = false, fontWeight = FontWeight.SemiBold)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                previewGalleryUrl?.let { fullUrl ->
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(Color.Black.copy(alpha = 0.92f))
                            .clickable { previewGalleryUrl = null },
                        contentAlignment = Alignment.Center,
                    ) {
                        RemoteCachedImage(
                            url = fullUrl,
                            contentDescription = "Screenshot Preview",
                            maxDimPx = 1024,
                            contentScale = ContentScale.Fit,
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(12.dp),
                        )
                        FilledTonalIconButton(
                            onClick = { previewGalleryUrl = null },
                            modifier = Modifier
                                .align(Alignment.TopEnd)
                                .padding(14.dp),
                        ) {
                            Icon(Icons.Rounded.Close, contentDescription = "Close Preview")
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun PortraitNavigationBar(
    selectedTab: Int,
    onSelectTab: (Int) -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        HorizontalDivider(thickness = 1.dp, color = GothicBorder)
        NavigationBar(
            containerColor = GothicObsidian,
            tonalElevation = 0.dp,
        ) {
        Destinations.forEachIndexed { index, dest ->
            val selected = selectedTab == index
            NavigationBarItem(
                selected = selected,
                onClick = { onSelectTab(index) },
                icon = {
                    val iconScale by animateFloatAsState(
                        targetValue = if (selected) 1.12f else 1f,
                        animationSpec = MaterialTheme.motionScheme.fastSpatialSpec(),
                        label = "nav_icon_scale",
                    )
                    Icon(
                        imageVector = if (selected) dest.selectedIcon else dest.unselectedIcon,
                        contentDescription = dest.label,
                        modifier = Modifier.graphicsLayer {
                            scaleX = iconScale
                            scaleY = iconScale
                        },
                    )
                },
                label = {
                    Text(
                        text = dest.label,
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                        maxLines = 1,
                        softWrap = false,
                        overflow = TextOverflow.Ellipsis,
                    )
                },
                colors = NavigationBarItemDefaults.colors(
                    selectedIconColor = GothicAmethystGlow,
                    selectedTextColor = GothicSilver,
                    indicatorColor = GothicAmethyst.copy(alpha = 0.22f),
                    unselectedIconColor = GothicDimSilver,
                    unselectedTextColor = GothicDimSilver,
                ),
            )
        }
        }
    }
}

@Composable
private fun LandscapeNavigationRail(
    selectedTab: Int,
    onSelectTab: (Int) -> Unit,
) {
    Surface(
        color = GothicObsidian,
        border = BorderStroke(1.dp, GothicBorder),
        modifier = Modifier
            .width(74.dp)
            .fillMaxHeight(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(vertical = 8.dp, horizontal = 6.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterVertically),
        ) {
            Destinations.forEachIndexed { index, dest ->
                val selected = selectedTab == index
                Surface(
                    onClick = { onSelectTab(index) },
                    shape = RoundedCornerShape(14.dp),
                    color = if (selected) GothicAmethyst.copy(alpha = 0.22f) else Color.Transparent,
                    border = if (selected) BorderStroke(1.dp, GothicAmethyst.copy(alpha = 0.65f)) else null,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(
                        modifier = Modifier.padding(vertical = 7.dp, horizontal = 4.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        Icon(
                            imageVector = if (selected) dest.selectedIcon else dest.unselectedIcon,
                            contentDescription = dest.label,
                            tint = if (selected) MaterialTheme.colorScheme.onSecondaryContainer else GothicMutedSilver,
                            modifier = Modifier.size(20.dp),
                        )
                        Text(
                            text = dest.label,
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                            color = if (selected) MaterialTheme.colorScheme.onSecondaryContainer else GothicMutedSilver,
                            maxLines = 1,
                            softWrap = false,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }
    }
}

@Preview(showBackground = true, widthDp = 360, heightDp = 800)
@Composable
private fun LauncherPortraitPreview() {
    LauncherScreen()
}


@Composable
private fun VerifyAuditDialog(
    report: HorizonEngine.Companion.VerificationAuditReport,
    onDismiss: () -> Unit,
    onRunSetupAgain: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        icon = {
            Surface(
                modifier = Modifier.size(46.dp),
                shape = CircleShape,
                color = MaterialTheme.colorScheme.primaryContainer,
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = Icons.Rounded.Verified,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                    )
                }
            }
        },
        title = {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = "Verify & Setup Audit",
                    style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                )
                Spacer(modifier = Modifier.height(6.dp))
                Surface(
                    shape = RoundedCornerShape(50),
                    color = if (report.readyToPlay) {
                        MaterialTheme.colorScheme.primaryContainer
                    } else {
                        MaterialTheme.colorScheme.errorContainer
                    },
                ) {
                    Text(
                        text = "Grade: ${report.grade} (${report.scorePercent}%)",
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp),
                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.ExtraBold),
                        color = if (report.readyToPlay) {
                            MaterialTheme.colorScheme.onPrimaryContainer
                        } else {
                            MaterialTheme.colorScheme.onErrorContainer
                        },
                    )
                }
            }
        },
        text = {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = report.summary,
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                )
                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                report.items.forEach { item ->
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = GothicSurface,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = item.name,
                                    style = MaterialTheme.typography.bodySmall.copy(fontWeight = FontWeight.Bold),
                                )
                                Text(
                                    text = item.detail,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothicMutedSilver,
                                )
                            }
                            Icon(
                                imageVector = if (item.passed) Icons.Rounded.CheckCircle else Icons.Rounded.ErrorOutline,
                                contentDescription = null,
                                tint = if (item.passed) GothicSuccess else MaterialTheme.colorScheme.error,
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            val ctx = LocalContext.current
            val dlgScope = rememberCoroutineScope()
            var repairing by remember { mutableStateOf(false) }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (!report.readyToPlay && report.scorePercent >= 50) {
                    FilledTonalButton(
                        enabled = !repairing,
                        onClick = {
                            repairing = true
                            dlgScope.launch {
                                withContext(Dispatchers.IO) {
                                    HorizonEngine(ctx).quickRepairMissingComponents()
                                }
                                repairing = false
                                onDismiss()
                            }
                        },
                    ) {
                        Text(if (repairing) "Repairing..." else "Quick Repair")
                    }
                }
                Button(onClick = onRunSetupAgain) {
                    Icon(Icons.Rounded.CloudDownload, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(if (report.readyToPlay) "Run Setup Again" else "Download & Repair")
                }
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("Close")
            }
        },
    )
}

@Composable
private fun CrashDetectorWindowDialog(
    crash: CrashReportData,
    onExportSaf: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        icon = {
            Surface(
                modifier = Modifier.size(46.dp),
                shape = CircleShape,
                color = MaterialTheme.colorScheme.errorContainer,
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Icon(
                        imageVector = Icons.Rounded.BugReport,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onErrorContainer,
                    )
                }
            }
        },
        title = {
            Column {
                Text(
                    text = crash.title,
                    style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                )
                Text(
                    text = "${crash.source} • ${crash.reportFile.name}",
                    style = MaterialTheme.typography.labelSmall,
                    color = GothicMutedSilver,
                )
            }
        },
        text = {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = MaterialTheme.colorScheme.errorContainer,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = crash.errorSummary,
                        modifier = Modifier.padding(12.dp),
                        color = MaterialTheme.colorScheme.onErrorContainer,
                        style = MaterialTheme.typography.bodySmall.copy(fontWeight = FontWeight.Bold),
                    )
                }

                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = GothicSurfaceElevated,
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 180.dp, max = 300.dp),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .verticalScroll(rememberScrollState())
                            .horizontalScroll(rememberScrollState())
                            .padding(10.dp),
                    ) {
                        Text(
                            text = crash.fullReportText,
                            fontFamily = FontFamily.Monospace,
                            fontSize = 10.sp,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                    }
                }
            }
        },
        confirmButton = {
            Button(onClick = onExportSaf) {
                Icon(Icons.Rounded.IosShare, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(modifier = Modifier.width(6.dp))
                Text("Export .txt via SAF")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("Dismiss")
            }
        },
    )
}

@Composable
private fun AppLauncherIconBadge(size: androidx.compose.ui.unit.Dp) {
    val context = LocalContext.current
    val iconBitmap = remember(context) {
        ContextCompat.getDrawable(context, R.mipmap.ic_launcher)
            ?.toBitmap(128, 128)
            ?.asImageBitmap()
    }
    Surface(
        modifier = Modifier.size(size),
        shape = SquircleShape,
        color = MaterialTheme.colorScheme.primaryContainer,
    ) {
        Box(contentAlignment = Alignment.Center) {
            if (iconBitmap != null) {
                Image(
                    bitmap = iconBitmap,
                    contentDescription = "Diamond Launcher",
                    modifier = Modifier.fillMaxSize(),
                )
            }
        }
    }
}


private val minecraftHeadBitmapCache = java.util.concurrent.ConcurrentHashMap<String, androidx.compose.ui.graphics.ImageBitmap>()

private fun buildProceduralSteveHead(): android.graphics.Bitmap {
    val bmp = android.graphics.Bitmap.createBitmap(8, 8, android.graphics.Bitmap.Config.ARGB_8888)
    val hair = 0xFF3B2618.toInt()
    val skin = 0xFFC69672.toInt()
    val skinDark = 0xFFB07E5B.toInt()
    val eyeWhite = 0xFFFFFFFF.toInt()
    val eyePupil = 0xFF4A3B8C.toInt()
    val nose = 0xFF9C694A.toInt()
    val mouth = 0xFF7B4A32.toInt()
    for (y in 0 until 8) {
        for (x in 0 until 8) {
            val c = when {
                y == 0 || y == 1 -> hair
                y == 2 && (x == 0 || x == 7) -> hair
                y == 4 && (x == 1 || x == 6) -> eyeWhite
                y == 4 && (x == 2 || x == 5) -> eyePupil
                y == 5 && (x == 3 || x == 4) -> nose
                y == 6 && (x in 2..5) -> mouth
                y == 7 && (x == 2 || x == 5) -> mouth
                y >= 6 && (x == 0 || x == 7) -> skinDark
                else -> skin
            }
            bmp.setPixel(x, y, c)
        }
    }
    return bmp
}

private fun cropMinecraftHeadFromSkin(skin: android.graphics.Bitmap): android.graphics.Bitmap? {
    if (skin.width < 64 || skin.height < 32) return null
    val scale = (skin.width / 64).coerceAtLeast(1)
    val cell = 8 * scale
    val out = android.graphics.Bitmap.createBitmap(cell, cell, android.graphics.Bitmap.Config.ARGB_8888)
    val canvas = android.graphics.Canvas(out)
    val paint = android.graphics.Paint().apply {
        isFilterBitmap = false
        isAntiAlias = false
    }
    val faceSrc = android.graphics.Rect(8 * scale, 8 * scale, 16 * scale, 16 * scale)
    val dst = android.graphics.Rect(0, 0, cell, cell)
    canvas.drawBitmap(skin, faceSrc, dst, paint)
    if (skin.width >= 48 * scale && skin.height >= 16 * scale) {
        val hatSrc = android.graphics.Rect(40 * scale, 8 * scale, 48 * scale, 16 * scale)
        canvas.drawBitmap(skin, hatSrc, dst, paint)
    }
    return out
}

@Composable
private fun MinecraftHeadAvatar(
    account: HorizonAccount?,
    size: Dp,
) {
    val context = LocalContext.current
    val skinUrl = account?.skinUrl?.trim().orEmpty()
    val cacheKey = remember(account?.uuid, skinUrl) {
        if (skinUrl.isNotEmpty()) "url:$skinUrl" else "local:${account?.uuid ?: "default"}"
    }
    var headBitmap by remember(cacheKey) {
        mutableStateOf(minecraftHeadBitmapCache[cacheKey])
    }

    LaunchedEffect(cacheKey) {
        if (headBitmap != null) return@LaunchedEffect
        val loaded = withContext(Dispatchers.IO) {
            runCatching {
                val localSkinFile = java.io.File(HorizonEngine.instanceDir(context), "horizon-skin.png")
                val rawSkin: android.graphics.Bitmap? = when {
                    skinUrl.isNotEmpty() -> {
                        val cacheDir = java.io.File(context.cacheDir, "skin_heads").apply { mkdirs() }
                        val safeKey = skinUrl.hashCode().toUInt().toString(16)
                        val cachedFile = java.io.File(cacheDir, "$safeKey.png")
                        if (!cachedFile.isFile || cachedFile.length() < 128L) {
                            val secureUrl = if (skinUrl.startsWith("http:" + "/" + "/")) {
                                "https:" + "/" + "/" + skinUrl.removePrefix("http:" + "/" + "/")
                            } else {
                                skinUrl
                            }
                            val conn = (java.net.URL(secureUrl).openConnection() as java.net.HttpURLConnection).apply {
                                connectTimeout = 6000
                                readTimeout = 6000
                                instanceFollowRedirects = true
                            }
                            try {
                                if (conn.responseCode in 200..299) {
                                    conn.inputStream.use { input ->
                                        cachedFile.outputStream().use { out -> input.copyTo(out) }
                                    }
                                }
                            } finally {
                                conn.disconnect()
                            }
                        }
                        if (cachedFile.isFile) {
                            android.graphics.BitmapFactory.decodeFile(cachedFile.absolutePath)
                        } else if (localSkinFile.isFile) {
                            android.graphics.BitmapFactory.decodeFile(localSkinFile.absolutePath)
                        } else {
                            null
                        }
                    }
                    localSkinFile.isFile -> android.graphics.BitmapFactory.decodeFile(localSkinFile.absolutePath)
                    else -> null
                }
                val cropped = rawSkin?.let { cropMinecraftHeadFromSkin(it) } ?: buildProceduralSteveHead()
                if (rawSkin != null && rawSkin !== cropped) {
                    rawSkin.recycle()
                }
                cropped.asImageBitmap()
            }.getOrNull()
        }
        if (loaded != null) {
            minecraftHeadBitmapCache[cacheKey] = loaded
            headBitmap = loaded
        }
    }

    Surface(
        shape = RoundedCornerShape(10.dp),
        color = GothicSurfaceElevated,
        modifier = Modifier
            .size(size)
            .border(1.dp, MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.65f), RoundedCornerShape(10.dp)),
    ) {
        val bmp = headBitmap
        if (bmp != null) {
            Image(
                bitmap = bmp,
                contentDescription = account?.name ?: "Player Head",
                contentScale = ContentScale.Crop,
                filterQuality = androidx.compose.ui.graphics.FilterQuality.None,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(MaterialTheme.colorScheme.primary),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = (account?.name?.firstOrNull()?.uppercaseChar() ?: 'P').toString(),
                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.ExtraBold),
                    color = MaterialTheme.colorScheme.onPrimary,
                )
            }
        }
    }
}


@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun ShaderPackOptionsDialog(
    engine: HorizonEngine,
    item: ManagedPackItem,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var model by remember(item.filePath) { mutableStateOf<ShaderPackOptionsModel?>(null) }
    var values by remember(item.filePath) { mutableStateOf<Map<String, String>>(emptyMap()) }
    var screenStack by remember(item.filePath) { mutableStateOf(listOf("root")) }
    var searchQuery by remember(item.filePath) { mutableStateOf("") }
    var statusText by remember(item.filePath) { mutableStateOf<String?>(null) }

    LaunchedEffect(item.filePath) {
        val loaded = withContext(Dispatchers.IO) { engine.loadShaderPackOptions(item) }
        model = loaded
        values = loaded.currentValues
    }

    val currentScreenId = screenStack.lastOrNull() ?: "root"
    val canGoBack = screenStack.size > 1

    Dialog(
        onDismissRequest = {
            if (canGoBack) {
                screenStack = screenStack.dropLast(1)
            } else {
                onDismiss()
            }
        },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.95f)
                .heightIn(min = 320.dp, max = 660.dp),
            shape = HeroCardShape,
            color = GothicSurface,
            tonalElevation = 6.dp,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                val m = model
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        modifier = Modifier.weight(1f),
                    ) {
                        IconButton(
                            onClick = {
                                if (canGoBack) screenStack = screenStack.dropLast(1) else onDismiss()
                            },
                            modifier = Modifier.size(34.dp),
                        ) {
                            Icon(
                                imageVector = if (canGoBack) Icons.AutoMirrored.Rounded.ArrowBack else Icons.Rounded.Close,
                                contentDescription = "Back",
                            )
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = m?.screenLabels?.get(currentScreenId) ?: item.title,
                                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = if (canGoBack) {
                                    screenStack.mapNotNull { m?.screenLabels?.get(it) }.joinToString(" › ")
                                } else {
                                    "Shader Pack Options • ${item.fileName}.txt"
                                },
                                style = MaterialTheme.typography.labelSmall,
                                color = GothicMutedSilver,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                    if (m != null && m.options.isNotEmpty()) {
                        TextButton(
                            onClick = {
                                values = m.options.mapValues { it.value.defaultValue }
                                statusText = "Reset to shaderpack defaults (tap Save to apply)"
                            },
                        ) {
                            Text("Reset", maxLines = 1, softWrap = false)
                        }
                    }
                }

                if (m == null) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(220.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            CircularProgressIndicator()
                            Text(
                                text = "Parsing shaders.properties & GLSL options...",
                                style = MaterialTheme.typography.bodySmall,
                                color = GothicMutedSilver,
                            )
                        }
                    }
                } else {
                    if (m.profiles.isNotEmpty() && currentScreenId == "root") {
                        LazyRow(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            items(m.profiles, key = { it.id }, contentType = { "shader_profile_chip" }) { prof ->
                                val isActiveProfile = prof.overrides.isNotEmpty() && prof.overrides.all { (k, v) ->
                                    values[k] == v
                                }
                                FilterChip(
                                    selected = isActiveProfile,
                                    onClick = {
                                        val next = values.toMutableMap()
                                        m.options.forEach { (k, def) -> next[k] = def.defaultValue }
                                        prof.overrides.forEach { (k, v) -> next[k] = v }
                                        values = next
                                        statusText = "Applied preset: ${prof.label}"
                                    },
                                    label = {
                                        Text(
                                            text = prof.label,
                                            fontWeight = if (isActiveProfile) FontWeight.Bold else FontWeight.Medium,
                                            maxLines = 1,
                                            softWrap = false,
                                        )
                                    },
                                )
                            }
                        }
                    }

                    if (m.options.size > 8 && currentScreenId == "root") {
                        OutlinedTextField(
                            value = searchQuery,
                            onValueChange = { searchQuery = it },
                            singleLine = true,
                            placeholder = { Text("Search shader options...", style = MaterialTheme.typography.bodySmall) },
                            leadingIcon = { Icon(Icons.Rounded.Search, contentDescription = null, modifier = Modifier.size(18.dp)) },
                            trailingIcon = {
                                if (searchQuery.isNotEmpty()) {
                                    IconButton(onClick = { searchQuery = "" }) {
                                        Icon(Icons.Rounded.Close, contentDescription = "Clear", modifier = Modifier.size(16.dp))
                                    }
                                }
                            },
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(14.dp),
                        )
                    }

                    if (m.parseNote != null && m.screens.isEmpty()) {
                        Surface(
                            shape = TileCardShape,
                            color = GothicObsidian,
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(
                                text = m.parseNote,
                                modifier = Modifier.padding(16.dp),
                                style = MaterialTheme.typography.bodyMedium,
                                color = GothicMutedSilver,
                            )
                        }
                    } else {
                        val shaderSlideSpec = MaterialTheme.motionScheme.fastSpatialSpec<IntOffset>()
                        val shaderFadeSpec = MaterialTheme.motionScheme.fastEffectsSpec<Float>()
                        AnimatedContent(
                            targetState = Pair(currentScreenId, searchQuery.trim().lowercase(Locale.US)),
                            transitionSpec = {
                                (fadeIn(shaderFadeSpec) + slideInHorizontally(shaderSlideSpec) { it / 8 }) togetherWith
                                    (fadeOut(shaderFadeSpec) + slideOutHorizontally(shaderSlideSpec) { -it / 8 })
                            },
                            modifier = Modifier
                                .fillMaxWidth()
                                .weight(1f, fill = false),
                            label = "shader_options_viewport",
                        ) { (sid, q) ->
                            val entries: List<ShaderScreenEntry> = if (q.isNotEmpty()) {
                                m.options.values
                                    .filter { it.label.lowercase(Locale.US).contains(q) || it.key.lowercase(Locale.US).contains(q) }
                                    .take(80)
                                    .map { ShaderScreenEntry.Option(it.key) }
                            } else {
                                m.screens[sid].orEmpty()
                            }

                            LazyColumn(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .heightIn(max = 380.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                items(entries.size, key = { idx -> "${sid}_${idx}_${entries[idx]}" }, contentType = { "shader_option_entry" }) { idx ->
                                    when (val entry = entries[idx]) {
                                        is ShaderScreenEntry.ProfileSelector -> {}
                                        is ShaderScreenEntry.SubScreen -> {
                                            Surface(
                                                shape = TileCardShape,
                                                color = GothicObsidian,
                                                modifier = Modifier
                                                    .fillMaxWidth()
                                                    .clip(TileCardShape)
                                                    .clickable {
                                                        screenStack = screenStack + entry.screenId
                                                    },
                                            ) {
                                                Row(
                                                    modifier = Modifier
                                                        .fillMaxWidth()
                                                        .padding(horizontal = 14.dp, vertical = 12.dp),
                                                    verticalAlignment = Alignment.CenterVertically,
                                                    horizontalArrangement = Arrangement.SpaceBetween,
                                                ) {
                                                    Column(modifier = Modifier.weight(1f)) {
                                                        Text(
                                                            text = entry.label,
                                                            style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                                                            maxLines = 1,
                                                            overflow = TextOverflow.Ellipsis,
                                                        )
                                                        val subCount = m.screens[entry.screenId]?.size ?: 0
                                                        Text(
                                                            text = "$subCount items",
                                                            style = MaterialTheme.typography.labelSmall,
                                                            color = GothicMutedSilver,
                                                        )
                                                    }
                                                    Icon(
                                                        imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                                                        contentDescription = null,
                                                        tint = MaterialTheme.colorScheme.primary,
                                                    )
                                                }
                                            }
                                        }
                                        is ShaderScreenEntry.Option -> {
                                            val opt = m.options[entry.key]
                                            if (opt != null) {
                                                val curVal = values[opt.key] ?: opt.defaultValue
                                                val isModified = curVal != opt.defaultValue
                                                Surface(
                                                    shape = TileCardShape,
                                                    color = if (isModified) {
                                                        MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.45f)
                                                    } else {
                                                        GothicObsidian
                                                    },
                                                    modifier = Modifier.fillMaxWidth(),
                                                ) {
                                                    Row(
                                                        modifier = Modifier
                                                            .fillMaxWidth()
                                                            .padding(horizontal = 14.dp, vertical = 10.dp),
                                                        verticalAlignment = Alignment.CenterVertically,
                                                        horizontalArrangement = Arrangement.SpaceBetween,
                                                    ) {
                                                        Column(modifier = Modifier.weight(1f)) {
                                                            Text(
                                                                text = opt.label,
                                                                style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium),
                                                                maxLines = 1,
                                                                overflow = TextOverflow.Ellipsis,
                                                            )
                                                            if (opt.comment.isNotEmpty()) {
                                                                Text(
                                                                    text = opt.comment,
                                                                    style = MaterialTheme.typography.labelSmall,
                                                                    color = GothicMutedSilver,
                                                                    maxLines = 2,
                                                                    overflow = TextOverflow.Ellipsis,
                                                                )
                                                            }
                                                        }
                                                        Spacer(modifier = Modifier.width(8.dp))
                                                        if (opt.isBoolean) {
                                                            Switch(
                                                                checked = curVal.equals("true", ignoreCase = true),
                                                                onCheckedChange = { checked ->
                                                                    values = values + (opt.key to if (checked) "true" else "false")
                                                                },
                                                            )
                                                        } else {
                                                            val choices = opt.allowedValues.ifEmpty { listOf(curVal) }
                                                            val curIdx = choices.indexOf(curVal).coerceAtLeast(0)
                                                            val displayVal = opt.valueLabels[curVal] ?: curVal
                                                            FilledTonalButton(
                                                                onClick = {
                                                                    val nextVal = choices[(curIdx + 1) % choices.size]
                                                                    values = values + (opt.key to nextVal)
                                                                },
                                                                shape = RoundedCornerShape(10.dp),
                                                                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
                                                                modifier = Modifier.height(34.dp),
                                                            ) {
                                                                Text(
                                                                    text = displayVal,
                                                                    style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                                                    maxLines = 1,
                                                                    softWrap = false,
                                                                )
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    statusText?.let { msg ->
                        Text(
                            text = msg,
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.End,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        TextButton(onClick = onDismiss) {
                            Text("Cancel")
                        }
                        Spacer(modifier = Modifier.width(8.dp))
                        Button(
                            onClick = {
                                scope.launch {
                                    val saved = withContext(Dispatchers.IO) {
                                        engine.saveShaderPackOptions(m, values)
                                    }
                                    statusText = if (saved) "Saved to ${item.fileName}.txt" else "Failed to write options file"
                                    if (saved) {
                                        delay(260)
                                        onDismiss()
                                    }
                                }
                            },
                            shape = RoundedCornerShape(12.dp),
                        ) {
                            Icon(Icons.Rounded.Check, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(modifier = Modifier.width(6.dp))
                            Text("Save & Apply", fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun DmodValidationDialog(
    modTitle: String,
    report: DmodValidationReport,
    onDismiss: () -> Unit,
) {
    val headerBg = when (report.status) {
        DmodValidationStatus.ERROR -> MaterialTheme.colorScheme.errorContainer
        DmodValidationStatus.WARN -> MaterialTheme.colorScheme.tertiaryContainer
        DmodValidationStatus.OK -> MaterialTheme.colorScheme.secondaryContainer
    }
    val headerFg = when (report.status) {
        DmodValidationStatus.ERROR -> MaterialTheme.colorScheme.onErrorContainer
        DmodValidationStatus.WARN -> MaterialTheme.colorScheme.onTertiaryContainer
        DmodValidationStatus.OK -> MaterialTheme.colorScheme.onSecondaryContainer
    }
    val statusTitle = when (report.status) {
        DmodValidationStatus.ERROR -> "Mod Errors Detected (${report.errors.size})"
        DmodValidationStatus.WARN -> "Mod Warnings (${report.warnings.size})"
        DmodValidationStatus.OK -> "Mod Validated • Ready"
    }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(max = 560.dp),
            shape = HeroCardShape,
            color = GothicSurface,
            tonalElevation = 6.dp,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(18.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Surface(
                    shape = TileCardShape,
                    color = headerBg,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier.padding(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Icon(
                            imageVector = if (report.status == DmodValidationStatus.OK) Icons.Rounded.CheckCircle else Icons.Rounded.ErrorOutline,
                            contentDescription = null,
                            tint = headerFg,
                            modifier = Modifier.size(24.dp),
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = modTitle,
                                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                color = headerFg,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = "$statusTitle • DiamondAPI 1.0.1.00 • ${report.wasmBytesSize / 1024} KiB WASM",
                                style = MaterialTheme.typography.labelSmall,
                                color = headerFg,
                            )
                        }
                    }
                }

                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f, fill = false)
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (report.errors.isNotEmpty()) {
                        Text(
                            text = "Errors (Must Fix Before Launch)",
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                            color = MaterialTheme.colorScheme.error,
                        )
                        report.errors.forEach { err ->
                            Surface(
                                shape = RoundedCornerShape(10.dp),
                                color = MaterialTheme.colorScheme.errorContainer.copy(alpha = 0.55f),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(
                                    text = "• $err",
                                    modifier = Modifier.padding(10.dp),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onErrorContainer,
                                )
                            }
                        }
                    }

                    if (report.warnings.isNotEmpty()) {
                        Text(
                            text = "Warnings",
                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                            color = MaterialTheme.colorScheme.tertiary,
                        )
                        report.warnings.forEach { warn ->
                            Surface(
                                shape = RoundedCornerShape(10.dp),
                                color = MaterialTheme.colorScheme.tertiaryContainer.copy(alpha = 0.55f),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(
                                    text = "• $warn",
                                    modifier = Modifier.padding(10.dp),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onTertiaryContainer,
                                )
                            }
                        }
                    }

                    if (report.exportedHooks.isNotEmpty()) {
                        Text(
                            text = "Exported Hooks (${report.exportedHooks.size})",
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                            color = MaterialTheme.colorScheme.primary,
                        )
                        Text(
                            text = report.exportedHooks.joinToString(", "),
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                        )
                    }

                    if (report.importedHostFns.isNotEmpty()) {
                        Text(
                            text = "Host Imports (${report.importedHostFns.size})",
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                            color = MaterialTheme.colorScheme.primary,
                        )
                        Text(
                            text = report.importedHostFns.take(30).joinToString(", ") + if (report.importedHostFns.size > 30) " (+${report.importedHostFns.size - 30} more)" else "",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothicMutedSilver,
                        )
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End,
                ) {
                    Button(onClick = onDismiss, shape = RoundedCornerShape(12.dp)) {
                        Text("Close", fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ControlPresetPickerBottomSheet(
    availableLayouts: List<TouchControlLayout>,
    activeLayoutName: String,
    onDismiss: () -> Unit,
    onSelectForEdit: (TouchControlLayout) -> Unit,
    onSetActive: (TouchControlLayout) -> Unit,
    onCreateNew: () -> Unit,
    onImportJson: () -> Unit,
    onExportJson: (String) -> Unit,
    onOpenConverter: () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val defaultLayout = availableLayouts.firstOrNull {
        it.name.equals(TouchControlsManager.DEFAULT_LAYOUT_NAME, ignoreCase = true)
    } ?: TouchControlsManager.buildDefaultLayout()
    val customLayouts = availableLayouts.filterNot {
        it.name.equals(TouchControlsManager.DEFAULT_LAYOUT_NAME, ignoreCase = true)
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        shape = RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp),
        containerColor = GothicObsidian,
        dragHandle = { BottomSheetDefaults.DragHandle() },
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp)
                .padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Surface(
                    modifier = Modifier.size(44.dp),
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.primaryContainer,
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            imageVector = Icons.Rounded.Gamepad,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onPrimaryContainer,
                        )
                    }
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Control Presets",
                        style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    Text(
                        text = "Tap a preset to edit, set active, or import/export (.json)",
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                }
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = 320.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                val defaultActive = activeLayoutName.equals(defaultLayout.name, ignoreCase = true)
                Surface(
                    onClick = { onSelectForEdit(defaultLayout) },
                    shape = RoundedCornerShape(18.dp),
                    color = if (defaultActive) {
                        MaterialTheme.colorScheme.primaryContainer
                    } else {
                        GothicSurface
                    },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(
                                    text = defaultLayout.name,
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = if (defaultActive) {
                                        MaterialTheme.colorScheme.onPrimaryContainer
                                    } else {
                                        MaterialTheme.colorScheme.onSurface
                                    },
                                )
                                if (defaultActive) {
                                    Surface(
                                        shape = RoundedCornerShape(8.dp),
                                        color = MaterialTheme.colorScheme.primary,
                                    ) {
                                        Row(
                                            modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = Arrangement.spacedBy(3.dp),
                                        ) {
                                            Icon(
                                                imageVector = Icons.Rounded.CheckCircle,
                                                contentDescription = null,
                                                tint = MaterialTheme.colorScheme.onPrimary,
                                                modifier = Modifier.size(12.dp),
                                            )
                                            Text(
                                                text = "ACTIVE",
                                                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                                color = MaterialTheme.colorScheme.onPrimary,
                                            )
                                        }
                                    }
                                }
                            }
                            Text(
                                text = "Author: ${TouchControlsManager.DEFAULT_AUTHOR} • ${defaultLayout.buttons.size} buttons",
                                style = MaterialTheme.typography.bodySmall,
                                color = if (defaultActive) {
                                    MaterialTheme.colorScheme.onPrimaryContainer.copy(alpha = 0.85f)
                                } else {
                                    GothicMutedSilver
                                },
                            )
                        }
                        if (!defaultActive) {
                            FilledTonalButton(
                                onClick = { onSetActive(defaultLayout) },
                                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                                shape = RoundedCornerShape(12.dp),
                            ) {
                                Text("Use", style = MaterialTheme.typography.labelMedium)
                            }
                        }
                    }
                }

                if (customLayouts.isNotEmpty()) {
                    Text(
                        text = "Custom Presets (Touch_Controls/)",
                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                    customLayouts.forEach { layout ->
                        val isActive = activeLayoutName.equals(layout.name, ignoreCase = true)
                        Surface(
                            onClick = { onSelectForEdit(layout) },
                            shape = RoundedCornerShape(18.dp),
                            color = if (isActive) {
                                MaterialTheme.colorScheme.primaryContainer
                            } else {
                                GothicSurface
                            },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 14.dp, vertical = 12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    ) {
                                        Text(
                                            text = layout.name,
                                            style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                            color = if (isActive) {
                                                MaterialTheme.colorScheme.onPrimaryContainer
                                            } else {
                                                MaterialTheme.colorScheme.onSurface
                                            },
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                        if (isActive) {
                                            Surface(
                                                shape = RoundedCornerShape(8.dp),
                                                color = MaterialTheme.colorScheme.primary,
                                            ) {
                                                Row(
                                                    modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp),
                                                    verticalAlignment = Alignment.CenterVertically,
                                                    horizontalArrangement = Arrangement.spacedBy(3.dp),
                                                ) {
                                                    Icon(
                                                        imageVector = Icons.Rounded.CheckCircle,
                                                        contentDescription = null,
                                                        tint = MaterialTheme.colorScheme.onPrimary,
                                                        modifier = Modifier.size(12.dp),
                                                    )
                                                    Text(
                                                        text = "ACTIVE",
                                                        style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                                        color = MaterialTheme.colorScheme.onPrimary,
                                                    )
                                                }
                                            }
                                        }
                                    }
                                    Text(
                                        text = "Author: ${layout.author} • ${layout.buttons.size} buttons",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = if (isActive) {
                                            MaterialTheme.colorScheme.onPrimaryContainer.copy(alpha = 0.85f)
                                        } else {
                                            GothicMutedSilver
                                        },
                                    )
                                }
                                if (!isActive) {
                                    FilledTonalButton(
                                        onClick = { onSetActive(layout) },
                                        contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                                        shape = RoundedCornerShape(12.dp),
                                    ) {
                                        Text("Use", style = MaterialTheme.typography.labelMedium)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                FilledTonalButton(
                    onClick = onImportJson,
                    modifier = Modifier.weight(1f),
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.FileUpload,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Import (.json)", maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                OutlinedButton(
                    onClick = { onExportJson(activeLayoutName) },
                    modifier = Modifier.weight(1f),
                    shape = RoundedCornerShape(14.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.FileDownload,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text("Export (.json)", maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }

            FilledTonalButton(
                onClick = onOpenConverter,
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(14.dp),
            ) {
                Icon(
                    imageVector = Icons.Rounded.AutoAwesome,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(modifier = Modifier.width(6.dp))
                Text(
                    text = "Convert Controls (Zalith / Mojo / DroidBridge)",
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }

            Button(
                onClick = onCreateNew,
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(14.dp),
            ) {
                Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(modifier = Modifier.width(6.dp))
                Text("Create New Controls", fontWeight = FontWeight.Bold)
            }
        }
    }
}


@Immutable
private data class GoogleFShaderConfig(
    val qualityPreset: String = "1",
    val shadowQuality: String = "2",
    val pbrReflections: String = "1",
    val waterQuality: String = "1",
    val atmosphericFog: String = "1",
    val toneMapping: String = "0",
    val exposure: Float = 1.00f,
    val bloomStrength: Float = 0.25f,
    val ambientOcclusion: String = "1",
) {
    val preset: String
        get() = when (qualityPreset) {
            "0" -> "Low"
            "2" -> "High"
            "3" -> "Ultra"
            else -> "Medium"
        }
}

private fun googleFOptionsTxtFile(engine: HorizonEngine): File =
    File(File(engine.gameHomeDir, PackKind.SHADER.folderName), ShaderPackOptionsEngine.GOOGLEF_OPTIONS_FILE_NAME)

private fun googleFConfigFromMap(values: Map<String, String>): GoogleFShaderConfig = GoogleFShaderConfig(
    qualityPreset = values["quality_preset"]?.takeIf { it in listOf("0", "1", "2", "3") } ?: "1",
    shadowQuality = values["shadow_quality"]?.takeIf { it in listOf("0", "1", "2", "3") } ?: "2",
    pbrReflections = values["pbr_reflections"]?.takeIf { it in listOf("0", "1", "2") } ?: "1",
    waterQuality = values["water_quality"]?.takeIf { it in listOf("0", "1", "2") } ?: "1",
    atmosphericFog = values["atmospheric_fog"]?.takeIf { it in listOf("0", "1", "2") } ?: "1",
    toneMapping = values["tone_mapping"]?.takeIf { it in listOf("0", "1", "2", "3") } ?: "0",
    exposure = values["exposure"]?.toFloatOrNull()?.coerceIn(0.50f, 2.00f) ?: 1.00f,
    bloomStrength = values["bloom_strength"]?.toFloatOrNull()?.coerceIn(0.0f, 1.0f) ?: 0.25f,
    ambientOcclusion = values["ambient_occlusion"]?.takeIf { it in listOf("0", "1", "2") } ?: "1",
)

private fun googleFConfigToMap(config: GoogleFShaderConfig): Map<String, String> = linkedMapOf(
    "quality_preset" to config.qualityPreset,
    "shadow_quality" to config.shadowQuality,
    "pbr_reflections" to config.pbrReflections,
    "water_quality" to config.waterQuality,
    "atmospheric_fog" to config.atmosphericFog,
    "tone_mapping" to config.toneMapping,
    "exposure" to String.format(Locale.US, "%.2f", config.exposure),
    "bloom_strength" to String.format(Locale.US, "%.2f", config.bloomStrength),
    "ambient_occlusion" to config.ambientOcclusion,
)

private fun loadGoogleFShaderConfig(engine: HorizonEngine): GoogleFShaderConfig {
    val model = ShaderPackOptionsEngine.loadGoogleFShaderOptions(googleFOptionsTxtFile(engine))
    return googleFConfigFromMap(model.currentValues)
}

private fun saveGoogleFShaderConfig(
    engine: HorizonEngine,
    config: GoogleFShaderConfig,
    settings: HorizonSettings,
    onUpdateSettings: (HorizonSettings) -> Unit,
) {
    val optionsFile = googleFOptionsTxtFile(engine)
    ShaderPackOptionsEngine.saveShaderPackOptions(
        optionsTxtFile = optionsFile,
        values = googleFConfigToMap(config),
        defaults = emptyMap(),
    )
    val shadowStrength = when (config.shadowQuality) {
        "0" -> 0
        "1" -> 45
        "2" -> 75
        else -> 100
    }
    onUpdateSettings(
        settings.copy(
            shaderShadowStrength = shadowStrength,
            shaderBloomStrength = (config.bloomStrength * 100f).roundToInt().coerceIn(0, 100),
            shaderWaterReflections = config.waterQuality != "0" && config.pbrReflections != "0",
            fogEnabled = config.atmosphericFog != "0",
        ),
    )
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun GoogleFBuiltInShaderCard(
    enabled: Boolean,
    activePreset: String,
    onToggle: (Boolean) -> Unit,
    onOpenSettings: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val cardInteractionSource = remember { MutableInteractionSource() }
    val isPressed by cardInteractionSource.collectIsPressedAsState()
    val pressScale by animateFloatAsState(
        targetValue = if (isPressed) 0.985f else 1f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMedium,
        ),
        label = "googlef_card_press_scale",
    )
    val cardBorderColor by animateColorAsState(
        targetValue = if (enabled) GothicAmethyst else GothicBorderHighlight,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "googlef_border_color",
    )
    val cardBorderWidth by animateDpAsState(
        targetValue = if (enabled) 1.5.dp else 1.dp,
        animationSpec = MaterialTheme.motionScheme.fastSpatialSpec(),
        label = "googlef_border_width",
    )
    val cardTonalElevation by animateDpAsState(
        targetValue = if (enabled) 3.dp else 0.dp,
        animationSpec = MaterialTheme.motionScheme.fastSpatialSpec(),
        label = "googlef_tonal_elevation",
    )
    val iconContainerColor by animateColorAsState(
        targetValue = if (enabled) GothicAmethyst.copy(alpha = 0.24f) else GothicSurface,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "googlef_icon_bg",
    )
    val iconBorderColor by animateColorAsState(
        targetValue = if (enabled) GothicAmethystGlow else GothicBorder,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "googlef_icon_border",
    )
    val iconTint by animateColorAsState(
        targetValue = if (enabled) GothicAmethystGlow else GothicMutedSilver,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "googlef_icon_tint",
    )
    val statusTextColor by animateColorAsState(
        targetValue = if (enabled) GothicSuccess else GothicDimSilver,
        animationSpec = MaterialTheme.motionScheme.fastEffectsSpec(),
        label = "googlef_status_color",
    )

    Surface(
        onClick = { onToggle(!enabled) },
        interactionSource = cardInteractionSource,
        modifier = modifier
            .fillMaxWidth()
            .graphicsLayer {
                scaleX = pressScale
                scaleY = pressScale
            }
            .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
        shape = HeroCardShape,
        color = GothicObsidian,
        tonalElevation = cardTonalElevation,
        border = BorderStroke(
            width = cardBorderWidth,
            color = cardBorderColor,
        ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(16.dp)
                .animateContentSize(animationSpec = MaterialTheme.motionScheme.fastSpatialSpec()),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Surface(
                    modifier = Modifier.size(44.dp),
                    shape = RoundedCornerShape(14.dp),
                    color = iconContainerColor,
                    border = BorderStroke(1.dp, iconBorderColor),
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            imageVector = Icons.Rounded.AutoAwesome,
                            contentDescription = null,
                            tint = iconTint,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                }
                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = ShaderPackOptionsEngine.GOOGLEF_SHADER_TITLE,
                            fontFamily = DiamondSansFontFamily,
                            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                            color = GothicSilver,
                        )
                        Surface(
                            shape = RoundedCornerShape(8.dp),
                            color = GothicAmethyst.copy(alpha = 0.22f),
                            border = BorderStroke(1.dp, GothicAmethyst.copy(alpha = 0.6f)),
                        ) {
                            Text(
                                text = "BUILT-IN",
                                fontFamily = DiamondSansFontFamily,
                                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
                                color = GothicAmethystGlow,
                                modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp),
                            )
                        }
                    }
                    Text(
                        text = "Native mobile PBR • Preset: $activePreset • API 1.0.1.00",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Switch(
                    checked = enabled,
                    onCheckedChange = onToggle,
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Surface(
                    shape = RoundedCornerShape(12.dp),
                    color = GothicSurface,
                    border = BorderStroke(1.dp, GothicBorder),
                    modifier = Modifier.weight(1f),
                ) {
                    Text(
                        text = if (enabled) "Active • Filament PBR & ACES/AgX Tone Mapping" else "Tap toggle to activate built-in PBR shader",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelSmall,
                        color = statusTextColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
                    )
                }
                OutlinedButton(
                    onClick = onOpenSettings,
                    shape = RoundedCornerShape(14.dp),
                    border = BorderStroke(1.dp, GothicAmethyst.copy(alpha = 0.7f)),
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Tune,
                        contentDescription = null,
                        tint = GothicAmethystGlow,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = "Settings",
                        fontFamily = DiamondSansFontFamily,
                        fontWeight = FontWeight.SemiBold,
                        color = GothicSilver,
                    )
                }
            }
        }
    }
}

@Composable
private fun GoogleFShaderSettingsDialog(
    engine: HorizonEngine,
    settings: HorizonSettings,
    onUpdateSettings: (HorizonSettings) -> Unit,
    onSaved: (GoogleFShaderConfig) -> Unit,
    onDismiss: () -> Unit,
) {
    var config by remember { mutableStateOf(loadGoogleFShaderConfig(engine)) }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.94f)
                .heightIn(max = 720.dp),
            shape = HeroCardShape,
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorderHighlight),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(18.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "googleF shader Settings",
                            fontFamily = DiamondSansFontFamily,
                            style = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold),
                            color = GothicSilver,
                        )
                        Text(
                            text = "Native Mobile PBR • shaderpacks/${ShaderPackOptionsEngine.GOOGLEF_OPTIONS_FILE_NAME} • API 1.0.1.00",
                            fontFamily = DiamondSansFontFamily,
                            style = MaterialTheme.typography.labelSmall,
                            color = GothicMutedSilver,
                        )
                    }
                    IconButton(onClick = onDismiss) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Close",
                            tint = GothicMutedSilver,
                        )
                    }
                }

                HorizontalDivider(color = GothicBorder)

                Column(
                    modifier = Modifier
                        .weight(1f, fill = false)
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    GoogleFChoiceSection(
                        title = "Preset",
                        subtitle = "Default: Medium • tunes shadow, PBR, water, fog, bloom & AO",
                        options = listOf("0" to "Low", "1" to "Medium", "2" to "High", "3" to "Ultra"),
                        selectedValue = config.qualityPreset,
                        onSelect = { presetVal ->
                            val updated = ShaderPackOptionsEngine.applyGoogleFQualityPreset(
                                googleFConfigToMap(config),
                                presetVal,
                            )
                            config = googleFConfigFromMap(updated)
                        },
                    )

                    GoogleFChoiceSection(
                        title = "Shadow Quality",
                        subtitle = "Sun and moon shadow map resolution & filtering",
                        options = listOf("0" to "Off", "1" to "Low 512", "2" to "Medium 1024", "3" to "High 2048"),
                        selectedValue = config.shadowQuality,
                        onSelect = { config = config.copy(shadowQuality = it) },
                    )

                    GoogleFChoiceSection(
                        title = "PBR Reflections",
                        subtitle = "GGX microfacet specular & split-sum hemisphere IBL",
                        options = listOf("0" to "Off", "1" to "Fast Sky", "2" to "Full Filament GGX"),
                        selectedValue = config.pbrReflections,
                        onSelect = { config = config.copy(pbrReflections = it) },
                    )

                    GoogleFChoiceSection(
                        title = "Water Quality",
                        subtitle = "Fast tint, Fresnel waves, or full planar reflections",
                        options = listOf("0" to "Fast", "1" to "Fresnel Waves", "2" to "Full Reflective"),
                        selectedValue = config.waterQuality,
                        onSelect = { config = config.copy(waterQuality = it) },
                    )

                    GoogleFChoiceSection(
                        title = "Atmospheric Fog",
                        subtitle = "Distance fog & aerial perspective scattering",
                        options = listOf("0" to "Off", "1" to "Fast", "2" to "Rayleigh + Mie"),
                        selectedValue = config.atmosphericFog,
                        onSelect = { config = config.copy(atmosphericFog = it) },
                    )

                    GoogleFChoiceSection(
                        title = "Tone Mapping",
                        subtitle = "HDR-to-SDR filmic display transform",
                        options = listOf("0" to "ACES Filmic", "1" to "AgX", "2" to "Neutral", "3" to "Reinhard"),
                        selectedValue = config.toneMapping,
                        onSelect = { config = config.copy(toneMapping = it) },
                    )

                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = TileCardShape,
                        color = GothicSurface,
                        border = BorderStroke(1.dp, GothicBorder),
                    ) {
                        Column(
                            modifier = Modifier.padding(14.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "Exposure",
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                )
                                Text(
                                    text = String.format(Locale.US, "%.2f", config.exposure),
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                                    color = GothicAmethystGlow,
                                )
                            }
                            Slider(
                                value = config.exposure,
                                onValueChange = { config = config.copy(exposure = (it * 20f).roundToInt() / 20f) },
                                valueRange = 0.50f..2.00f,
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "Bloom",
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                    color = GothicSilver,
                                )
                                Text(
                                    text = String.format(Locale.US, "%.2f", config.bloomStrength),
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                                    color = GothicAmethystGlow,
                                )
                            }
                            Slider(
                                value = config.bloomStrength,
                                onValueChange = { config = config.copy(bloomStrength = ((it * 20f).roundToInt() / 20f).coerceIn(0.0f, 1.0f)) },
                                valueRange = 0.0f..1.0f,
                            )
                        }
                    }

                    GoogleFChoiceSection(
                        title = "Ambient Occlusion",
                        subtitle = "Screen-space crevice darkening in block corners",
                        options = listOf("0" to "Off", "1" to "Low", "2" to "High"),
                        selectedValue = config.ambientOcclusion,
                        onSelect = { config = config.copy(ambientOcclusion = it) },
                    )
                }

                HorizontalDivider(color = GothicBorder)

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    OutlinedButton(
                        onClick = {
                            val reset = ShaderPackOptionsEngine.applyGoogleFQualityPreset(
                                googleFConfigToMap(GoogleFShaderConfig()),
                                "1",
                            )
                            config = googleFConfigFromMap(reset)
                        },
                        shape = RoundedCornerShape(14.dp),
                        border = BorderStroke(1.dp, GothicBorderHighlight),
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(
                            text = "Reset Medium",
                            fontFamily = DiamondSansFontFamily,
                            color = GothicSilver,
                        )
                    }
                    Button(
                        onClick = {
                            saveGoogleFShaderConfig(engine, config, settings, onUpdateSettings)
                            onSaved(config)
                        },
                        shape = RoundedCornerShape(14.dp),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = GothicAmethyst,
                            contentColor = GothicPitchBlack,
                        ),
                        modifier = Modifier.weight(1.3f),
                    ) {
                        Text(
                            text = "Save & Apply",
                            fontFamily = DiamondSansFontFamily,
                            fontWeight = FontWeight.Bold,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun GoogleFChoiceSection(
    title: String,
    subtitle: String,
    options: List<Pair<String, String>>,
    selectedValue: String,
    onSelect: (String) -> Unit,
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = TileCardShape,
        color = GothicSurface,
        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Column(
            modifier = Modifier.padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = title,
                fontFamily = DiamondSansFontFamily,
                style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                color = GothicSilver,
            )
            Text(
                text = subtitle,
                fontFamily = DiamondSansFontFamily,
                style = MaterialTheme.typography.labelSmall,
                color = GothicMutedSilver,
            )
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                options.forEach { (value, label) ->
                    val isSel = selectedValue == value
                    FilterChip(
                        selected = isSel,
                        onClick = { onSelect(value) },
                        shape = RoundedCornerShape(12.dp),
                        colors = FilterChipDefaults.filterChipColors(
                            containerColor = GothicObsidian,
                            labelColor = GothicMutedSilver,
                            selectedContainerColor = GothicAmethyst.copy(alpha = 0.24f),
                            selectedLabelColor = GothicSilver,
                        ),
                        border = FilterChipDefaults.filterChipBorder(
                            enabled = true,
                            selected = isSel,
                            borderColor = GothicBorder,
                            selectedBorderColor = GothicAmethyst,
                            borderWidth = 1.dp,
                            selectedBorderWidth = 1.dp,
                        ),
                        label = {
                            Text(
                                text = label,
                                fontFamily = DiamondSansFontFamily,
                                fontWeight = if (isSel) FontWeight.Bold else FontWeight.Medium,
                            )
                        },
                    )
                }
            }
        }
    }
}
