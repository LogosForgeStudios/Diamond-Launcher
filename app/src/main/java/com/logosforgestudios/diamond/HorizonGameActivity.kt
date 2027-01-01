package com.logosforgestudios.diamond

import android.animation.ValueAnimator
import android.app.Dialog
import android.app.NativeActivity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioTrack
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.os.SystemClock
import android.speech.tts.TextToSpeech
import java.util.Locale
import android.text.InputType
import android.util.TypedValue
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.Window
import android.view.animation.DecelerateInterpolator
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.view.animation.OvershootInterpolator
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.ExtractedText
import android.view.inputmethod.ExtractedTextRequest
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import android.view.inputmethod.SurroundingText
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.PopupWindow
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView
import android.widget.Toast
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.logosforgestudios.diamond.controls.GlobalTouchSettings
import com.logosforgestudios.diamond.controls.InGameControlEditorActivity
import com.logosforgestudios.diamond.controls.TouchControlsManager
import com.logosforgestudios.diamond.controls.TouchControlsOverlay
import com.logosforgestudios.diamond.crash.CrashDetector
import com.logosforgestudios.diamond.engine.DiamondGameVersion
import com.logosforgestudios.diamond.engine.HorizonEngine
import android.view.InputDevice
import com.logosforgestudios.diamond.engine.HorizonNativeBridge
import com.logosforgestudios.diamond.input.ConnectedHardwareState
import com.logosforgestudios.diamond.input.ControllerHudTipsOverlay
import com.logosforgestudios.diamond.input.GamepadConfigStore
import com.logosforgestudios.diamond.input.GamepadSettings
import com.logosforgestudios.diamond.input.GamepadInputProcessor
import com.logosforgestudios.diamond.input.HardwareConnectionEvent
import com.logosforgestudios.diamond.input.HardwareInputDetector
import com.logosforgestudios.diamond.input.InputToastIcon
import com.logosforgestudios.diamond.input.TopRightInputToastView
import java.io.File
import java.io.RandomAccessFile
import java.nio.charset.StandardCharsets
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

class HorizonGameActivity : NativeActivity() {

    private var touchOverlay: TouchControlsOverlay? = null
    private var popupRoot: FrameLayout? = null
    private var touchPopup: PopupWindow? = null
    private var lastAppliedPopupWidth: Int = -1
    private var lastAppliedPopupHeight: Int = -1
    private var lastAppliedPopupClipping: Boolean? = null
    private var lastAppliedImePermille: Int = -1
    private var pendingImeHideRunnable: Runnable? = null
    private var quickSettingsDialog: Dialog? = null
    private var controlEditorDialog: Dialog? = null
    private var imeBridgeView: ImeBridgeView? = null
    private var textToSpeech: TextToSpeech? = null
    @Volatile
    private var ttsReady: Boolean = false
    private var pendingTtsUtterance: Triple<String, Boolean, Float>? = null
    private var backCallback: OnBackInvokedCallback? = null
    private var lastImeWanted: Boolean = false
    private var imeDismissCooldownUntilMs: Long = 0L
    private var imeWasVisibleSinceRequest: Boolean = false
    private var activityResumed: Boolean = false
    @Volatile
    private var audioRunning: Boolean = false
    private val audioTrackLock = Any()
    @Volatile
    private var activeAudioTrack: AudioTrack? = null
    @Volatile
    private var audioFocusPaused: Boolean = false
    private var audioManagerRef: AudioManager? = null
    private var audioFocusRequest: AudioFocusRequest? = null
    private val audioFocusChangeListener = AudioManager.OnAudioFocusChangeListener { focusChange ->
        synchronized(audioTrackLock) {
            val track = activeAudioTrack ?: return@synchronized
            when (focusChange) {
                AudioManager.AUDIOFOCUS_LOSS,
                AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> {
                    audioFocusPaused = true
                    runCatching { track.pause() }
                }
                AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> {
                    runCatching { track.setVolume(0.25f) }
                }
                AudioManager.AUDIOFOCUS_GAIN -> {
                    audioFocusPaused = false
                    runCatching { track.setVolume(1.0f) }
                    if (audioRunning && !isFinishing && !isDestroyed) {
                        runCatching { track.play() }
                    }
                }
            }
        }
    }
    private var audioThread: Thread? = null
    private val audioLifecycleExecutor: ExecutorService = Executors.newSingleThreadExecutor { r ->
        Thread(r, "HorizonAudioLifecycle").apply { isDaemon = true }
    }
    private val audioGeneration = AtomicInteger(0)
    private var clipboardManagerRef: ClipboardManager? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private val prefsExecutor: ExecutorService = Executors.newSingleThreadExecutor { r ->
        Thread(r, "HorizonPrefsWriter").apply { isDaemon = true }
    }
    private val inputDispatchExecutor: ExecutorService = Executors.newSingleThreadExecutor { r ->
        Thread(r, "HorizonInputDispatch").apply { isDaemon = true }
    }
    @Volatile
    private var cachedNativeImeWanted: Boolean = false
    private var pendingQuickPrefsFlush: Boolean = false
    private val quickPrefsFlushRunnable = Runnable {
        flushQuickPrefsNow()
    }

    private var currentResolutionScale: Int = 100
    private var currentWindowAspectPreset: String = "Fullscreen"
    private var stretchWindowToFullscreen: Boolean = false
    private var builtinShaderEnabled: Boolean = false
    private var shaderShadowStrength: Int = 75
    private var shaderShadowResolution: Int = 1024
    private var shaderBloomStrength: Int = 65
    private var shaderVibranceStrength: Int = 70
    private var shaderWaterReflections: Boolean = true
    private var lastBackPressMs: Long = 0L
    private var manualImeOpen: Boolean = false
    private var savedVirtualMouseEnabled: Boolean = false
    private var savedHudControlsHidden: Boolean = false
    private var savedFabNormX: Float = 0.055f
    private var savedFabNormY: Float = 0.065f
    private var activeGameHomeDir: String = ""
    private var activeGameVersionId: String = DiamondGameVersion.V26_4_1.versionName
    private var hardwareInputDetector: HardwareInputDetector? = null
    private var gamepadProcessor: GamepadInputProcessor? = null
    private var topRightToastView: TopRightInputToastView? = null
    private var controllerHudTipsView: ControllerHudTipsOverlay? = null
    @Volatile
    private var hardwareKeyboardConnected: Boolean = false
    @Volatile
    private var hardwareMouseConnected: Boolean = false
    private var touchControlsFadedByHardware: Boolean = false
    private var lastMouseButtonsMask: Int = 0
    private var lastHardwareRightClickUptimeMs: Long = 0L
    private var mouseRightClickFromBackKeyDown: Boolean = false
    private var lastUncapturedMouseX: Float = Float.NaN
    private var lastUncapturedMouseY: Float = Float.NaN
    private var initialHardwareToastShown: Boolean = false
    private var lastCapturedForPointer: Boolean = false
    private var cachedGamepadSettings: GamepadSettings = GamepadSettings()

    private val imePollRunnable = object : Runnable {
        override fun run() {
            if (!activityResumed || isFinishing || isDestroyed) return
            if (manualImeOpen) {
                touchOverlay?.setImeActive(true)
            } else {
                val wanted = HorizonNativeBridge.isImeWanted()
                cachedNativeImeWanted = wanted
                if (hardwareKeyboardConnected) {
                    lastImeWanted = wanted
                    touchOverlay?.setImeActive(false)
                } else if (wanted && SystemClock.uptimeMillis() < imeDismissCooldownUntilMs) {
                    lastImeWanted = false
                    touchOverlay?.setImeActive(false)
                } else {
                    touchOverlay?.setImeActive(wanted)
                    if (wanted != lastImeWanted) {
                        lastImeWanted = wanted
                        if (wanted) {
                            showGameSoftKeyboard()
                        } else {
                            hideGameSoftKeyboard()
                        }
                    }
                }
            }
            if (manualImeOpen || lastImeWanted) {
                imeBridgeView?.syncFromNativeIfNeeded()
            }
            drainPendingTtsRequests()
            drainPendingClipboardWrites()
            drainPendingOpenUrls()
            val capturedNow = HorizonNativeBridge.isCursorCaptured()
            touchOverlay?.syncCaptureStateFromPoll(capturedNow)
            touchOverlay?.updateRidingState(HorizonNativeBridge.isRiding())
            syncPointerCaptureAndControllerHud(capturedNow)
            val pollDelayMs = if (capturedNow) 120L else 35L
            mainHandler.postDelayed(this, pollDelayMs)
        }
    }

    private fun syncAndroidDnsServersToNative() {
        runCatching {
            val cm = getSystemService(Context.CONNECTIVITY_SERVICE) as? android.net.ConnectivityManager ?: return
            val net = cm.activeNetwork ?: return
            val lp = cm.getLinkProperties(net) ?: return
            val ips = lp.dnsServers
                .mapNotNull { it.hostAddress?.substringBefore('%')?.trim() }
                .filter { it.isNotEmpty() }
                .distinct()
            if (ips.isNotEmpty()) {
                android.system.Os.setenv("HORIZON_DNS_SERVERS", ips.joinToString(","), true)
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        syncAndroidDnsServersToNative()
        CrashDetector.markGameSessionStart(this)
        if (crashHandlerInstalled.compareAndSet(false, true)) {
            val appCtx = applicationContext
            val prevCrashHandler = Thread.getDefaultUncaughtExceptionHandler()
            Thread.setDefaultUncaughtExceptionHandler { thread, throwable ->
                runCatching {
                    val hDir = File(appCtx.getExternalFilesDir(null) ?: appCtx.filesDir, "horizon")
                    if (!hDir.exists()) hDir.mkdirs()
                    val out = File(hDir, "crash-kotlin-latest.txt")
                    val report = buildString {
                        appendLine("Thread: ${thread.name}")
                        appendLine(throwable.stackTraceToString())
                    }
                    out.writeText(report, Charsets.UTF_8)
                }
                prevCrashHandler?.uncaughtException(thread, throwable)
            }
        }
        clipboardManagerRef = runCatching {
            applicationContext.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
        }.getOrNull()
        val prefs = getSharedPreferences("diamond_ingame_m3_prefs", Context.MODE_PRIVATE)
        val baseDir = java.io.File(applicationContext.getExternalFilesDir(null) ?: applicationContext.filesDir, "horizon")
        val unifiedFile = java.io.File(baseDir, "diamond-settings.json")
        val unifiedJson = if (unifiedFile.isFile) {
            runCatching { org.json.JSONObject(unifiedFile.readText(Charsets.UTF_8)) }.getOrNull()
        } else null
        currentResolutionScale = (unifiedJson?.optInt("resolutionScale", prefs.getInt("res_scale", 100)) ?: prefs.getInt("res_scale", 100)).coerceIn(10, 200)
        currentWindowAspectPreset = unifiedJson?.optString("windowAspectPreset", prefs.getString("aspect_preset", "Fullscreen") ?: "Fullscreen") ?: "Fullscreen"
        stretchWindowToFullscreen = unifiedJson?.optBoolean("stretchToFullscreen", prefs.getBoolean("stretch_fullscreen", false)) ?: false
        builtinShaderEnabled = false
        shaderShadowStrength = (unifiedJson?.optInt("shaderShadowStrength", prefs.getInt("shader_shadow_strength", 75)) ?: 75).coerceIn(0, 100)
        shaderShadowResolution = (unifiedJson?.optInt("shaderShadowResolution", prefs.getInt("shader_shadow_resolution", 1024)) ?: 1024).coerceIn(512, 4096)
        shaderBloomStrength = (unifiedJson?.optInt("shaderBloomStrength", prefs.getInt("shader_bloom_strength", 65)) ?: 65).coerceIn(0, 100)
        shaderVibranceStrength = (unifiedJson?.optInt("shaderVibranceStrength", prefs.getInt("shader_vibrance_strength", 70)) ?: 70).coerceIn(0, 100)
        shaderWaterReflections = unifiedJson?.optBoolean("shaderWaterReflections", prefs.getBoolean("shader_water_reflections", true)) ?: true

        val launcherPrefs = getSharedPreferences("horizon_diamond_prefs", Context.MODE_PRIVATE)
        val intentVersionId = intent?.getStringExtra(EXTRA_ACTIVE_VERSION_ID)?.trim().orEmpty()
        val rawProtocolId = intent?.getIntExtra(EXTRA_GAME_PROTOCOL_ID, -1)
            ?.takeIf { id -> DiamondGameVersion.entries.any { it.protocolId == id } }
            ?: unifiedJson?.optInt("selectedProtocolId", -1)
                ?.takeIf { id -> DiamondGameVersion.entries.any { it.protocolId == id } }
            ?: launcherPrefs.getInt("selectedProtocolId", DiamondGameVersion.V26_4_1.protocolId)
        val selectedVersion = DiamondGameVersion.entries.firstOrNull {
            it.versionName.equals(intentVersionId, ignoreCase = true)
        } ?: DiamondGameVersion.fromProtocolId(rawProtocolId)
        val selectedProtocolId = selectedVersion.protocolId
        val activeVersionId = intentVersionId.ifBlank { selectedVersion.versionName }
        activeGameVersionId = activeVersionId

        val isolatedInstanceDir = File(File(baseDir, "instances"), activeVersionId)
        val legacySharedInstancePath = File(baseDir, "instance").absolutePath
        val intentGameDir = intent?.getStringExtra(EXTRA_GAME_DIR)?.trim().orEmpty()
        val intentGameHome = intent?.getStringExtra(EXTRA_GAME_HOME)?.trim().orEmpty()
        val resolvedInstanceDir = when {
            intentGameDir.isNotBlank() -> intentGameDir
            intentGameHome.isNotBlank() &&
                !File(intentGameHome).absolutePath.equals(legacySharedInstancePath, ignoreCase = true) -> intentGameHome
            else -> isolatedInstanceDir.absolutePath
        }
        runCatching { File(resolvedInstanceDir).mkdirs() }

        val sessionFile = intent?.getStringExtra(EXTRA_SESSION_FILE)?.trim().orEmpty()
            .ifBlank { File(File(baseDir, "sessions"), "session-msa.json").absolutePath }
        val graphicsApi = intent?.getStringExtra(EXTRA_GRAPHICS_API) ?: "auto"
        val defaultVersionResourcesDir = File(File(File(baseDir, ".local"), "horizon-client"), activeVersionId)
        val resourcesDir = intent?.getStringExtra(EXTRA_RESOURCES_DIR)?.trim().orEmpty()
            .ifBlank { defaultVersionResourcesDir.absolutePath }
        val skinModel = intent?.getStringExtra(EXTRA_SKIN_MODEL)?.trim()?.lowercase().orEmpty()
            .ifBlank { "classic" }
        val presentMode = intent?.getStringExtra(EXTRA_PRESENT_MODE)?.trim()?.lowercase().orEmpty()

        runCatching {
            android.system.Os.setenv("HORIZON_OFFLINE_SKIN_MODEL", skinModel, true)
            if (presentMode.isNotBlank() && presentMode != "auto") {
                android.system.Os.setenv("HORIZON_PRESENT_MODE", presentMode, true)
            } else {
                android.system.Os.unsetenv("HORIZON_PRESENT_MODE")
            }
        }

        activeGameHomeDir = resolvedInstanceDir
        HorizonNativeBridge.setActiveVersion(selectedProtocolId, activeVersionId)
        HorizonNativeBridge.configureLaunchEnv(
            resolvedInstanceDir,
            sessionFile,
            graphicsApi,
            resourcesDir,
            activeVersionId,
            selectedProtocolId,
        )
        HorizonNativeBridge.setResolutionScale(currentResolutionScale)
        applyStartupShaderConfig()
        HorizonNativeBridge.setWindowAspect((presetToRatio(currentWindowAspectPreset) * 1000f).roundToInt(), stretchWindowToFullscreen)

        window.addFlags(
            WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
        )
        configureWindowCutoutMode()
        applyHighestRefreshRate()
        super.onCreate(savedInstanceState)
        // Detach NativeActivity's AInputQueue before ViewRootImpl attaches so Android's
        // InputDispatcher never waits 5s on android_main's ALooper during Vulkan pipeline
        // compilation or world loading (all Android input flows through HorizonNativeBridge).
        runCatching { window.takeInputQueue(null) }
        window.setSoftInputMode(
            WindowManager.LayoutParams.SOFT_INPUT_STATE_UNCHANGED or
                WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING,
        )
        enableImmersiveFullscreen()
        registerSystemBackCallback()
        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { _, insets ->
            val imeVisible = insets.isVisible(WindowInsetsCompat.Type.ime())
            if (imeVisible) {
                pendingImeHideRunnable?.let { mainHandler.removeCallbacks(it) }
                pendingImeHideRunnable = null
                imeWasVisibleSinceRequest = true
                updateTouchPopupForIme(true, insets)
            } else if (imeWasVisibleSinceRequest) {
                if (pendingImeHideRunnable == null) {
                    val hideTask = Runnable {
                        pendingImeHideRunnable = null
                        if (isFinishing || isDestroyed) return@Runnable
                        val latestInsets = window?.decorView?.let { ViewCompat.getRootWindowInsets(it) }
                        if (latestInsets?.isVisible(WindowInsetsCompat.Type.ime()) == true) {
                            updateTouchPopupForIme(true, latestInsets)
                            return@Runnable
                        }
                        if (!imeWasVisibleSinceRequest) return@Runnable
                        imeDismissCooldownUntilMs = SystemClock.uptimeMillis() + 500L
                        imeWasVisibleSinceRequest = false
                        manualImeOpen = false
                        lastImeWanted = false
                        cachedNativeImeWanted = false
                        postNativeDismissIme()
                        hideGameSoftKeyboard()
                        updateTouchPopupForIme(false, latestInsets)
                    }
                    pendingImeHideRunnable = hideTask
                    mainHandler.postDelayed(hideTask, 150L)
                }
            } else if (!lastImeWanted && !manualImeOpen) {
                touchOverlay?.visibility = View.VISIBLE
                updateTouchPopupForIme(false, insets)
            }
            insets
        }
        setupHardwareInputSupport()
        window.decorView.post {
            ensureImeBridgeView()
            ensureTouchControlsPopup()
            ensureHardwareInputOverlays()
            applyWindowAspectAndStretch()
            announceInitialConnectedHardware()
        }
    }

    private fun registerSystemBackCallback() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && backCallback == null) {
            val cb = OnBackInvokedCallback {
                if (hardwareMouseConnected && (SystemClock.uptimeMillis() - lastHardwareRightClickUptimeMs) < 200L) {
                    return@OnBackInvokedCallback
                }
                if (manualImeOpen || lastImeWanted || imeWasVisibleSinceRequest) {
                    imeDismissCooldownUntilMs = SystemClock.uptimeMillis() + 500L
                    manualImeOpen = false
                    lastImeWanted = false
                    imeWasVisibleSinceRequest = false
                    cachedNativeImeWanted = false
                    postNativeDismissIme()
                    hideGameSoftKeyboard()
                } else {
                    handleBackNavigation()
                }
            }
            runCatching {
                onBackInvokedDispatcher.registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_OVERLAY,
                    cb,
                )
                backCallback = cb
            }
        }
    }

    private fun dp(v: Float): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, resources.displayMetrics).toInt()

    private fun dpF(v: Float): Float =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, resources.displayMetrics)

    private fun roundedBg(
        fillColor: Int,
        strokeColor: Int = Color.TRANSPARENT,
        strokePx: Int = 0,
        radiusDp: Float = 24f,
    ): GradientDrawable {
        return GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dpF(radiusDp)
            setColor(fillColor)
            if (strokePx > 0) {
                setStroke(strokePx, strokeColor)
            }
        }
    }

    private fun rippleBg(
        fillColor: Int,
        rippleColor: Int,
        strokeColor: Int = Color.TRANSPARENT,
        strokePx: Int = 0,
        radiusDp: Float = 20f,
    ): RippleDrawable {
        val content = roundedBg(fillColor, strokeColor, strokePx, radiusDp)
        val mask = roundedBg(Color.WHITE, radiusDp = radiusDp)
        return RippleDrawable(ColorStateList.valueOf(rippleColor), content, mask)
    }

    private fun dividerView(color: Int): View {
        return View(this).apply {
            setBackgroundColor(color)
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                max(1, dp(1f)),
            ).apply {
                topMargin = dp(10f)
                bottomMargin = dp(10f)
            }
        }
    }

    private fun presetToRatio(preset: String): Float {
        return when (preset) {
            "16:9" -> 16f / 9f
            "16:10" -> 16f / 10f
            "4:3" -> 4f / 3f
            "5:4" -> 5f / 4f
            "21:9" -> 21f / 9f
            else -> 0f
        }
    }

    private fun applyWindowAspectAndStretch() {
        val ratio = presetToRatio(currentWindowAspectPreset)
        val aspectMilli = (ratio * 1000f).roundToInt().coerceAtLeast(0)
        HorizonNativeBridge.setWindowAspect(aspectMilli, stretchWindowToFullscreen)
        touchOverlay?.setWindowAspectMode(ratio, stretchWindowToFullscreen)
    }

    private fun syncBuiltinNativeShaderPackFiles() {
        val rootPath = activeGameHomeDir.ifBlank {
            File(applicationContext.getExternalFilesDir(null) ?: applicationContext.filesDir, "horizon").absolutePath
        }
        val packDir = File(File(rootPath, "shaderpacks"), "Diamond_BuiltIn_Shader")
        packDir.mkdirs()
        val q = '"'
        val tomlText = buildString {
            appendLine("schema = 1")
            appendLine("id = ${q}diamond_builtin_shader${q}")
            appendLine("name = ${q}Diamond Built-In Shader${q}")
            appendLine("version = ${q}2.0.0${q}")
            appendLine("api = ${q}0.1${q}")
            appendLine("description = ${q}Real directional sun shadows, matte dry PBR terrain, and clear water reflections.${q}")
            appendLine("authors = [${q}Logosforge Studios${q}]")
            appendLine("license = ${q}Proprietary${q}")
            appendLine("")
            appendLine("[shadow]")
            appendLine("resolution = ${shaderShadowResolution.coerceIn(512, 4096)}")
            appendLine("distance = 64.0")
            appendLine("")
            appendLine("[material]")
            appendLine("file = ${q}material.wgsl${q}")
        }
        val shadowVal = String.format(java.util.Locale.US, "%.3f", shaderShadowStrength.coerceIn(0, 100) / 100.0f)
        val bloomVal = String.format(java.util.Locale.US, "%.3f", shaderBloomStrength.coerceIn(0, 100) / 100.0f)
        val vibranceVal = String.format(java.util.Locale.US, "%.3f", shaderVibranceStrength.coerceIn(0, 100) / 100.0f)
        val waterBool = if (shaderWaterReflections) "true" else "false"
        val wgslText = buildString {
            appendLine("fn srgb_to_lin(c: vec3<f32>) -> vec3<f32> {")
            appendLine("    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));")
            appendLine("}")
            appendLine("fn agx_tonemap(color: vec3<f32>, vibrance: f32) -> vec3<f32> {")
            appendLine("    let agx_mat = mat3x3<f32>(")
            appendLine("        vec3<f32>(0.84247906, 0.04232824, 0.04237565),")
            appendLine("        vec3<f32>(0.07843360, 0.87846864, 0.07843360),")
            appendLine("        vec3<f32>(0.07922375, 0.07916613, 0.87914297)")
            appendLine("    );")
            appendLine("    let agx_inv = mat3x3<f32>(")
            appendLine("        vec3<f32>(1.19687901, -0.05289685, -0.05297164),")
            appendLine("        vec3<f32>(-0.09802088, 1.15190313, -0.09804345),")
            appendLine("        vec3<f32>(-0.09902974, -0.09896118, 1.15107367)")
            appendLine("    );")
            appendLine("    var v = agx_mat * max(color, vec3<f32>(1e-6));")
            appendLine("    v = clamp(log2(v), vec3<f32>(-12.47393), vec3<f32>(4.026069));")
            appendLine("    v = (v - vec3<f32>(-12.47393)) / (4.026069 - (-12.47393));")
            appendLine("    let x2 = v * v;")
            appendLine("    let x4 = x2 * x2;")
            appendLine("    v = 15.5 * x4 * x2 - 40.14 * x4 * v + 31.96 * x4 - 6.868 * x2 * v + 0.4298 * x2 + 0.1191 * v - 0.00232;")
            appendLine("    let luma = dot(v, vec3<f32>(0.2126, 0.7152, 0.0722));")
            appendLine("    let sat = mix(1.0, 1.32, clamp(vibrance, 0.0, 1.0));")
            appendLine("    v = vec3<f32>(luma) + sat * (v - vec3<f32>(luma));")
            appendLine("    v = agx_inv * v;")
            appendLine("    return clamp(v, vec3<f32>(0.0), vec3<f32>(1.0));")
            appendLine("}")
            appendLine("fn sample_sun_shadow(world_pos: vec3<f32>, n: vec3<f32>, light_dir: vec3<f32>, nol: f32) -> f32 {")
            appendLine("    if frame.has_shadow == 0u || frame.dimension != 0 {")
            appendLine("        return 1.0;")
            appendLine("    }")
            appendLine("    let dist = length(world_pos);")
            appendLine("    let max_d = max(frame.shadow_distance, 16.0);")
            appendLine("    let edge_fade = 1.0 - smoothstep(max_d * 0.78, max_d * 0.96, dist);")
            appendLine("    if edge_fade <= 0.001 {")
            appendLine("        return 1.0;")
            appendLine("    }")
            appendLine("    let texel_world = max(frame.shadow_center_texel, 0.03125);")
            appendLine("    let slope = clamp(1.0 - nol, 0.0, 1.0);")
            appendLine("    let bias_pos = world_pos + n * (texel_world * (1.2 + slope * 2.4)) + light_dir * (texel_world * 0.6);")
            appendLine("    let sp = shadow_position(bias_pos);")
            appendLine("    if sp.x <= 0.002 || sp.x >= 0.998 || sp.y <= 0.002 || sp.y >= 0.998 || sp.z >= 0.999 {")
            appendLine("        return 1.0;")
            appendLine("    }")
            appendLine("    let r = 1.25 / max(frame.shadow_resolution, 256.0);")
            appendLine("    let z = max(sp.z - 0.0008, 0.0);")
            appendLine("    let s0 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(r, r * 0.5), z);")
            appendLine("    let s1 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-r * 0.5, r), z);")
            appendLine("    let s2 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(-r, -r * 0.5), z);")
            appendLine("    let s3 = textureSampleCompareLevel(shadow_map, shadow_sampler, sp.xy + vec2<f32>(r * 0.5, -r), z);")
            appendLine("    let pcf = (s0 + s1 + s2 + s3) * 0.25;")
            appendLine("    return mix(1.0, pcf, edge_fade);")
            appendLine("}")
            appendLine("fn material(input: MaterialInput) -> Surface {")
            appendLine("    let shadow_str = $shadowVal;")
            appendLine("    let bloom_str = $bloomVal;")
            appendLine("    let vibrance_str = $vibranceVal;")
            appendLine("    let water_refl = $waterBool;")
            appendLine("    let base_srgb = input.albedo.rgb * input.tint.rgb;")
            appendLine("    let alpha = input.albedo.a * input.tint.a;")
            appendLine("    if frame.dimension != 0 {")
            appendLine("        let van = base_srgb * input.lightmap;")
            appendLine("        return Surface(vec4<f32>(van, alpha));")
            appendLine("    }")
            appendLine("    let albedo = srgb_to_lin(base_srgb);")
            appendLine("    let sky_lin = srgb_to_lin(frame.sky_color);")
            appendLine("    let fog_lin = srgb_to_lin(frame.fog_color);")
            appendLine("    let n_len = length(input.normal);")
            appendLine("    let n = select(vec3<f32>(0.0, 1.0, 0.0), input.normal / max(n_len, 1e-5), n_len > 1e-5);")
            appendLine("    let pos_len = length(input.position);")
            appendLine("    let view_dir = select(vec3<f32>(0.0, 0.0, 1.0), -input.position / pos_len, pos_len > 1e-4);")
            appendLine("    let l_len = length(frame.light_direction);")
            appendLine("    let light_dir = select(vec3<f32>(0.0, 1.0, 0.0), frame.light_direction / max(l_len, 1e-5), l_len > 1e-5);")
            appendLine("    let sun_up = clamp(light_dir.y, 0.0, 1.0);")
            appendLine("    let day_angle = frame.sun_direction.y;")
            appendLine("    let is_day = smoothstep(-0.12, 0.18, day_angle);")
            appendLine("    let sunset = smoothstep(0.35, 0.02, abs(day_angle)) * smoothstep(-0.20, 0.05, day_angle);")
            appendLine("    let rain_dim = 1.0 - frame.rain * 0.52;")
            appendLine("    let sky_light = clamp(input.light.y, 0.0, 1.0);")
            appendLine("    let block_light = clamp(input.light.x, 0.0, 1.0);")
            appendLine("    let sky_open = smoothstep(0.65, 0.96, sky_light);")
            appendLine("    let sun_col = mix(")
            appendLine("        vec3<f32>(0.36, 0.50, 0.82),")
            appendLine("        mix(vec3<f32>(1.52, 1.36, 1.12), vec3<f32>(1.95, 0.95, 0.44), sunset),")
            appendLine("        is_day")
            appendLine("    ) * mix(0.45, 1.25, is_day) * rain_dim * smoothstep(0.02, 0.16, sun_up);")
            appendLine("    let cool_ambient = mix(")
            appendLine("        vec3<f32>(0.09, 0.14, 0.26),")
            appendLine("        mix(vec3<f32>(0.34, 0.48, 0.74), vec3<f32>(0.48, 0.36, 0.46), sunset),")
            appendLine("        is_day")
            appendLine("    ) * mix(0.42, 0.92, sky_light);")
            appendLine("    let nol = max(dot(n, light_dir), 0.0);")
            appendLine("    let raw_shadow = sample_sun_shadow(input.position, n, light_dir, nol);")
            appendLine("    let direct_vis = raw_shadow * sky_open * smoothstep(0.0, 0.12, nol);")
            appendLine("    let shadow_vis = mix(1.0, direct_vis, shadow_str);")
            appendLine("    var lin = vec3<f32>(0.0);")
            appendLine("    if input.fluid == 1u {")
            appendLine("        let t = frame.time * 2.4;")
            appendLine("        let w1 = sin(input.position.x * 2.8 + t) * cos(input.position.z * 2.5 - t * 0.8);")
            appendLine("        let w2 = cos(input.position.x * 5.2 - t * 1.1) * sin(input.position.z * 4.9 + t * 0.9);")
            appendLine("        let wn = select(n, normalize(vec3<f32>(w1 * 0.045 + w2 * 0.022, 1.0, w1 * 0.040 - w2 * 0.025)), water_refl);")
            appendLine("        let nov = max(dot(wn, view_dir), 0.01);")
            appendLine("        let fresnel = 0.02 + 0.98 * pow(clamp(1.0 - nov, 0.0, 1.0), 5.0);")
            appendLine("        let refl_dir = reflect(-view_dir, wn);")
            appendLine("        let sky_refl = mix(fog_lin, sky_lin, clamp(refl_dir.y, 0.0, 1.0));")
            appendLine("        let h_raw = view_dir + light_dir;")
            appendLine("        let h_len = length(h_raw);")
            appendLine("        let h = select(vec3<f32>(0.0, 1.0, 0.0), h_raw / max(h_len, 1e-5), h_len > 1e-5);")
            appendLine("        let glint = pow(max(dot(wn, h), 0.0), 96.0) * sun_col * shadow_vis * 1.8;")
            appendLine("        let water_body = albedo * (cool_ambient * 0.75 + sun_col * (0.28 + 0.55 * nol) * shadow_vis);")
            appendLine("        let refl_w = select(0.0, clamp(fresnel * 0.78, 0.0, 0.78), water_refl);")
            appendLine("        lin = mix(water_body, sky_refl, refl_w) + select(vec3<f32>(0.0), glint, water_refl);")
            appendLine("    } else {")
            appendLine("        let hemi = n.y * 0.5 + 0.5;")
            appendLine("        let ground_amb = cool_ambient * 0.52;")
            appendLine("        let ambient = mix(ground_amb, cool_ambient, hemi) * (0.38 + 0.62 * sky_light);")
            appendLine("        let direct = sun_col * nol * shadow_vis * 1.18;")
            appendLine("        let torch = vec3<f32>(1.65, 0.92, 0.38) * (block_light * block_light * (0.85 + (1.0 - is_day) * 0.45));")
            appendLine("        let emit = albedo * input.emission * (1.2 + bloom_str * 0.65);")
            appendLine("        let base_floor = vec3<f32>(0.07, 0.08, 0.11) * (0.5 + 0.5 * sky_light);")
            appendLine("        lin = albedo * (base_floor + ambient + direct + torch) + emit;")
            appendLine("    }")
            appendLine("    if bloom_str > 0.01 {")
            appendLine("        let lum = dot(lin, vec3<f32>(0.2126, 0.7152, 0.0722));")
            appendLine("        let glow = smoothstep(0.85, 1.65, lum) * (0.14 * bloom_str);")
            appendLine("        lin = lin + lin * glow;")
            appendLine("    }")
            appendLine("    let out_srgb = agx_tonemap(lin, vibrance_str);")
            appendLine("    return Surface(vec4<f32>(out_srgb, alpha));")
            appendLine("}")
        }
        File(packDir, "horizon-shaders.toml").writeText(tomlText, Charsets.UTF_8)
        File(packDir, "material.wgsl").writeText(wgslText, Charsets.UTF_8)
    }

    private fun readSavedShaderPack(): String {
        val homeDir = File(
            activeGameHomeDir.ifBlank {
                File(applicationContext.getExternalFilesDir(null) ?: applicationContext.filesDir, "horizon").absolutePath
            },
        )
        val candidateDirs = listOf(homeDir, File(homeDir, "instance"))
        val candidateFiles = listOf("horizon-graphics.txt", "horizon_options.txt", "options.txt")
        val prefixes = listOf("pickedShaderPack:", "shader_pack:")
        for (dir in candidateDirs) {
            for (fileName in candidateFiles) {
                val file = File(dir, fileName)
                if (!file.isFile) continue
                val found = runCatching {
                    file.useLines(Charsets.UTF_8) { lines ->
                        lines.mapNotNull { raw ->
                            val line = raw.trim()
                            prefixes.firstOrNull { line.startsWith(it) }?.let { prefix ->
                                line.substring(prefix.length).trim().trimEnd('/')
                            }
                        }.firstOrNull()
                    }
                }.getOrNull()
                if (found != null) {
                    return found
                }
            }
        }
        return ""
    }

    private fun applyStartupShaderConfig() {
        HorizonNativeBridge.setBuiltinShader(false, 0)
        val savedPack = readSavedShaderPack()
        val hasThirdPartyPack = savedPack.isNotEmpty() &&
            !savedPack.equals("Diamond_BuiltIn_Shader", ignoreCase = true)
        if (hasThirdPartyPack) {
            return
        }
        if (builtinShaderEnabled) {
            runCatching { syncBuiltinNativeShaderPackFiles() }
            HorizonNativeBridge.setShaderPackSafe("")
        } else if (savedPack.equals("Diamond_BuiltIn_Shader", ignoreCase = true)) {
            HorizonNativeBridge.setShaderPackSafe("")
        }
    }

    private fun applyLiveShaderConfig() {
        HorizonNativeBridge.setBuiltinShader(false, 0)
        if (builtinShaderEnabled) {
            runCatching { syncBuiltinNativeShaderPackFiles() }
            HorizonNativeBridge.setShaderPackSafe("")
        } else {
            HorizonNativeBridge.setShaderPackSafe("")
        }
    }

    private fun flushQuickPrefsNow() {
        mainHandler.removeCallbacks(quickPrefsFlushRunnable)
        if (!pendingQuickPrefsFlush) return
        pendingQuickPrefsFlush = false
        val snapScale = currentResolutionScale
        val snapAspect = currentWindowAspectPreset
        val snapStretch = stretchWindowToFullscreen
        val snapBuiltin = builtinShaderEnabled
        val snapShadow = shaderShadowStrength
        val snapShadowRes = shaderShadowResolution
        val snapBloom = shaderBloomStrength
        val snapVibrance = shaderVibranceStrength
        val snapWater = shaderWaterReflections
        if (prefsExecutor.isShutdown) return
        val appCtx = applicationContext
        runCatching {
            prefsExecutor.execute {
                runCatching {
                    val engine = HorizonEngine(appCtx)
                    val updated = engine.loadSettings().copy(
                        resolutionScale = snapScale,
                        windowAspectPreset = snapAspect,
                        stretchToFullscreen = snapStretch,
                        builtinShaderEnabled = snapBuiltin,
                        shaderShadowStrength = snapShadow,
                        shaderShadowResolution = snapShadowRes,
                        shaderBloomStrength = snapBloom,
                        shaderVibranceStrength = snapVibrance,
                        shaderWaterReflections = snapWater,
                    )
                    engine.saveSettings(updated)
                }
            }
        }
    }

    private fun saveGlobalSettingsAsync(settings: GlobalTouchSettings) {
        if (prefsExecutor.isShutdown) return
        val appCtx = applicationContext
        runCatching {
            prefsExecutor.execute {
                runCatching {
                    TouchControlsManager.saveGlobalSettings(appCtx, settings)
                }
            }
        }
    }

    private fun saveQuickPrefs() {
        getSharedPreferences("diamond_ingame_m3_prefs", Context.MODE_PRIVATE)
            .edit()
            .putInt("res_scale", currentResolutionScale)
            .putString("aspect_preset", currentWindowAspectPreset)
            .putBoolean("stretch_fullscreen", stretchWindowToFullscreen)
            .putBoolean("builtin_shader_enabled", builtinShaderEnabled)
            .putInt("shader_shadow_strength", shaderShadowStrength)
            .putInt("shader_shadow_resolution", shaderShadowResolution)
            .putInt("shader_bloom_strength", shaderBloomStrength)
            .putInt("shader_vibrance_strength", shaderVibranceStrength)
            .putBoolean("shader_water_reflections", shaderWaterReflections)
            .apply()
        pendingQuickPrefsFlush = true
        mainHandler.removeCallbacks(quickPrefsFlushRunnable)
        mainHandler.postDelayed(quickPrefsFlushRunnable, 180L)
    }

    private fun buildM3SwitchRow(
        palette: M3DynamicPalette,
        titleText: String,
        subtitleText: String,
        initialChecked: Boolean,
        asCard: Boolean = true,
        topMarginDp: Float = 0f,
        onToggle: (Boolean) -> Unit,
    ): Pair<LinearLayout, M3ExpressiveSwitch> {
        val switchView = M3ExpressiveSwitch(this, palette, initialChecked) { checked ->
            onToggle(checked)
        }
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(52f)
            if (asCard) {
                setPadding(dp(16f), dp(12f), dp(16f), dp(12f))
                background = rippleBg(palette.surfaceContainer, palette.rippleOnSurface, radiusDp = 20f)
            } else {
                setPadding(0, dp(4f), 0, dp(4f))
                background = rippleBg(Color.TRANSPARENT, palette.rippleOnSurface, radiusDp = 14f)
            }
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply {
                if (topMarginDp > 0f) topMargin = dp(topMarginDp)
            }
            setOnClickListener {
                switchView.toggleWithSpring()
            }
        }
        val textCol = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                marginEnd = dp(14f)
            }
        }
        val titleView = TextView(this).apply {
            text = titleText
            setTextColor(palette.onSurface)
            textSize = 14.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        }
        val subView = TextView(this).apply {
            text = subtitleText
            setTextColor(palette.onSurfaceVariant)
            textSize = 12f
            setPadding(0, dp(2f), 0, 0)
        }
        textCol.addView(titleView)
        textCol.addView(subView)
        row.addView(textCol)
        row.addView(switchView)
        return row to switchView
    }

    private fun readLatestLogTail(maxBytes: Int = 24576): String {
        val activeLogFile = activeGameHomeDir.takeIf { it.isNotBlank() }?.let { File(File(it, "logs"), "latest.log") }
        val logFile = if (activeLogFile != null && activeLogFile.isFile) {
            activeLogFile
        } else {
            File(File(HorizonEngine.instanceDir(this), "logs"), "latest.log")
        }
        if (!logFile.isFile) return ""
        return runCatching {
            RandomAccessFile(logFile, "r").use { raf ->
                val len = raf.length()
                val start = max(0L, len - maxBytes.toLong())
                raf.seek(start)
                val bytes = ByteArray((len - start).toInt())
                raf.readFully(bytes)
                String(bytes, StandardCharsets.UTF_8)
            }
        }.getOrDefault("")
    }


    private fun showQuickSettingsDialog() {
        if (!activityResumed || isFinishing || isDestroyed || window?.decorView?.windowToken == null) return
        if (quickSettingsDialog?.isShowing == true) {
            runCatching { quickSettingsDialog?.dismiss() }
            return
        }
        val overlay = touchOverlay ?: return
        val liveMask = HorizonNativeBridge.getShaderFlags()
        if (liveMask != 0) {
            builtinShaderEnabled = (liveMask and 1) != 0
        }
        val palette = M3DynamicPalette.fromContext(this)
        val dialog = Dialog(this)
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE)
        dialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            setDimAmount(0.48f)
        }

        overlay.visibility = View.INVISIBLE

        val screenW = resources.displayMetrics.widthPixels
        val screenH = resources.displayMetrics.heightPixels
        val modalW = min(screenW - dp(32f), dp(600f))
        val modalH = min(screenH - dp(28f), dp(370f))

        val outerModal = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14f), dp(12f), dp(14f), dp(12f))
            background = roundedBg(palette.surfaceContainerHigh, palette.outlineVariant, dp(1f), 26f)
            layoutParams = ViewGroup.LayoutParams(modalW, modalH)
        }

        val headerRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4f), 0, dp(2f), dp(10f))
        }
        val badgeView = TextView(this).apply {
            text = "◆"
            setTextColor(palette.onPrimaryContainer)
            textSize = 14f
            gravity = Gravity.CENTER
            background = roundedBg(palette.primaryContainer, radiusDp = 12f)
            layoutParams = LinearLayout.LayoutParams(dp(34f), dp(34f)).apply { marginEnd = dp(10f) }
        }
        val titleCol = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
        }
        titleCol.addView(TextView(this).apply {
            text = "Diamond Quick Menu"
            setTextColor(palette.onSurface)
            textSize = 16.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
        })
        titleCol.addView(TextView(this).apply {
            text = "Live display, shaders, controls & utilities"
            setTextColor(palette.onSurfaceVariant)
            textSize = 11.5f
        })
        val closeBtn = TextView(this).apply {
            text = "✕"
            setTextColor(palette.onSurfaceVariant)
            textSize = 15f
            gravity = Gravity.CENTER
            background = rippleBg(palette.surfaceContainerHighest, palette.rippleOnSurface, radiusDp = 20f)
            layoutParams = LinearLayout.LayoutParams(dp(40f), dp(40f))
            setOnClickListener { dialog.dismiss() }
        }
        headerRow.addView(badgeView)
        headerRow.addView(titleCol)
        headerRow.addView(closeBtn)
        outerModal.addView(headerRow)

        val splitRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f)
        }

        val leftRail = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(4f), dp(4f), dp(4f), dp(4f))
            background = roundedBg(palette.surfaceContainer, radiusDp = 18f)
            layoutParams = LinearLayout.LayoutParams(dp(124f), ViewGroup.LayoutParams.MATCH_PARENT).apply {
                marginEnd = dp(12f)
            }
        }

        val rightScroll = ScrollView(this).apply {
            isVerticalScrollBarEnabled = false
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f)
        }
        val contentHolder = FrameLayout(this).apply {
            layoutParams = FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
        }
        rightScroll.addView(contentHolder)

        val displayPanel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val shaderPanel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; visibility = View.GONE }
        val controlsPanel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; visibility = View.GONE }
        val systemPanel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; visibility = View.GONE }

        fun buildSliderCard(
            titleStr: String,
            minV: Int,
            maxV: Int,
            initialV: Int,
            suffix: String = "%",
            topMarginDp: Float = 0f,
            onChanged: (Int) -> Unit,
        ): LinearLayout {
            val card = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(14f), dp(12f), dp(14f), dp(8f))
                background = roundedBg(palette.surfaceContainer, radiusDp = 18f)
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                ).apply { topMargin = dp(topMarginDp) }
            }
            val top = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
            }
            val tView = TextView(this).apply {
                text = titleStr
                setTextColor(palette.onSurface)
                textSize = 13.5f
                typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
                layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
            }
            val vPill = TextView(this).apply {
                text = "$initialV$suffix"
                setTextColor(palette.onSecondaryContainer)
                textSize = 11.5f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setPadding(dp(9f), dp(3f), dp(9f), dp(3f))
                background = roundedBg(palette.secondaryContainer, radiusDp = 10f)
            }
            top.addView(tView)
            top.addView(vPill)
            card.addView(top)
            card.addView(
                M3ExpressiveSlider(
                    context = this,
                    palette = palette,
                    minVal = minV,
                    maxVal = maxV,
                    initialVal = initialV,
                ) { next ->
                    vPill.text = "$next$suffix"
                    onChanged(next)
                }.apply {
                    layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(42f)).apply {
                        topMargin = dp(2f)
                    }
                },
            )
            return card
        }

        displayPanel.addView(
            buildSliderCard("3D Resolution Scale", 25, 200, currentResolutionScale, "%", 0f) { newScale ->
                currentResolutionScale = newScale
                HorizonNativeBridge.setResolutionScale(newScale)
                saveQuickPrefs()
            },
        )

        val aspectCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14f), dp(12f), dp(14f), dp(12f))
            background = roundedBg(palette.surfaceContainer, radiusDp = 18f)
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                topMargin = dp(8f)
            }
        }
        aspectCard.addView(TextView(this).apply {
            text = "Game Window Aspect"
            setTextColor(palette.onSurface)
            textSize = 13.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
            setPadding(0, 0, 0, dp(8f))
        })
        val (stretchCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "Stretch to Fullscreen",
            subtitleText = "Fill screen while keeping selected aspect ratio",
            initialChecked = stretchWindowToFullscreen,
            asCard = true,
            topMarginDp = 8f,
        ) { checked ->
            stretchWindowToFullscreen = checked
            applyWindowAspectAndStretch()
            saveQuickPrefs()
        }
        val presets = listOf("Fullscreen", "16:9", "16:10", "4:3", "5:4", "21:9")
        val chipScroll = HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false }
        val chipRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val chipViews = mutableListOf<Pair<String, TextView>>()
        fun updateAspectChips() {
            for ((name, chip) in chipViews) {
                val active = name == currentWindowAspectPreset
                chip.text = if (active) "✓ $name" else name
                chip.background = if (active) {
                    rippleBg(palette.secondaryContainer, palette.rippleOnSurface, radiusDp = 10f)
                } else {
                    rippleBg(Color.TRANSPARENT, palette.rippleOnSurface, palette.outline, dp(1f), 10f)
                }
                chip.setTextColor(if (active) palette.onSecondaryContainer else palette.onSurfaceVariant)
            }
            stretchCard.visibility = if (currentWindowAspectPreset == "Fullscreen") View.GONE else View.VISIBLE
        }
        for (preset in presets) {
            val chip = TextView(this).apply {
                text = preset
                textSize = 12.5f
                typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
                gravity = Gravity.CENTER
                minHeight = dp(34f)
                setPadding(dp(12f), dp(5f), dp(12f), dp(5f))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                    marginEnd = dp(6f)
                }
                setOnClickListener {
                    currentWindowAspectPreset = preset
                    updateAspectChips()
                    applyWindowAspectAndStretch()
                    saveQuickPrefs()
                }
            }
            chipViews.add(preset to chip)
            chipRow.addView(chip)
        }
        updateAspectChips()
        chipScroll.addView(chipRow)
        aspectCard.addView(chipScroll)
        displayPanel.addView(aspectCard)
        displayPanel.addView(stretchCard)


        val (shaderCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "Built-In Diamond Shader",
            subtitleText = "Shadows, bloom, water reflections & vibrance",
            initialChecked = builtinShaderEnabled,
            asCard = true,
            topMarginDp = 0f,
        ) { checked ->
            builtinShaderEnabled = checked
            applyLiveShaderConfig()
            saveQuickPrefs()
        }
        shaderPanel.addView(shaderCard)
        shaderPanel.addView(
            buildSliderCard("Sun & Canopy Shadows", 0, 100, shaderShadowStrength, "%", 8f) { next ->
                shaderShadowStrength = next
                applyLiveShaderConfig()
                saveQuickPrefs()
            },
        )
        shaderPanel.addView(
            buildSliderCard("Shadow Map Resolution", 512, 4096, shaderShadowResolution, "px", 8f) { next ->
                val snapped = ((next + 256) / 512 * 512).coerceIn(512, 4096)
                shaderShadowResolution = snapped
                applyLiveShaderConfig()
                saveQuickPrefs()
            },
        )
        shaderPanel.addView(
            buildSliderCard("Bloom & Light Glow", 0, 100, shaderBloomStrength, "%", 8f) { next ->
                shaderBloomStrength = next
                applyLiveShaderConfig()
                saveQuickPrefs()
            },
        )
        shaderPanel.addView(
            buildSliderCard("Color Vibrance", 0, 100, shaderVibranceStrength, "%", 8f) { next ->
                shaderVibranceStrength = next
                applyLiveShaderConfig()
                saveQuickPrefs()
            },
        )
        val (waterCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "Water Reflections & Specular",
            subtitleText = "Sky Fresnel reflection & sun glints",
            initialChecked = shaderWaterReflections,
            asCard = true,
            topMarginDp = 8f,
        ) { checked ->
            shaderWaterReflections = checked
            applyLiveShaderConfig()
            saveQuickPrefs()
        }
        shaderPanel.addView(waterCard)


        val (hudCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "Touch HUD Controls",
            subtitleText = "Show on-screen buttons during play",
            initialChecked = !overlay.isHudInvisibleActive(),
            asCard = true,
            topMarginDp = 0f,
        ) { visible ->
            overlay.setHudInvisibleActive(!visible)
        }
        val (mouseCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "In-Game Native Virtual Mouse",
            subtitleText = "Native MC cursor at 1:1 speed in menus & inventories",
            initialChecked = overlay.isVirtualMouseActive(),
            asCard = true,
            topMarginDp = 8f,
        ) { enabled ->
            overlay.setVirtualMouseActive(enabled)
        }
        val (invertCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "Invert Camera Y-Axis",
            subtitleText = "Flip vertical look direction",
            initialChecked = overlay.isInvertedY(),
            asCard = true,
            topMarginDp = 8f,
        ) { inverted ->
            overlay.setInvertedY(inverted)
            saveGlobalSettingsAsync(overlay.getGlobalSettings())
        }
        val (tapGesturesCard, _) = buildM3SwitchRow(
            palette = palette,
            titleText = "Touch Tap Gestures",
            subtitleText = "Tap screen to Right-Click (place/use) • Hold to Left-Click (break)",
            initialChecked = overlay.isTapGesturesEnabled(),
            asCard = true,
            topMarginDp = 8f,
        ) { enabled ->
            overlay.setTapGesturesEnabled(enabled)
            saveGlobalSettingsAsync(overlay.getGlobalSettings())
        }
        val pointerStyles = listOf(
            "pixel_crosshair" to "Pixel Crosshair",
            "classic_arrow" to "Classic Arrow",
            "minecraft_cross" to "MC Cross",
            "dot_ring" to "Dot Ring",
            "custom_png" to "Custom PNG",
        )
        var currentPointerStyle = overlay.getGlobalSettings().pointerStyle
        fun pointerStyleLabel(key: String): String =
            pointerStyles.firstOrNull { it.first == key }?.second ?: "Pixel Crosshair"
        val pointerStyleBtn = TextView(this).apply {
            text = "Pointer Style: ${pointerStyleLabel(currentPointerStyle)}"
            textSize = 13.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            setTextColor(palette.onSecondaryContainer)
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(16f), dp(12f), dp(16f), dp(12f))
            background = rippleBg(palette.surfaceContainer, palette.rippleOnSurface, radiusDp = 16f)
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                topMargin = dp(8f)
            }
            setOnClickListener {
                val idx = pointerStyles.indexOfFirst { it.first == currentPointerStyle }.let { if (it < 0) 0 else it }
                val nextPair = pointerStyles[(idx + 1) % pointerStyles.size]
                currentPointerStyle = nextPair.first
                text = "Pointer Style: ${nextPair.second}"
                val nextGlobal = overlay.getGlobalSettings().copy(pointerStyle = currentPointerStyle)
                TouchControlsManager.saveGlobalSettings(this@HorizonGameActivity, nextGlobal)
                val activeLay = TouchControlsManager.loadLayout(this@HorizonGameActivity, nextGlobal.activeLayoutName)
                touchOverlay?.reloadConfig(activeLay, nextGlobal)
            }
        }
        controlsPanel.addView(hudCard)
        controlsPanel.addView(mouseCard)
        controlsPanel.addView(pointerStyleBtn)
        controlsPanel.addView(invertCard)
        controlsPanel.addView(tapGesturesCard)
        controlsPanel.addView(
            buildSliderCard("Camera & Mouse Sensitivity", 20, 260, overlay.getSensitivityPercent(), "%", 8f) { pct ->
                overlay.setSensitivityPercent(pct)
                saveGlobalSettingsAsync(overlay.getGlobalSettings())
            },
        )
        controlsPanel.addView(
            buildSliderCard("Control Button Opacity", 20, 100, overlay.getControlOpacityPercent(), "%", 8f) { pct ->
                overlay.setControlOpacityPercent(pct)
                saveGlobalSettingsAsync(overlay.getGlobalSettings())
            },
        )
        controlsPanel.addView(
            buildSliderCard("Control Button Scale", 50, 150, overlay.getGlobalSettings().controlSizePercent, "%", 8f) { pct ->
                val nextGlobal = overlay.getGlobalSettings().copy(controlSizePercent = pct)
                saveGlobalSettingsAsync(nextGlobal)
                val activeLay = TouchControlsManager.loadLayout(this, nextGlobal.activeLayoutName)
                overlay.reloadConfig(activeLay, nextGlobal)
            },
        )

        val layoutsCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14f), dp(12f), dp(14f), dp(12f))
            background = roundedBg(palette.surfaceContainer, radiusDp = 18f)
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                topMargin = dp(8f)
            }
        }
        layoutsCard.addView(TextView(this).apply {
            text = "Active Control Layout"
            setTextColor(palette.onSurface)
            textSize = 13.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            setPadding(0, 0, 0, dp(8f))
        })
        val allLayouts = TouchControlsManager.listLayouts(this)
        val layoutScroll = HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false }
        val layoutChipRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        val layoutChips = mutableListOf<Pair<String, TextView>>()
        var currentLayoutName = overlay.getActiveLayoutName()
        fun refreshLayoutChips() {
            for ((name, tv) in layoutChips) {
                val active = name.equals(currentLayoutName, ignoreCase = true)
                tv.text = if (active) "✓ $name" else name
                tv.background = if (active) {
                    rippleBg(palette.primaryContainer, palette.rippleOnSurface, radiusDp = 10f)
                } else {
                    rippleBg(Color.TRANSPARENT, palette.rippleOnSurface, palette.outline, dp(1f), 10f)
                }
                tv.setTextColor(if (active) palette.onPrimaryContainer else palette.onSurfaceVariant)
            }
        }
        for (lay in allLayouts) {
            val tv = TextView(this).apply {
                text = lay.name
                textSize = 12.5f
                gravity = Gravity.CENTER
                minHeight = dp(34f)
                setPadding(dp(12f), dp(5f), dp(12f), dp(5f))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                    marginEnd = dp(6f)
                }
                setOnClickListener {
                    currentLayoutName = lay.name
                    val nextGlobal = overlay.getGlobalSettings().copy(activeLayoutName = lay.name)
                    saveGlobalSettingsAsync(nextGlobal)
                    overlay.reloadConfig(lay, nextGlobal)
                    refreshLayoutChips()
                }
            }
            layoutChips.add(lay.name to tv)
            layoutChipRow.addView(tv)
        }
        refreshLayoutChips()
        layoutScroll.addView(layoutChipRow)
        layoutsCard.addView(layoutScroll)

        var launchingControlEditor = false
        val openEditorBtn = TextView(this).apply {
            text = "Open Control Editor"
            textSize = 13.5f
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            gravity = Gravity.CENTER
            setTextColor(palette.onPrimary)
            background = rippleBg(palette.primary, palette.rippleOnSurface, radiusDp = 14f)
            setPadding(dp(16f), dp(11f), dp(16f), dp(11f))
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                topMargin = dp(10f)
            }
            setOnClickListener {
                launchingControlEditor = true
                dialog.dismiss()
                quickSettingsDialog = null
                touchOverlay?.visibility = View.GONE
                startActivity(Intent(this@HorizonGameActivity, InGameControlEditorActivity::class.java))
            }
        }
        layoutsCard.addView(openEditorBtn)
        controlsPanel.addView(layoutsCard)

        fun sendKeyTap(key: String) {
            dialog.dismiss()
            HorizonNativeBridge.sendKey(key, true)
            HorizonNativeBridge.sendKey(key, false)
        }
        fun sendKeyCombo(modKey: String, key: String) {
            dialog.dismiss()
            HorizonNativeBridge.sendKey(modKey, true)
            HorizonNativeBridge.sendKey(key, true)
            HorizonNativeBridge.sendKey(key, false)
            HorizonNativeBridge.sendKey(modKey, false)
        }
        fun buildSystemTile(
            label: String,
            badge: String,
            danger: Boolean = false,
            onClick: (TextView) -> Unit,
        ): LinearLayout {
            val fill = if (danger) Color.rgb(66, 20, 26) else palette.surfaceContainer
            val stroke = if (danger) Color.rgb(180, 92, 96) else palette.outlineVariant
            val titleColor = if (danger) Color.rgb(255, 218, 214) else palette.onSurface
            val badgeBg = if (danger) Color.rgb(104, 30, 38) else palette.surfaceContainerHighest
            val badgeFg = if (danger) Color.rgb(255, 218, 214) else palette.onSurfaceVariant
            val titleTv = TextView(this).apply {
                text = label
                textSize = 12.2f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setTextColor(titleColor)
                maxLines = 1
                ellipsize = android.text.TextUtils.TruncateAt.END
                layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                    marginEnd = dp(6f)
                }
            }
            val badgeTv = TextView(this).apply {
                text = badge
                textSize = 9.8f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setTextColor(badgeFg)
                setPadding(dp(6f), dp(2f), dp(6f), dp(2f))
                background = roundedBg(badgeBg, radiusDp = 7f)
            }
            return LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                minimumHeight = dp(44f)
                setPadding(dp(11f), dp(8f), dp(9f), dp(8f))
                background = rippleBg(fill, palette.rippleOnSurface, stroke, max(1, dp(1f)), 14f)
                addView(titleTv)
                addView(badgeTv)
                setOnClickListener { onClick(titleTv) }
            }
        }
        fun addTileRow(left: View, right: View, topMarginDp: Float = 6f) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT,
                ).apply {
                    if (topMarginDp > 0f) topMargin = dp(topMarginDp)
                }
            }
            left.layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                marginEnd = dp(6f)
            }
            right.layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
            row.addView(left)
            row.addView(right)
            systemPanel.addView(row)
        }
        addTileRow(
            buildSystemTile("Debug HUD", "F3") { sendKeyTap("f3") },
            buildSystemTile("Camera View", "F5") { sendKeyTap("f5") },
            topMarginDp = 0f,
        )
        addTileRow(
            buildSystemTile("Screenshot", "F2") { sendKeyTap("f2") },
            buildSystemTile("Hide HUD", "F1") { sendKeyTap("f1") },
        )
        addTileRow(
            buildSystemTile("Reload Chunks", "F3+A") { sendKeyCombo("f3", "a") },
            buildSystemTile("Reload Packs", "F3+T") { sendKeyCombo("f3", "t") },
        )
        addTileRow(
            buildSystemTile("Chunk Borders", "F3+G") { sendKeyCombo("f3", "g") },
            buildSystemTile("Hitboxes", "F3+B") { sendKeyCombo("f3", "b") },
        )
        addTileRow(
            buildSystemTile("Open Chat", "T") {
                dialog.dismiss()
                HorizonNativeBridge.sendKey("t", true)
                HorizonNativeBridge.sendKey("t", false)
                mainHandler.postDelayed({
                    imeDismissCooldownUntilMs = 0L
                    manualImeOpen = true
                    lastImeWanted = true
                    showGameSoftKeyboard()
                }, 40L)
            },
            buildSystemTile("Player List", "TAB") { sendKeyTap("tab") },
        )
        addTileRow(
            buildSystemTile("Soft Keyboard", "IME") {
                dialog.dismiss()
                imeDismissCooldownUntilMs = 0L
                manualImeOpen = true
                lastImeWanted = true
                showGameSoftKeyboard()
            },
            buildSystemTile("Copy Logs", "LOG") {
                Thread {
                    val tail = readLatestLogTail(24576)
                    mainHandler.post {
                        if (tail.isBlank()) {
                            Toast.makeText(this, "No logs found in latest.log yet", Toast.LENGTH_SHORT).show()
                        } else {
                            val cm = clipboardManagerRef
                                ?: (getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager)
                            cm?.setPrimaryClip(ClipData.newPlainText("Diamond Launcher Logs", tail))
                            Toast.makeText(this, "Copied latest.log tail to clipboard", Toast.LENGTH_SHORT).show()
                        }
                    }
                }.start()
            },
        )
        var forceCloseArmedAtMs = 0L
        addTileRow(
            buildSystemTile("Trim Memory", "GC") {
                System.gc()
                Runtime.getRuntime().gc()
                Toast.makeText(this, "Requested memory trim", Toast.LENGTH_SHORT).show()
            },
            buildSystemTile("Force Close", "KILL", danger = true) { titleTv ->
                val now = System.currentTimeMillis()
                if (now - forceCloseArmedAtMs <= 4000L) {
                    dialog.dismiss()
                    finishAndRemoveTask()
                    android.os.Process.killProcess(android.os.Process.myPid())
                } else {
                    forceCloseArmedAtMs = now
                    titleTv.text = "Tap Again"
                    mainHandler.postDelayed({
                        if (System.currentTimeMillis() - forceCloseArmedAtMs >= 3900L && dialog.isShowing) {
                            titleTv.text = "Force Close"
                        }
                    }, 4000L)
                }
            },
        )

        val tabs = listOf(
            "Display" to displayPanel,
            "Controls" to controlsPanel,
            "System" to systemPanel,
        )
        val tabButtons = mutableListOf<TextView>()
        fun selectTab(index: Int) {
            for (i in tabs.indices) {
                val active = i == index
                val panel = tabs[i].second
                if (active) {
                    if (panel.visibility != View.VISIBLE) {
                        panel.alpha = 0f
                        panel.visibility = View.VISIBLE
                        panel.animate().alpha(1f).setDuration(140L).start()
                    }
                } else {
                    panel.visibility = View.GONE
                }
                val btn = tabButtons[i]
                btn.background = if (active) {
                    rippleBg(palette.secondaryContainer, palette.rippleOnSurface, radiusDp = 14f)
                } else {
                    rippleBg(Color.TRANSPARENT, palette.rippleOnSurface, radiusDp = 14f)
                }
                btn.setTextColor(if (active) palette.onSecondaryContainer else palette.onSurfaceVariant)
            }
            rightScroll.scrollTo(0, 0)
        }
        for ((idx, pair) in tabs.withIndex()) {
            val tabBtn = TextView(this).apply {
                text = pair.first
                textSize = 13f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                gravity = Gravity.CENTER_VERTICAL or Gravity.START
                setPadding(dp(14f), dp(12f), dp(10f), dp(12f))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                    bottomMargin = dp(4f)
                }
                setOnClickListener { selectTab(idx) }
            }
            tabButtons.add(tabBtn)
            leftRail.addView(tabBtn)
            contentHolder.addView(pair.second)
        }
        selectTab(0)

        splitRow.addView(leftRail)
        splitRow.addView(rightScroll)
        outerModal.addView(splitRow)

        dialog.setContentView(outerModal)
        dialog.window?.setLayout(modalW, modalH)
        dialog.setOnDismissListener {
            if (quickSettingsDialog === dialog) {
                quickSettingsDialog = null
            }
            if (!isFinishing && !isDestroyed && !launchingControlEditor) {
                touchOverlay?.visibility = View.VISIBLE
                enableImmersiveFullscreen()
            }
        }
        outerModal.alpha = 0f
        outerModal.scaleX = 0.94f
        outerModal.scaleY = 0.94f
        if (!activityResumed || isFinishing || isDestroyed || window?.decorView?.windowToken == null) {
            touchOverlay?.visibility = View.VISIBLE
            return
        }
        val shown = runCatching { dialog.show() }.isSuccess
        if (!shown) {
            touchOverlay?.visibility = View.VISIBLE
            return
        }
        quickSettingsDialog = dialog
        outerModal.animate()
            .alpha(1f)
            .scaleX(1f)
            .scaleY(1f)
            .setDuration(170L)
            .setInterpolator(DecelerateInterpolator(1.6f))
            .start()
    }

    private fun openInGameLiveControlEditor() {
        if (!activityResumed || isFinishing || isDestroyed || window?.decorView?.windowToken == null) return
        if (controlEditorDialog?.isShowing == true) {
            runCatching { controlEditorDialog?.dismiss() }
            controlEditorDialog = null
        }
        val overlay = touchOverlay ?: return
        val palette = M3DynamicPalette.fromContext(this)
        var globalCfg = TouchControlsManager.loadGlobalSettings(this)
        var workingLayout = TouchControlsManager.loadLayout(this, globalCfg.activeLayoutName)
        val workingButtons = ArrayList(workingLayout.buttons)
        val undoStack = ArrayDeque<List<com.logosforgestudios.diamond.controls.TouchButtonElement>>()
        var selectedId: String? = workingButtons.firstOrNull()?.id
        var snapGrid = true

        overlay.visibility = View.INVISIBLE

        val editorDialog = Dialog(this, android.R.style.Theme_Translucent_NoTitleBar_Fullscreen)
        editorDialog.requestWindowFeature(Window.FEATURE_NO_TITLE)
        editorDialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(Color.argb(130, 5, 5, 8)))
            setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
        }

        val rootFrame = FrameLayout(this).apply {
            layoutParams = ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            )
        }

        val statusLabel = TextView(this).apply {
            setTextColor(palette.onSurface)
            textSize = 12f
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
        }

        fun pushUndo() {
            if (undoStack.size >= 20) undoStack.removeFirst()
            undoStack.addLast(workingButtons.toList())
        }

        fun refreshStatusLabel() {
            val sel = workingButtons.firstOrNull { it.id == selectedId }
            statusLabel.text = if (sel != null) {
                "${sel.text} • ${sel.widthDp.toInt()}x${sel.heightDp.toInt()}dp • ${sel.visibilityMode.displayName}"
            } else {
                "${workingLayout.name} (${workingButtons.size} btns)"
            }
        }

        val canvasView = object : View(this) {
            private val fillP = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
            private val strokeP = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
            private val handleP = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
            private val textP = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                textAlign = Paint.Align.CENTER
                isFakeBoldText = true
            }
            private val gridP = Paint().apply {
                color = Color.argb(36, 255, 255, 255)
                strokeWidth = 1f
            }
            private val guideP = Paint().apply {
                color = Color.argb(160, 255, 255, 255)
                strokeWidth = dpF(1.2f)
            }
            private val rect = RectF()
            private var dragIndex = -1
            private var resizing = false
            private var startTouchX = 0f
            private var startTouchY = 0f
            private var startNormX = 0f
            private var startNormY = 0f
            private var startWidthDp = 54f
            private var startHeightDp = 54f
            private var activeGuideX = -1f
            private var activeGuideY = -1f

            private fun btnRect(btn: com.logosforgestudios.diamond.controls.TouchButtonElement, out: RectF) {
                val bw = dpF(btn.widthDp)
                val bh = dpF(btn.heightDp)
                val l = (btn.normX * width - bw * 0.5f).coerceIn(0f, max(0f, width - bw))
                val t = (btn.normY * height - bh * 0.5f).coerceIn(0f, max(0f, height - bh))
                out.set(l, t, l + bw, t + bh)
            }

            private fun cornerRadius(btn: com.logosforgestudios.diamond.controls.TouchButtonElement, r: RectF): Float {
                val m = min(r.width(), r.height())
                return when (btn.shapePreset) {
                    com.logosforgestudios.diamond.controls.ButtonShapePreset.PILL -> m * 0.5f
                    com.logosforgestudios.diamond.controls.ButtonShapePreset.SHARP -> dpF(3f)
                    com.logosforgestudios.diamond.controls.ButtonShapePreset.SQUIRCLE -> m * 0.36f
                    else -> m * (btn.cornerTopLeftPercent.coerceIn(0, 50) / 100f)
                }
            }

            override fun onDraw(canvas: Canvas) {
                super.onDraw(canvas)
                if (snapGrid && width > 0 && height > 0) {
                    val cols = 20
                    val rows = 12
                    for (c in 1 until cols) {
                        val x = width * (c / cols.toFloat())
                        canvas.drawLine(x, 0f, x, height.toFloat(), gridP)
                    }
                    for (r in 1 until rows) {
                        val y = height * (r / rows.toFloat())
                        canvas.drawLine(0f, y, width.toFloat(), y, gridP)
                    }
                }
                if (activeGuideX >= 0f) {
                    canvas.drawLine(activeGuideX, 0f, activeGuideX, height.toFloat(), guideP)
                }
                if (activeGuideY >= 0f) {
                    canvas.drawLine(0f, activeGuideY, width.toFloat(), activeGuideY, guideP)
                }
                val handleRad = dpF(7.5f)
                for (btn in workingButtons) {
                    btnRect(btn, rect)
                    val isSel = btn.id == selectedId
                    val alphaFill = ((btn.opacityPercent.coerceIn(15, 100) / 100f) * (if (isSel) 230f else 185f)).toInt().coerceIn(35, 240)
                    fillP.color = if (isSel) Color.argb(alphaFill, 27, 27, 34) else Color.argb(alphaFill, 11, 11, 15)
                    val rad = cornerRadius(btn, rect)
                    canvas.drawRoundRect(rect, rad, rad, fillP)
                    strokeP.color = if (isSel) Color.rgb(255, 255, 255) else Color.argb(200, 72, 72, 84)
                    strokeP.strokeWidth = dpF(if (isSel) 2.2f else 1.1f)
                    canvas.drawRoundRect(rect, rad, rad, strokeP)
                    textP.color = Color.rgb(255, 255, 255)
                    textP.textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, btn.textSizeSp, resources.displayMetrics)
                    val fm = textP.fontMetrics
                    canvas.drawText(btn.text, rect.centerX(), rect.centerY() - (fm.ascent + fm.descent) * 0.5f, textP)
                    if (isSel) {
                        handleP.color = Color.rgb(255, 255, 255)
                        canvas.drawCircle(rect.right, rect.bottom, handleRad, handleP)
                        strokeP.color = Color.rgb(5, 5, 8)
                        strokeP.strokeWidth = dpF(1.5f)
                        canvas.drawCircle(rect.right, rect.bottom, handleRad, strokeP)
                    }
                }
            }

            override fun onTouchEvent(event: MotionEvent): Boolean {
                when (event.actionMasked) {
                    MotionEvent.ACTION_DOWN -> {
                        val x = event.x
                        val y = event.y
                        val selIdx = workingButtons.indexOfFirst { it.id == selectedId }
                        if (selIdx >= 0) {
                            btnRect(workingButtons[selIdx], rect)
                            val dxH = x - rect.right
                            val dyH = y - rect.bottom
                            val hitR = dpF(20f)
                            if (dxH * dxH + dyH * dyH <= hitR * hitR) {
                                pushUndo()
                                dragIndex = selIdx
                                resizing = true
                                startTouchX = x
                                startTouchY = y
                                startWidthDp = workingButtons[selIdx].widthDp
                                startHeightDp = workingButtons[selIdx].heightDp
                                return true
                            }
                        }
                        var hitIdx = -1
                        for (i in workingButtons.lastIndex downTo 0) {
                            btnRect(workingButtons[i], rect)
                            if (rect.contains(x, y)) {
                                hitIdx = i
                                break
                            }
                        }
                        if (hitIdx >= 0) {
                            pushUndo()
                            val hit = workingButtons[hitIdx]
                            selectedId = hit.id
                            dragIndex = hitIdx
                            resizing = false
                            startTouchX = x
                            startTouchY = y
                            startNormX = hit.normX
                            startNormY = hit.normY
                            refreshStatusLabel()
                            invalidate()
                            return true
                        }
                    }
                    MotionEvent.ACTION_MOVE -> {
                        if (dragIndex < 0 || dragIndex >= workingButtons.size || width <= 0 || height <= 0) {
                            return false
                        }
                        val b = workingButtons[dragIndex]
                        if (resizing) {
                            val dDpX = (event.x - startTouchX) / resources.displayMetrics.density
                            val dDpY = (event.y - startTouchY) / resources.displayMetrics.density
                            val nextW = (startWidthDp + dDpX).coerceIn(24f, 150f)
                            val nextH = if (b.linkDimensions) nextW else (startHeightDp + dDpY).coerceIn(24f, 150f)
                            workingButtons[dragIndex] = b.copy(widthDp = nextW, heightDp = nextH)
                            refreshStatusLabel()
                            postInvalidateOnAnimation()
                            return true
                        }
                        var nx = (startNormX + (event.x - startTouchX) / width.toFloat()).coerceIn(0.03f, 0.97f)
                        var ny = (startNormY + (event.y - startTouchY) / height.toFloat()).coerceIn(0.04f, 0.96f)
                        if (snapGrid) {
                            nx = (kotlin.math.round(nx * 40f) / 40f).coerceIn(0.03f, 0.97f)
                            ny = (kotlin.math.round(ny * 24f) / 24f).coerceIn(0.04f, 0.96f)
                        }
                        activeGuideX = if (kotlin.math.abs(nx - 0.5f) < 0.015f) width * 0.5f else -1f
                        activeGuideY = if (kotlin.math.abs(ny - 0.5f) < 0.02f) height * 0.5f else -1f
                        workingButtons[dragIndex] = b.copy(normX = nx, normY = ny)
                        postInvalidateOnAnimation()
                        return true
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        dragIndex = -1
                        resizing = false
                        activeGuideX = -1f
                        activeGuideY = -1f
                        invalidate()
                    }
                }
                return true
            }
        }
        rootFrame.addView(
            canvasView,
            FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT),
        )

        fun updateSel(transform: (com.logosforgestudios.diamond.controls.TouchButtonElement) -> com.logosforgestudios.diamond.controls.TouchButtonElement) {
            val idx = workingButtons.indexOfFirst { it.id == selectedId }
            if (idx < 0) return
            pushUndo()
            workingButtons[idx] = transform(workingButtons[idx])
            refreshStatusLabel()
            canvasView.invalidate()
        }

        fun openAddButtonDialog() {
            val presets = listOf(
                Triple("W", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "w"),
                Triple("A", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "a"),
                Triple("S", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "s"),
                Triple("D", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "d"),
                Triple("JUMP", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "space"),
                Triple("SNEAK", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "lshift"),
                Triple("SPRINT", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "lctrl"),
                Triple("PRI", com.logosforgestudios.diamond.controls.ControlEventType.MOUSE, "mouse_left"),
                Triple("SEC", com.logosforgestudios.diamond.controls.ControlEventType.MOUSE, "mouse_right"),
                Triple("INV", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "e"),
                Triple("DROP", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "q"),
                Triple("CHAT", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "t"),
                Triple("TAB", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "tab"),
                Triple("ESC", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "escape"),
                Triple("F3", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "f3"),
                Triple("F5", com.logosforgestudios.diamond.controls.ControlEventType.KEYBOARD, "f5"),
                Triple("MOUSE", com.logosforgestudios.diamond.controls.ControlEventType.SPECIAL, "toggle_mouse"),
                Triple("HUD", com.logosforgestudios.diamond.controls.ControlEventType.SPECIAL, "toggle_hud_controls"),
            )
            val dlg = Dialog(this)
            dlg.requestWindowFeature(Window.FEATURE_NO_TITLE)
            dlg.window?.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            val container = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(16f), dp(14f), dp(16f), dp(14f))
                background = roundedBg(palette.surfaceContainerHigh, palette.outlineVariant, dp(1f), 22f)
            }
            container.addView(TextView(this).apply {
                text = "Add Control Button"
                setTextColor(palette.onSurface)
                textSize = 15f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setPadding(0, 0, 0, dp(10f))
            })
            val scroll = ScrollView(this).apply {
                layoutParams = LinearLayout.LayoutParams(dp(340f), dp(220f))
            }
            val listCol = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            presets.chunked(3).forEach { rowItems ->
                val row = LinearLayout(this).apply {
                    orientation = LinearLayout.HORIZONTAL
                    layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                        bottomMargin = dp(6f)
                    }
                }
                rowItems.forEach { (label, evType, evVal) ->
                    val btnView = TextView(this).apply {
                        text = label
                        textSize = 12f
                        typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                        gravity = Gravity.CENTER
                        setTextColor(palette.onSecondaryContainer)
                        background = rippleBg(palette.secondaryContainer, palette.rippleOnSurface, radiusDp = 12f)
                        setPadding(dp(8f), dp(10f), dp(8f), dp(10f))
                        layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply {
                            marginEnd = dp(6f)
                        }
                        setOnClickListener {
                            pushUndo()
                            val slot0 = com.logosforgestudios.diamond.controls.ControlEventSlot(evType, evVal, label)
                            val created = com.logosforgestudios.diamond.controls.TouchButtonElement(
                                text = label,
                                normX = 0.5f,
                                normY = 0.5f,
                                widthDp = 54f,
                                heightDp = 54f,
                                slots = listOf(
                                    slot0,
                                    com.logosforgestudios.diamond.controls.ControlEventSlot(),
                                    com.logosforgestudios.diamond.controls.ControlEventSlot(),
                                    com.logosforgestudios.diamond.controls.ControlEventSlot(),
                                ),
                            )
                            workingButtons.add(created)
                            selectedId = created.id
                            refreshStatusLabel()
                            canvasView.invalidate()
                            dlg.dismiss()
                        }
                    }
                    row.addView(btnView)
                }
                listCol.addView(row)
            }
            scroll.addView(listCol)
            container.addView(scroll)
            dlg.setContentView(container)
            if (activityResumed && !isFinishing && !isDestroyed && window?.decorView?.windowToken != null) {
                runCatching { dlg.show() }
            }
        }

        fun openButtonInspectorDialog() {
            val idx = workingButtons.indexOfFirst { it.id == selectedId }
            if (idx < 0) return
            var current = workingButtons[idx]
            val dlg = Dialog(this)
            dlg.requestWindowFeature(Window.FEATURE_NO_TITLE)
            dlg.window?.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            val outer = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(16f), dp(14f), dp(16f), dp(14f))
                background = roundedBg(palette.surfaceContainerHigh, palette.outlineVariant, dp(1f), 22f)
            }
            outer.addView(TextView(this).apply {
                text = "Edit Button: ${current.text}"
                setTextColor(palette.onSurface)
                textSize = 15f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setPadding(0, 0, 0, dp(8f))
            })
            val scroll = ScrollView(this).apply {
                layoutParams = LinearLayout.LayoutParams(dp(380f), dp(250f))
            }
            val form = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

            val labelInput = EditText(this).apply {
                setText(current.text)
                hint = "Button label"
                setTextColor(palette.onSurface)
                setHintTextColor(palette.onSurfaceVariant)
                background = roundedBg(palette.surfaceContainer, palette.outlineVariant, dp(1f), 12f)
                setPadding(dp(12f), dp(8f), dp(12f), dp(8f))
                textSize = 13f
            }
            form.addView(labelInput)

            fun addSlider(title: String, minV: Int, maxV: Int, initV: Int, unit: String, onCh: (Int) -> Unit) {
                val valTv = TextView(this).apply {
                    text = "$initV$unit"
                    setTextColor(palette.primary)
                    textSize = 12f
                    typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                }
                val hdr = LinearLayout(this).apply {
                    orientation = LinearLayout.HORIZONTAL
                    setPadding(0, dp(8f), 0, dp(2f))
                    addView(TextView(this@HorizonGameActivity).apply {
                        text = title
                        setTextColor(palette.onSurface)
                        textSize = 12.5f
                        layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
                    })
                    addView(valTv)
                }
                val sb = SeekBar(this).apply {
                    max = maxV - minV
                    progress = (initV - minV).coerceIn(0, maxV - minV)
                    setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                        override fun onProgressChanged(s: SeekBar?, p: Int, fromUser: Boolean) {
                            val v = minV + p
                            valTv.text = "$v$unit"
                            onCh(v)
                        }
                        override fun onStartTrackingTouch(s: SeekBar?) {}
                        override fun onStopTrackingTouch(s: SeekBar?) {}
                    })
                }
                form.addView(hdr)
                form.addView(sb)
            }

            addSlider("Width", 24, 150, current.widthDp.toInt(), "dp") { v ->
                current = current.copy(widthDp = v.toFloat())
            }
            addSlider("Height", 24, 150, current.heightDp.toInt(), "dp") { v ->
                current = current.copy(heightDp = v.toFloat())
            }
            addSlider("Opacity", 15, 100, current.opacityPercent, "%") { v ->
                current = current.copy(opacityPercent = v)
            }
            addSlider("Text Size", 8, 20, current.textSizeSp.toInt(), "sp") { v ->
                current = current.copy(textSizeSp = v.toFloat())
            }

            val (togRow, _) = buildM3SwitchRow(palette, "Toggleable", "Tap once to hold, tap again to release", current.toggleable, asCard = false, topMarginDp = 6f) {
                current = current.copy(toggleable = it)
            }
            val (swipeRow, _) = buildM3SwitchRow(palette, "Swipeable", "Allow finger swipe across this button", current.swipe, asCard = false, topMarginDp = 4f) {
                current = current.copy(swipe = it)
            }
            val (passRow, _) = buildM3SwitchRow(palette, "Pass-Through Camera", "Drag camera look through this button", current.passThrough, asCard = false, topMarginDp = 4f) {
                current = current.copy(passThrough = it)
            }
            form.addView(togRow)
            form.addView(swipeRow)
            form.addView(passRow)

            scroll.addView(form)
            outer.addView(scroll)

            val btnRow = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.END
                setPadding(0, dp(10f), 0, 0)
            }
            val shapeBtn = TextView(this).apply {
                text = "Shape: ${current.shapePreset.displayName}"
                textSize = 12f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setTextColor(palette.onSecondaryContainer)
                background = rippleBg(palette.secondaryContainer, palette.rippleOnSurface, radiusDp = 12f)
                setPadding(dp(10f), dp(8f), dp(10f), dp(8f))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                    marginEnd = dp(8f)
                }
                setOnClickListener {
                    val vals = com.logosforgestudios.diamond.controls.ButtonShapePreset.entries
                    val next = vals[(vals.indexOf(current.shapePreset) + 1) % vals.size]
                    current = current.copy(shapePreset = next)
                    text = "Shape: ${next.displayName}"
                }
            }
            val applyBtn = TextView(this).apply {
                text = "Apply"
                textSize = 12.5f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setTextColor(palette.onPrimary)
                background = rippleBg(palette.primary, palette.rippleOnSurface, radiusDp = 12f)
                setPadding(dp(16f), dp(8f), dp(16f), dp(8f))
                setOnClickListener {
                    val targetIdx = workingButtons.indexOfFirst { it.id == current.id }
                    if (targetIdx >= 0) {
                        val cleanLabel = labelInput.text?.toString()?.trim()?.ifBlank { current.text } ?: current.text
                        pushUndo()
                        workingButtons[targetIdx] = current.copy(text = cleanLabel)
                        refreshStatusLabel()
                        canvasView.invalidate()
                    }
                    dlg.dismiss()
                }
            }
            btnRow.addView(shapeBtn)
            btnRow.addView(applyBtn)
            outer.addView(btnRow)
            dlg.setContentView(outer)
            if (activityResumed && !isFinishing && !isDestroyed && window?.decorView?.windowToken != null) {
                runCatching { dlg.show() }
            }
        }

        fun toolbarPill(label: String, accent: Boolean = false, onClick: () -> Unit): TextView {
            return TextView(this).apply {
                text = label
                textSize = 11.5f
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                setTextColor(if (accent) palette.onPrimary else palette.onSecondaryContainer)
                background = rippleBg(
                    if (accent) palette.primary else palette.secondaryContainer,
                    palette.rippleOnSurface,
                    radiusDp = 12f,
                )
                setPadding(dp(10f), dp(6f), dp(10f), dp(6f))
                layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                    marginEnd = dp(6f)
                }
                setOnClickListener { onClick() }
            }
        }

        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(12f), dp(8f), dp(12f), dp(8f))
            background = roundedBg(palette.surfaceContainerHigh, palette.outlineVariant, dp(1f), 20f)
        }
        val barScroll = HorizontalScrollView(this).apply {
            isHorizontalScrollBarEnabled = false
            layoutParams = LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f)
        }
        val barRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        refreshStatusLabel()
        barRow.addView(statusLabel.apply { setPadding(0, 0, dp(10f), 0) })
        barRow.addView(toolbarPill("+ Add", accent = true) { openAddButtonDialog() })
        barRow.addView(toolbarPill("Edit") { openButtonInspectorDialog() })
        barRow.addView(toolbarPill("Vis") {
            updateSel { b ->
                val vals = com.logosforgestudios.diamond.controls.ButtonVisibilityMode.entries
                val next = vals[(vals.indexOf(b.visibilityMode) + 1) % vals.size]
                b.copy(visibilityMode = next)
            }
        })
        lateinit var gridPill: TextView
        gridPill = toolbarPill("Grid: ON") {
            snapGrid = !snapGrid
            gridPill.text = if (snapGrid) "Grid: ON" else "Grid: OFF"
            canvasView.invalidate()
        }
        barRow.addView(gridPill)
        barRow.addView(toolbarPill("Undo") {
            if (undoStack.isNotEmpty()) {
                val prev = undoStack.removeLast()
                workingButtons.clear()
                workingButtons.addAll(prev)
                if (workingButtons.none { it.id == selectedId }) {
                    selectedId = workingButtons.firstOrNull()?.id
                }
                refreshStatusLabel()
                canvasView.invalidate()
            }
        })
        barRow.addView(toolbarPill("Clone") {
            val cur = workingButtons.firstOrNull { it.id == selectedId } ?: return@toolbarPill
            pushUndo()
            val clone = cur.copy(
                id = java.util.UUID.randomUUID().toString(),
                normX = (cur.normX + 0.05f).coerceIn(0.05f, 0.95f),
                normY = (cur.normY + 0.05f).coerceIn(0.05f, 0.95f),
            )
            workingButtons.add(clone)
            selectedId = clone.id
            refreshStatusLabel()
            canvasView.invalidate()
        })
        barRow.addView(toolbarPill("Del") {
            val id = selectedId ?: return@toolbarPill
            pushUndo()
            workingButtons.removeAll { it.id == id }
            selectedId = workingButtons.firstOrNull()?.id
            refreshStatusLabel()
            canvasView.invalidate()
        })
        barRow.addView(toolbarPill("Save", accent = true) {
            val targetName = if (workingLayout.isDefault || workingLayout.name.equals(TouchControlsManager.DEFAULT_LAYOUT_NAME, ignoreCase = true)) {
                "Custom In-Game"
            } else {
                workingLayout.name
            }
            val toSave = workingLayout.copy(name = targetName, isDefault = false, buttons = workingButtons.toList())
            TouchControlsManager.saveCustomLayout(this, toSave, allowOverwriteExistingCustom = true)
            val nextGlobal = globalCfg.copy(activeLayoutName = toSave.name)
            TouchControlsManager.saveGlobalSettings(this, nextGlobal)
            overlay.reloadConfig(toSave, nextGlobal)
            editorDialog.dismiss()
        })
        barRow.addView(toolbarPill("Close") { editorDialog.dismiss() })
        barScroll.addView(barRow)
        topBar.addView(barScroll)

        rootFrame.addView(
            topBar,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP or Gravity.CENTER_HORIZONTAL,
            ).apply {
                setMargins(dp(12f), dp(10f), dp(12f), 0)
            },
        )

        editorDialog.setContentView(rootFrame)
        editorDialog.setOnDismissListener {
            if (controlEditorDialog === editorDialog) {
                controlEditorDialog = null
            }
            if (!isFinishing && !isDestroyed) {
                touchOverlay?.visibility = View.VISIBLE
                enableImmersiveFullscreen()
            }
        }
        if (!activityResumed || isFinishing || isDestroyed || window?.decorView?.windowToken == null) {
            touchOverlay?.visibility = View.VISIBLE
            return
        }
        val shown = runCatching { editorDialog.show() }.isSuccess
        if (shown) {
            controlEditorDialog = editorDialog
        } else {
            touchOverlay?.visibility = View.VISIBLE
        }
    }

    private fun drainPendingOpenUrls() {
        val rawUrl = HorizonNativeBridge.pollOpenUrl()?.trim() ?: return
        if (rawUrl.isEmpty()) return
        val lower = rawUrl.lowercase()
        if (lower.startsWith("folder://")) {
            val folderPath = rawUrl.removePrefix("folder://").trim()
            if (folderPath.isNotEmpty()) {
                val targetDir = java.io.File(folderPath)
                runCatching { targetDir.mkdirs() }
                val docUri = com.logosforgestudios.diamond.storage.DiamondStorageProvider
                    .buildDocumentUriForFile(this, targetDir)
                var opened = runCatching {
                    val viewDirIntent = Intent(Intent.ACTION_VIEW).apply {
                        setDataAndType(docUri, android.provider.DocumentsContract.Document.MIME_TYPE_DIR)
                        addFlags(
                            Intent.FLAG_GRANT_READ_URI_PERMISSION or
                                Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                                Intent.FLAG_ACTIVITY_NEW_TASK,
                        )
                    }
                    startActivity(viewDirIntent)
                }.isSuccess
                if (!opened) {
                    opened = runCatching {
                        val treeIntent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
                            if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.O) {
                                putExtra(android.provider.DocumentsContract.EXTRA_INITIAL_URI, docUri)
                            }
                            addFlags(
                                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                                    Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                                    Intent.FLAG_ACTIVITY_NEW_TASK,
                            )
                        }
                        startActivity(treeIntent)
                    }.isSuccess
                }
                if (!opened) {
                    opened = runCatching {
                        val rootUri = android.provider.DocumentsContract.buildRootUri(
                            "${packageName}.documents",
                            com.logosforgestudios.diamond.storage.DiamondStorageProvider.ROOT_ID,
                        )
                        val rootIntent = Intent(Intent.ACTION_VIEW, rootUri).apply {
                            addFlags(
                                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                                    Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                                    Intent.FLAG_ACTIVITY_NEW_TASK,
                            )
                        }
                        startActivity(rootIntent)
                    }.isSuccess
                }
                if (!opened) {
                    runOnUiThread {
                        android.widget.Toast.makeText(
                            this,
                            "Folder: ${targetDir.path}",
                            android.widget.Toast.LENGTH_LONG,
                        ).show()
                    }
                }
            }
            return
        }
        if (!lower.startsWith("https://") && !lower.startsWith("http://")) return
        runCatching {
            val intent = Intent(Intent.ACTION_VIEW, android.net.Uri.parse(rawUrl)).apply {
                addCategory(Intent.CATEGORY_BROWSABLE)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            startActivity(intent)
        }
    }

    private fun drainPendingClipboardWrites() {
        var latestText: String? = null
        var count = 0
        while (count < 8) {
            val text = HorizonNativeBridge.pollClipboardWrite() ?: break
            latestText = text
            count++
        }
        val toWrite = latestText ?: return
        if (prefsExecutor.isShutdown) return
        val cm = clipboardManagerRef ?: return
        runCatching {
            prefsExecutor.execute {
                runCatching {
                    cm.setPrimaryClip(ClipData.newPlainText("Diamond Launcher", toWrite))
                }
            }
        }
    }

    private fun syncAndroidClipboardToNative() {
        if (prefsExecutor.isShutdown) return
        val cm = clipboardManagerRef ?: return
        val appCtx = applicationContext
        runCatching {
            prefsExecutor.execute {
                runCatching {
                    if (!cm.hasPrimaryClip()) return@execute
                    val clip = cm.primaryClip ?: return@execute
                    if (clip.itemCount <= 0) return@execute
                    val item = clip.getItemAt(0) ?: return@execute
                    val text = item.text?.toString() ?: item.coerceToText(appCtx)?.toString() ?: return@execute
                    HorizonNativeBridge.syncClipboardRead(text)
                }
            }
        }
    }

    private fun drainPendingTtsRequests() {
        var processed = 0
        while (processed < 8) {
            val raw = HorizonNativeBridge.pollTtsRequest() ?: break
            processed++
            if (raw == "CLEAR") {
                pendingTtsUtterance = null
                runCatching { textToSpeech?.stop() }
                continue
            }
            val firstPipe = raw.indexOf('|')
            val secondPipe = if (firstPipe >= 0) raw.indexOf('|', firstPipe + 1) else -1
            if (firstPipe < 0 || secondPipe < 0) continue
            val interrupt = raw.substring(0, firstPipe) == "1"
            val volume = raw.substring(firstPipe + 1, secondPipe).toFloatOrNull()?.coerceIn(0f, 1f) ?: 1f
            val text = raw.substring(secondPipe + 1).trim()
            if (text.isEmpty()) continue
            speakWithAndroidTts(text, interrupt, volume)
        }
    }

    private fun speakWithAndroidTts(text: String, interrupt: Boolean, volume: Float) {
        if (textToSpeech == null) {
            pendingTtsUtterance = Triple(text, interrupt, volume)
            textToSpeech = TextToSpeech(applicationContext) { status ->
                mainHandler.post {
                    if (isFinishing || isDestroyed) return@post
                    if (status == TextToSpeech.SUCCESS) {
                        ttsReady = true
                        runCatching { textToSpeech?.language = Locale.getDefault() }
                        pendingTtsUtterance?.let { (msg, intr, vol) ->
                            pendingTtsUtterance = null
                            dispatchTtsSpeak(msg, intr, vol)
                        }
                    }
                }
            }
            return
        }
        if (!ttsReady) {
            pendingTtsUtterance = Triple(text, interrupt, volume)
            return
        }
        dispatchTtsSpeak(text, interrupt, volume)
    }

    private fun dispatchTtsSpeak(text: String, interrupt: Boolean, volume: Float) {
        val tts = textToSpeech ?: return
        val params = Bundle().apply {
            putFloat(TextToSpeech.Engine.KEY_PARAM_VOLUME, volume.coerceIn(0f, 1f))
        }
        val queueMode = if (interrupt) TextToSpeech.QUEUE_FLUSH else TextToSpeech.QUEUE_ADD
        runCatching {
            tts.speak(text, queueMode, params, "horizon_tts_${System.nanoTime()}")
        }
    }

    private fun ensureImeBridgeView() {
        if (imeBridgeView != null) return
        val bridge = ImeBridgeView(
            context = this,
            inputExecutor = inputDispatchExecutor,
            onSyncClipboard = { syncAndroidClipboardToNative() },
            onDismissRequested = { hideGameSoftKeyboard() },
        ).apply {
            layoutParams = FrameLayout.LayoutParams(2, 2, Gravity.TOP or Gravity.START)
            alpha = 0.01f
            isFocusable = false
            isFocusableInTouchMode = false
        }
        imeBridgeView = bridge
    }

    private fun applyImeInsetPermille(permille: Int) {
        val clamped = permille.coerceIn(0, 10000)
        if (clamped != lastAppliedImePermille) {
            lastAppliedImePermille = clamped
            HorizonNativeBridge.setImeInsetPermille(clamped)
        }
    }

    private fun updateTouchPopupForIme(
        imeActive: Boolean,
        providedInsets: WindowInsetsCompat? = null,
    ) {
        // Keep touch controls above the soft keyboard visible while clipping the popup window
        // cleanly at the top edge of the IME so the keyboard ALWAYS renders on top and receives taps.
        // Always derive IME insets exclusively from window.decorView (never from popupRoot, whose
        // bounds shrink when clipped and would otherwise report imeBottom=0 in a feedback loop).
        touchOverlay?.setImeActive(imeActive)
        if (activityResumed && !isFinishing && !isDestroyed && (touchPopup == null || touchPopup?.isShowing != true)) {
            ensureTouchControlsPopup()
        }
        val decor = window?.decorView
        val fullW = decor?.width ?: 0
        val fullH = decor?.height ?: 0
        val insets = providedInsets ?: decor?.let { ViewCompat.getRootWindowInsets(it) }
        val imeBottom = insets?.getInsets(WindowInsetsCompat.Type.ime())?.bottom ?: 0
        val imeActuallyVisible = imeActive && imeBottom > 0
        val imePermille = if (imeActuallyVisible && fullH > 0) {
            ((imeBottom.toLong() * 10000L) / fullH.toLong()).toInt().coerceIn(0, 10000)
        } else {
            0
        }
        applyImeInsetPermille(imePermille)
        val popup = touchPopup ?: return
        if (!popup.isShowing) return
        if (fullW <= 0 || fullH <= 0) return
        touchOverlay?.setFullScreenHeightPx(fullH)
        val minOverlayH = (80f * resources.displayMetrics.density).toInt().coerceAtLeast(1)
        val targetH = if (imeActuallyVisible && imeBottom < fullH - minOverlayH) (fullH - imeBottom) else fullH
        if (lastAppliedPopupWidth != fullW ||
            lastAppliedPopupHeight != targetH ||
            lastAppliedPopupClipping != imeActuallyVisible
        ) {
            lastAppliedPopupWidth = fullW
            lastAppliedPopupHeight = targetH
            lastAppliedPopupClipping = imeActuallyVisible
            runCatching {
                popup.isClippingEnabled = imeActuallyVisible
                popup.update(0, 0, fullW, targetH)
            }
        }
    }

    fun showGameSoftKeyboard() {
        pendingImeHideRunnable?.let { mainHandler.removeCallbacks(it) }
        pendingImeHideRunnable = null
        syncAndroidClipboardToNative()
        imeWasVisibleSinceRequest = false
        ensureImeBridgeView()
        imeBridgeView?.resetComposingState()
        touchOverlay?.setImeActive(true)
        val bridge = imeBridgeView ?: return
        bridge.visibility = View.VISIBLE
        bridge.isFocusable = true
        bridge.isFocusableInTouchMode = true
        val decorGroup = (findViewById<ViewGroup>(android.R.id.content) ?: window?.decorView as? ViewGroup)
        if (decorGroup != null && bridge.parent !== decorGroup) {
            (bridge.parent as? ViewGroup)?.removeView(bridge)
            decorGroup.addView(bridge, FrameLayout.LayoutParams(1, 1, Gravity.TOP or Gravity.START))
        }
        bridge.requestFocus()
        bridge.post {
            bridge.isFocusable = true
            bridge.isFocusableInTouchMode = true
            if (!bridge.hasFocus()) {
                bridge.requestFocus()
            }
            val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
            imm?.restartInput(bridge)
            runCatching {
                WindowInsetsControllerCompat(window, bridge).show(WindowInsetsCompat.Type.ime())
            }
            @Suppress("DEPRECATION")
            imm?.showSoftInput(bridge, InputMethodManager.SHOW_IMPLICIT)
        }
    }

    fun toggleGameSoftKeyboard() {
        if (manualImeOpen || lastImeWanted || isKeyboardOpen()) {
            imeDismissCooldownUntilMs = SystemClock.uptimeMillis() + 500L
            manualImeOpen = false
            lastImeWanted = false
            imeWasVisibleSinceRequest = false
            cachedNativeImeWanted = false
            postNativeDismissIme()
            hideGameSoftKeyboard()
        } else {
            imeDismissCooldownUntilMs = 0L
            manualImeOpen = true
            lastImeWanted = true
            showGameSoftKeyboard()
        }
    }

    fun hideGameSoftKeyboard() {
        pendingImeHideRunnable?.let { mainHandler.removeCallbacks(it) }
        pendingImeHideRunnable = null
        manualImeOpen = false
        lastImeWanted = false
        imeWasVisibleSinceRequest = false
        imeBridgeView?.resetComposingState()
        val bridge = imeBridgeView
        if (bridge != null) {
            runCatching {
                WindowInsetsControllerCompat(window, bridge).hide(WindowInsetsCompat.Type.ime())
            }
            val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
            imm?.hideSoftInputFromWindow(bridge.windowToken, 0)
            bridge.clearFocus()
            bridge.isFocusable = false
            bridge.isFocusableInTouchMode = false
        }
        if (activityResumed && !isFinishing && !isDestroyed) {
            ensureTouchControlsPopup()
            updateTouchPopupForIme(false)
        } else {
            applyImeInsetPermille(0)
        }
        enableImmersiveFullscreen()
    }

    private fun ensureTouchControlsPopup(retryCount: Int = 0) {
        if (!activityResumed || isFinishing || isDestroyed) return
        val decor = window?.decorView ?: return
        if (decor.windowToken == null) {
            if (retryCount < 20) {
                decor.postDelayed({ ensureTouchControlsPopup(retryCount + 1) }, 50L)
            }
            return
        }
        ensureImeBridgeView()
        val existingPopup = touchPopup
        val existingOverlay = touchOverlay
        if (existingPopup != null && existingPopup.isShowing && existingOverlay != null) {
            val wanted = HorizonNativeBridge.isImeWanted() && SystemClock.uptimeMillis() >= imeDismissCooldownUntilMs
            existingOverlay.setImeActive(wanted)
            existingOverlay.visibility = View.VISIBLE
            existingOverlay.invalidate()
            return
        }
        runCatching { existingPopup?.dismiss() }
        lastAppliedPopupWidth = -1
        lastAppliedPopupHeight = -1
        lastAppliedPopupClipping = null
        val globalSettings = TouchControlsManager.loadGlobalSettings(this)
        val activeLayout = TouchControlsManager.loadLayout(this, globalSettings.activeLayoutName)
        val overlay = TouchControlsOverlay(
            context = this,
            layout = activeLayout,
            globalSettings = globalSettings,
            onRequestKeyboard = {
                mainHandler.postDelayed({
                    imeDismissCooldownUntilMs = 0L
                    manualImeOpen = true
                    lastImeWanted = true
                    showGameSoftKeyboard()
                }, 40L)
            },
            onToggleKeyboard = {
                mainHandler.post { toggleGameSoftKeyboard() }
            },
            onOpenQuickSettings = {
                mainHandler.post { showQuickSettingsDialog() }
            },
        )
        overlay.setSurfaceAnchorView(decor)
        overlay.setFabNormalizedPosition(savedFabNormX, savedFabNormY)
        overlay.syncNativePointerConfig()
        overlay.onVirtualMouseStateChanged = { enabled ->
            savedVirtualMouseEnabled = enabled
            topRightToastView?.showToast(
                if (enabled) "Mouse ON" else "Mouse OFF",
                if (enabled) "In-game mouse pointer active" else "In-game mouse pointer hidden",
                InputToastIcon.MOUSE,
                2000L,
            )
        }
        overlay.onHudHiddenStateChanged = { savedHudControlsHidden = it }
        overlay.onTouchWhileHardwareHidden = {
            setTouchControlsFadedByHardware(false)
        }
        overlay.onHardwareMouseEvent = { ev ->
            handleHardwareMouseEvent(ev)
        }
        overlay.onCapturedPointerEventCallback = { ev ->
            handleCapturedPointerEvent(ev)
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            overlay.setOnCapturedPointerListener { _, ev ->
                handleCapturedPointerEvent(ev)
            }
        }
        val hasHudToggle = activeLayout.buttons.any { btn ->
            btn.normalizedSlots().any { it.value.equals("toggle_hud_controls", ignoreCase = true) }
        }
        if (savedHudControlsHidden && hasHudToggle) {
            overlay.setHudInvisibleActive(true)
        } else {
            savedHudControlsHidden = false
            overlay.resetHudControlsVisibility()
        }
        if (savedVirtualMouseEnabled) {
            overlay.setVirtualMouseActive(true)
        }
        val wantedNow = HorizonNativeBridge.isImeWanted() && SystemClock.uptimeMillis() >= imeDismissCooldownUntilMs
        overlay.setImeActive(wantedNow)
        touchOverlay = overlay

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            decor.isContextClickable = true
            decor.setOnContextClickListener { true }
        }
        val root = FrameLayout(this).also { container ->
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                container.isContextClickable = true
                container.setOnContextClickListener { true }
            }
            container.setOnGenericMotionListener { _, ev ->
                gamepadProcessor?.handleMotionEvent(ev) == true || handleHardwareMouseEvent(ev)
            }
            container.setOnHoverListener { _, ev ->
                handleHardwareMouseEvent(ev)
            }
            popupRoot = container
        }
        val virtualCursorView = ImageView(this).apply {
            isClickable = false
            isFocusable = false
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            scaleType = ImageView.ScaleType.CENTER
            visibility = View.GONE
            setLayerType(View.LAYER_TYPE_HARDWARE, null)
        }
        // Add virtualCursorView BEFORE touchOverlay so the cursor lives inside the game viewport
        // and never floats over touch controls.
        root.addView(
            virtualCursorView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP or Gravity.START,
            ),
        )
        root.addView(
            overlay,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            ),
        )
        overlay.attachVirtualCursorView(virtualCursorView)
        val decorGroup = decor as? ViewGroup
        imeBridgeView?.let { bridge ->
            if (decorGroup != null && bridge.parent !== decorGroup) {
                (bridge.parent as? ViewGroup)?.removeView(bridge)
                decorGroup.addView(
                    bridge,
                    FrameLayout.LayoutParams(2, 2, Gravity.TOP or Gravity.START),
                )
            }
        }

        val popup = PopupWindow(
            root,
            ViewGroup.LayoutParams.MATCH_PARENT,
            ViewGroup.LayoutParams.MATCH_PARENT,
            false,
        ).apply {
            isFocusable = false
            isTouchable = true
            isOutsideTouchable = false
            isClippingEnabled = false
            inputMethodMode = PopupWindow.INPUT_METHOD_NEEDED
            softInputMode = WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING
            elevation = 0f
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                isTouchModal = false
            }
        }
        if (!activityResumed || isFinishing || isDestroyed || window?.decorView?.windowToken == null) {
            touchOverlay = null
            popupRoot = null
            return
        }
        val shown = runCatching {
            popup.showAtLocation(decor, Gravity.TOP or Gravity.START, 0, 0)
        }.isSuccess
        if (shown) {
            touchPopup = popup
            decor.post {
                if (touchPopup === popup && popup.isShowing) {
                    applyPopupCutoutLayout(root)
                }
            }
            updateTouchPopupForIme(wantedNow)
            applyWindowAspectAndStretch()
        } else {
            touchOverlay = null
            popupRoot = null
        }
    }

    private fun postNativeKey(key: String, pressed: Boolean) {
        HorizonNativeBridge.sendKey(key, pressed)
    }

    private fun postNativeKeyTap(key: String) {
        HorizonNativeBridge.sendKey(key, true)
        HorizonNativeBridge.sendKey(key, false)
    }

    private fun postNativeTextCommit(text: String) {
        if (text.isEmpty()) return
        HorizonNativeBridge.sendTextCommit(text)
    }

    private fun postNativeDismissIme() {
        HorizonNativeBridge.dismissIme()
    }

    private fun postNativeMouseButton(button: Int, pressed: Boolean) {
        HorizonNativeBridge.sendMouseButton(button, pressed)
    }

    private fun postNativeCursorDelta(dx: Float, dy: Float) {
        HorizonNativeBridge.sendCursorDelta(dx, dy)
    }

    private fun postNativeCursorPos(x: Float, y: Float) {
        HorizonNativeBridge.sendCursorPos(x, y)
    }

    private fun postNativeScroll(dx: Float, dy: Float) {
        HorizonNativeBridge.sendScroll(dx, dy)
    }

    private fun syncPointerSettingsToNative() {
        val g = TouchControlsManager.loadGlobalSettings(this)
        val styleId = when (g.pointerStyle.lowercase()) {
            "classic_arrow" -> 1
            "minecraft_cross" -> 2
            "dot_ring" -> 3
            else -> 0
        }
        val colorRgb = runCatching {
            android.graphics.Color.parseColor(g.pointerColorHex)
        }.getOrDefault(android.graphics.Color.WHITE) and 0x00FFFFFF
        HorizonNativeBridge.setPointerConfig(
            styleId = styleId,
            sizePercent = g.pointerSizePercent,
            opacityPercent = g.pointerOpacityPercent,
            colorRgb = colorRgb,
        )
    }

    private fun setupHardwareInputSupport() {
        cachedGamepadSettings = GamepadConfigStore.loadSettings(this)
        syncPointerSettingsToNative()
        val processor = GamepadInputProcessor(
            context = this,
            getScreenSize = {
                val dv = window?.decorView
                (dv?.width?.toFloat() ?: 1280f) to (dv?.height?.toFloat() ?: 720f)
            },
            postKey = { k, pressed -> postNativeKey(k, pressed) },
            postMouseButton = { b, pressed -> postNativeMouseButton(b, pressed) },
            postCursorDelta = { dx, dy -> postNativeCursorDelta(dx, dy) },
            postCursorPos = { x, y -> postNativeCursorPos(x, y) },
            postScroll = { dx, dy -> postNativeScroll(dx, dy) },
            onGamepadActivity = { gp ->
                val cfg = cachedGamepadSettings
                if (cfg.autoHideTouchControls) {
                    setTouchControlsFadedByHardware(true)
                }
                controllerHudTipsView?.updateState(
                    newSettings = cfg,
                    detectedFamily = gp?.family,
                    cursorCaptured = HorizonNativeBridge.isCursorCaptured(),
                    shouldShow = gp != null,
                )
            },
            onRequestPauseMenu = { postNativeKeyTap("escape") },
        )
        gamepadProcessor = processor

        val detector = HardwareInputDetector(this) { ev ->
            mainHandler.post {
                val st = hardwareInputDetector?.state?.value ?: ConnectedHardwareState()
                applyHardwareState(st)
                when (ev) {
                    is HardwareConnectionEvent.KeyboardMouseConnected -> {
                        val icon = when {
                            ev.hasKeyboard && ev.hasMouse -> InputToastIcon.KEYBOARD_MOUSE
                            ev.hasKeyboard -> InputToastIcon.KEYBOARD
                            else -> InputToastIcon.MOUSE
                        }
                        topRightToastView?.showToast(ev.title, ev.subtitle, icon)
                        if (cachedGamepadSettings.autoHideTouchControls) {
                            setTouchControlsFadedByHardware(true)
                        }
                    }
                    is HardwareConnectionEvent.GamepadConnected -> {
                        topRightToastView?.showToast(
                            "Controller Connected",
                            "${ev.gamepad.name} (${ev.gamepad.family.displayName})",
                            InputToastIcon.GAMEPAD,
                        )
                        if (cachedGamepadSettings.autoHideTouchControls) {
                            setTouchControlsFadedByHardware(true)
                        }
                    }
                    is HardwareConnectionEvent.DeviceDisconnected -> {
                        topRightToastView?.showToast(ev.label, "", InputToastIcon.DISCONNECTED, 2400L)
                        if (!st.hasKeyboardOrMouse && !st.hasGamepad) {
                            setTouchControlsFadedByHardware(false)
                        }
                    }
                }
            }
        }
        hardwareInputDetector = detector
        detector.start()
        applyHardwareState(detector.state.value)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            window?.decorView?.setOnCapturedPointerListener { _, event ->
                handleCapturedPointerEvent(event)
            }
        }
    }

    private fun applyHardwareState(state: ConnectedHardwareState) {
        hardwareKeyboardConnected = state.hasKeyboard
        hardwareMouseConnected = state.hasMouse
        HorizonNativeBridge.setHardwareKeyboardConnected(state.hasKeyboard)
        HorizonNativeBridge.setHardwareMouseConnected(state.hasMouse)
        gamepadProcessor?.setActiveGamepad(state.primaryGamepad)
        val cfg = cachedGamepadSettings
        if ((state.hasKeyboardOrMouse || state.hasGamepad) && cfg.autoHideTouchControls) {
            setTouchControlsFadedByHardware(true)
        } else if (!state.hasKeyboardOrMouse && !state.hasGamepad) {
            setTouchControlsFadedByHardware(false)
        }
        controllerHudTipsView?.updateState(
            newSettings = cfg,
            detectedFamily = state.primaryGamepad?.family,
            cursorCaptured = HorizonNativeBridge.isCursorCaptured(),
            shouldShow = state.hasGamepad,
        )
    }

    private fun ensureHardwareInputOverlays() {
        val contentRoot = (findViewById<ViewGroup>(android.R.id.content) ?: window?.decorView as? ViewGroup) ?: return
        if (controllerHudTipsView == null) {
            val tips = ControllerHudTipsOverlay(this)
            contentRoot.addView(
                tips,
                FrameLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.MATCH_PARENT,
                ),
            )
            controllerHudTipsView = tips
        }
        if (topRightToastView == null) {
            val toast = TopRightInputToastView(this)
            val lp = FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP or Gravity.END,
            ).apply {
                topMargin = dp(14f)
                marginEnd = dp(14f)
            }
            contentRoot.addView(toast, lp)
            topRightToastView = toast
        }
        hardwareInputDetector?.state?.value?.let { applyHardwareState(it) }
    }

    private fun announceInitialConnectedHardware() {
        if (initialHardwareToastShown) return
        val st = hardwareInputDetector?.state?.value ?: return
        if (st.hasKeyboardOrMouse) {
            initialHardwareToastShown = true
            val icon = when {
                st.hasKeyboard && st.hasMouse -> InputToastIcon.KEYBOARD_MOUSE
                st.hasKeyboard -> InputToastIcon.KEYBOARD
                else -> InputToastIcon.MOUSE
            }
            topRightToastView?.showToast(
                "${st.keyboardMouseSummary()} Connected",
                st.keyboardMouseDeviceSubtitle(),
                icon,
            )
            if (cachedGamepadSettings.autoHideTouchControls) {
                setTouchControlsFadedByHardware(true)
            }
        } else if (st.hasGamepad) {
            initialHardwareToastShown = true
            val gp = st.primaryGamepad
            if (gp != null) {
                topRightToastView?.showToast(
                    "Controller Connected",
                    "${gp.name} (${gp.family.displayName})",
                    InputToastIcon.GAMEPAD,
                )
                if (cachedGamepadSettings.autoHideTouchControls) {
                    setTouchControlsFadedByHardware(true)
                }
            }
        }
    }

    private fun setTouchControlsFadedByHardware(fadeOut: Boolean) {
        val effectiveFade = fadeOut && cachedGamepadSettings.autoHideTouchControls
        val ov = touchOverlay ?: run {
            touchControlsFadedByHardware = effectiveFade
            return
        }
        if (touchControlsFadedByHardware == effectiveFade && ov.visibility == View.VISIBLE) {
            return
        }
        touchControlsFadedByHardware = effectiveFade
        ov.visibility = View.VISIBLE
        ov.alpha = 1f
        ov.setHardwareControlsHidden(effectiveFade)
    }

    private fun syncPointerCaptureAndControllerHud(capturedNow: Boolean) {
        val st = hardwareInputDetector?.state?.value
        if (st != null) {
            controllerHudTipsView?.updateState(
                newSettings = cachedGamepadSettings,
                detectedFamily = st.primaryGamepad?.family,
                cursorCaptured = capturedNow,
                shouldShow = st.hasGamepad,
            )
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && hardwareMouseConnected) {
            val dv = window?.decorView
            if (dv != null && hasWindowFocus()) {
                if (capturedNow) {
                    if (!dv.hasPointerCapture()) {
                        if (imeBridgeView?.hasFocus() == true) {
                            imeBridgeView?.clearFocus()
                        }
                        dv.isFocusable = true
                        dv.isFocusableInTouchMode = true
                        if (!dv.hasFocus()) {
                            dv.requestFocus()
                        }
                        runCatching { dv.requestPointerCapture() }
                    }
                } else {
                    if (dv.hasPointerCapture()) {
                        runCatching { dv.releasePointerCapture() }
                    }
                    lastUncapturedMouseX = Float.NaN
                    lastUncapturedMouseY = Float.NaN
                }
            }
        }
        lastCapturedForPointer = capturedNow
    }

    private fun handleCapturedPointerEvent(event: MotionEvent): Boolean {
        if (!hardwareMouseConnected) {
            hardwareMouseConnected = true
            HorizonNativeBridge.setHardwareMouseConnected(true)
        }
        if (cachedGamepadSettings.autoHideTouchControls) {
            setTouchControlsFadedByHardware(true)
        }
        when (event.actionMasked) {
            MotionEvent.ACTION_MOVE, MotionEvent.ACTION_HOVER_MOVE -> {
                var dx = 0f
                var dy = 0f
                val hist = event.historySize
                for (i in 0 until hist) {
                    val hrx = event.getHistoricalAxisValue(MotionEvent.AXIS_RELATIVE_X, i)
                    val hry = event.getHistoricalAxisValue(MotionEvent.AXIS_RELATIVE_Y, i)
                    if (hrx != 0f || hry != 0f) {
                        dx += hrx
                        dy += hry
                    } else {
                        dx += event.getHistoricalX(i)
                        dy += event.getHistoricalY(i)
                    }
                }
                val rx = event.getAxisValue(MotionEvent.AXIS_RELATIVE_X)
                val ry = event.getAxisValue(MotionEvent.AXIS_RELATIVE_Y)
                if (rx != 0f || ry != 0f) {
                    dx += rx
                    dy += ry
                } else {
                    dx += event.x
                    dy += event.y
                }
                if (dx != 0f || dy != 0f) {
                    if (HorizonNativeBridge.isCursorCaptured()) {
                        postNativeCursorDelta(dx, dy)
                    } else {
                        // Hardware mouse is hardlocked in center; drive the in-game virtual cursor directly!
                        touchOverlay?.moveVirtualCursorByHardware(dx, dy)
                    }
                }
                syncMouseButtonChanges(event.buttonState)
                return true
            }
            MotionEvent.ACTION_BUTTON_PRESS,
            MotionEvent.ACTION_BUTTON_RELEASE,
            -> {
                val pressed = event.actionMasked == MotionEvent.ACTION_BUTTON_PRESS
                val mask = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M && event.actionButton != 0) {
                    if (pressed) {
                        event.buttonState or event.actionButton
                    } else {
                        event.buttonState and event.actionButton.inv()
                    }
                } else {
                    event.buttonState
                }
                syncMouseButtonChanges(mask)
                return true
            }
            MotionEvent.ACTION_DOWN,
            MotionEvent.ACTION_UP,
            -> {
                syncMouseButtonChanges(event.buttonState)
                return true
            }
            MotionEvent.ACTION_CANCEL -> {
                syncMouseButtonChanges(0)
                return true
            }
            MotionEvent.ACTION_SCROLL -> {
                val vScroll = event.getAxisValue(MotionEvent.AXIS_VSCROLL)
                val hScroll = event.getAxisValue(MotionEvent.AXIS_HSCROLL)
                if (vScroll != 0f || hScroll != 0f) {
                    postNativeScroll(hScroll, vScroll)
                }
                return true
            }
        }
        return false
    }

    private fun syncMouseButtonChanges(buttonState: Int) {
        val changed = buttonState xor lastMouseButtonsMask
        if (changed == 0) return
        if ((changed and MotionEvent.BUTTON_PRIMARY) != 0) {
            postNativeMouseButton(0, (buttonState and MotionEvent.BUTTON_PRIMARY) != 0)
        }
        if ((changed and MotionEvent.BUTTON_SECONDARY) != 0) {
            lastHardwareRightClickUptimeMs = SystemClock.uptimeMillis()
            val down = (buttonState and MotionEvent.BUTTON_SECONDARY) != 0
            if (down) {
                mouseRightClickFromBackKeyDown = false
            }
            postNativeMouseButton(1, down)
        }
        if ((changed and MotionEvent.BUTTON_TERTIARY) != 0) {
            postNativeMouseButton(2, (buttonState and MotionEvent.BUTTON_TERTIARY) != 0)
        }
        if ((changed and MotionEvent.BUTTON_BACK) != 0) {
            postNativeMouseButton(3, (buttonState and MotionEvent.BUTTON_BACK) != 0)
        }
        if ((changed and MotionEvent.BUTTON_FORWARD) != 0) {
            postNativeMouseButton(4, (buttonState and MotionEvent.BUTTON_FORWARD) != 0)
        }
        lastMouseButtonsMask = buttonState
    }

    private fun isMouseRightClickBackKey(event: KeyEvent): Boolean {
        if (event.keyCode != KeyEvent.KEYCODE_BACK) return false
        if (event.scanCode == 273) return true // Linux BTN_RIGHT (0x111)
        val src = event.source
        if ((src and InputDevice.SOURCE_MOUSE) == InputDevice.SOURCE_MOUSE ||
            (src and InputDevice.SOURCE_MOUSE_RELATIVE) == InputDevice.SOURCE_MOUSE_RELATIVE
        ) {
            return true
        }
        val dev = event.device
        if (dev != null && !dev.isVirtual && event.scanCode != 158) {
            val devSrc = dev.sources
            val isMouseDev = (devSrc and InputDevice.SOURCE_MOUSE) == InputDevice.SOURCE_MOUSE ||
                (devSrc and InputDevice.SOURCE_MOUSE_RELATIVE) == InputDevice.SOURCE_MOUSE_RELATIVE
            val isTouchDev = (devSrc and InputDevice.SOURCE_TOUCHSCREEN) == InputDevice.SOURCE_TOUCHSCREEN
            if (isMouseDev && !isTouchDev) {
                return true
            }
        }
        return false
    }

    override fun dispatchGenericMotionEvent(event: MotionEvent): Boolean {
        if (gamepadProcessor?.handleMotionEvent(event) == true) {
            return true
        }
        if (handleHardwareMouseEvent(event)) {
            return true
        }
        return super.dispatchGenericMotionEvent(event)
    }

    private fun handleHardwareMouseEvent(event: MotionEvent): Boolean {
        val src = event.source
        val isMouse = (src and InputDevice.SOURCE_MOUSE) == InputDevice.SOURCE_MOUSE ||
            (src and InputDevice.SOURCE_MOUSE_RELATIVE) == InputDevice.SOURCE_MOUSE_RELATIVE ||
            (event.pointerCount > 0 && event.getToolType(event.actionIndex) == MotionEvent.TOOL_TYPE_MOUSE)
        if (!isMouse) return false
        if (!hardwareMouseConnected) {
            hardwareMouseConnected = true
            HorizonNativeBridge.setHardwareMouseConnected(true)
        }
        if (cachedGamepadSettings.autoHideTouchControls) {
            setTouchControlsFadedByHardware(true)
        }
        val capturedNow = HorizonNativeBridge.isCursorCaptured()
        when (event.actionMasked) {
            MotionEvent.ACTION_HOVER_ENTER, MotionEvent.ACTION_HOVER_EXIT -> {
                lastUncapturedMouseX = Float.NaN
                lastUncapturedMouseY = Float.NaN
                if (!capturedNow && event.actionMasked == MotionEvent.ACTION_HOVER_ENTER) {
                    val ov = touchOverlay
                    if (ov != null) {
                        ov.setCursorFromHardwarePos(event.x, event.y)
                    } else {
                        postNativeCursorPos(event.x, event.y)
                    }
                }
                return true
            }
            MotionEvent.ACTION_HOVER_MOVE, MotionEvent.ACTION_MOVE -> {
                if (capturedNow) {
                    val dv = window?.decorView
                    val hasCapture = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && dv != null) {
                        if (!dv.hasPointerCapture() && hasWindowFocus()) {
                            if (imeBridgeView?.hasFocus() == true) {
                                imeBridgeView?.clearFocus()
                            }
                            dv.isFocusable = true
                            dv.isFocusableInTouchMode = true
                            if (!dv.hasFocus()) dv.requestFocus()
                            runCatching { dv.requestPointerCapture() }
                        }
                        dv.hasPointerCapture()
                    } else {
                        false
                    }
                    if (!hasCapture) {
                        val x = event.rawX
                        val y = event.rawY
                        if (!lastUncapturedMouseX.isNaN() && !lastUncapturedMouseY.isNaN()) {
                            val dx = x - lastUncapturedMouseX
                            val dy = y - lastUncapturedMouseY
                            if (dx != 0f || dy != 0f) {
                                postNativeCursorDelta(dx, dy)
                            }
                        }
                        lastUncapturedMouseX = x
                        lastUncapturedMouseY = y
                    }
                } else {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                        val dv = window?.decorView
                        if (dv != null && dv.hasPointerCapture()) {
                            runCatching { dv.releasePointerCapture() }
                        }
                    }
                    lastUncapturedMouseX = Float.NaN
                    lastUncapturedMouseY = Float.NaN
                    val ov = touchOverlay
                    if (ov != null) {
                        ov.setCursorFromHardwarePos(event.x, event.y)
                    } else {
                        postNativeCursorPos(event.x, event.y)
                    }
                }
                syncMouseButtonChanges(event.buttonState)
                return true
            }
            MotionEvent.ACTION_DOWN -> {
                if (!capturedNow) {
                    val ov = touchOverlay
                    if (ov != null) {
                        ov.setCursorFromHardwarePos(event.x, event.y)
                    } else {
                        postNativeCursorPos(event.x, event.y)
                    }
                } else {
                    lastUncapturedMouseX = event.rawX
                    lastUncapturedMouseY = event.rawY
                }
                val mask = when {
                    event.buttonState != 0 -> event.buttonState
                    Build.VERSION.SDK_INT >= Build.VERSION_CODES.M && event.actionButton != 0 ->
                        lastMouseButtonsMask or event.actionButton
                    Build.VERSION.SDK_INT < Build.VERSION_CODES.M ->
                        lastMouseButtonsMask or MotionEvent.BUTTON_PRIMARY
                    else -> lastMouseButtonsMask
                }
                syncMouseButtonChanges(mask)
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                if (!capturedNow) {
                    val ov = touchOverlay
                    if (ov != null) {
                        ov.setCursorFromHardwarePos(event.x, event.y)
                    } else {
                        postNativeCursorPos(event.x, event.y)
                    }
                }
                syncMouseButtonChanges(if (event.actionMasked == MotionEvent.ACTION_CANCEL) 0 else event.buttonState)
                return true
            }
            MotionEvent.ACTION_BUTTON_PRESS, MotionEvent.ACTION_BUTTON_RELEASE -> {
                if (!capturedNow) {
                    val ov = touchOverlay
                    if (ov != null) {
                        ov.setCursorFromHardwarePos(event.x, event.y)
                    } else {
                        postNativeCursorPos(event.x, event.y)
                    }
                }
                val pressed = event.actionMasked == MotionEvent.ACTION_BUTTON_PRESS
                val mask = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M && event.actionButton != 0) {
                    if (pressed) {
                        event.buttonState or event.actionButton
                    } else {
                        event.buttonState and event.actionButton.inv()
                    }
                } else {
                    event.buttonState
                }
                syncMouseButtonChanges(mask)
                return true
            }
            MotionEvent.ACTION_SCROLL -> {
                val vScroll = event.getAxisValue(MotionEvent.AXIS_VSCROLL)
                val hScroll = event.getAxisValue(MotionEvent.AXIS_HSCROLL)
                if (vScroll != 0f || hScroll != 0f) {
                    postNativeScroll(hScroll, vScroll)
                }
                return true
            }
        }
        return false
    }

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        if (handleHardwareMouseEvent(event)) {
            return true
        }
        return super.dispatchTouchEvent(event)
    }

    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if (gamepadProcessor?.handleMotionEvent(event) == true) {
            return true
        }
        if (handleHardwareMouseEvent(event)) {
            return true
        }
        return super.onGenericMotionEvent(event)
    }

    private fun isKeyboardOpen(): Boolean {
        val rootInsets = window?.decorView?.rootWindowInsets
        val imeVisible = if (rootInsets != null) {
            WindowInsetsCompat.toWindowInsetsCompat(rootInsets, window.decorView).isVisible(WindowInsetsCompat.Type.ime())
        } else {
            false
        }
        return imeVisible || manualImeOpen || lastImeWanted || cachedNativeImeWanted
    }

    private fun handleBackNavigation(): Boolean {
        val now = System.currentTimeMillis()
        if (now - lastBackPressMs < 110L) {
            return true
        }
        lastBackPressMs = now

        if (quickSettingsDialog?.isShowing == true) {
            quickSettingsDialog?.dismiss()
            return true
        }
        if (manualImeOpen || lastImeWanted || imeWasVisibleSinceRequest || isKeyboardOpen()) {
            imeDismissCooldownUntilMs = SystemClock.uptimeMillis() + 500L
            manualImeOpen = false
            lastImeWanted = false
            imeWasVisibleSinceRequest = false
            cachedNativeImeWanted = false
            postNativeDismissIme()
            hideGameSoftKeyboard()
            return true
        }
        if (touchOverlay?.isHudInvisibleActive() == true) {
            touchOverlay?.resetHudControlsVisibility()
        }
        touchOverlay?.releaseAllActiveInputs()
        postNativeKeyTap("escape")
        touchOverlay?.postInvalidateDelayed(25L)
        return true
    }

    private fun mapAndroidKeyCodeToHorizonKey(keyCode: Int): String? {
        return when (keyCode) {
            in KeyEvent.KEYCODE_A..KeyEvent.KEYCODE_Z ->
                ('a' + (keyCode - KeyEvent.KEYCODE_A)).toString()
            in KeyEvent.KEYCODE_0..KeyEvent.KEYCODE_9 ->
                ('0' + (keyCode - KeyEvent.KEYCODE_0)).toString()
            in KeyEvent.KEYCODE_F1..KeyEvent.KEYCODE_F12 ->
                "f${1 + (keyCode - KeyEvent.KEYCODE_F1)}"
            KeyEvent.KEYCODE_SPACE -> "space"
            KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> "enter"
            KeyEvent.KEYCODE_DEL -> "backspace"
            KeyEvent.KEYCODE_FORWARD_DEL -> "delete"
            KeyEvent.KEYCODE_ESCAPE -> "escape"
            KeyEvent.KEYCODE_TAB -> "tab"
            KeyEvent.KEYCODE_SHIFT_LEFT -> "lshift"
            KeyEvent.KEYCODE_SHIFT_RIGHT -> "rshift"
            KeyEvent.KEYCODE_CTRL_LEFT -> "lctrl"
            KeyEvent.KEYCODE_CTRL_RIGHT -> "rctrl"
            KeyEvent.KEYCODE_ALT_LEFT -> "lalt"
            KeyEvent.KEYCODE_ALT_RIGHT -> "ralt"
            KeyEvent.KEYCODE_DPAD_UP -> "up"
            KeyEvent.KEYCODE_DPAD_DOWN -> "down"
            KeyEvent.KEYCODE_DPAD_LEFT -> "left"
            KeyEvent.KEYCODE_DPAD_RIGHT -> "right"
            KeyEvent.KEYCODE_DPAD_CENTER -> "enter"
            KeyEvent.KEYCODE_MOVE_HOME -> "home"
            KeyEvent.KEYCODE_MOVE_END -> "end"
            KeyEvent.KEYCODE_PAGE_UP -> "pageup"
            KeyEvent.KEYCODE_PAGE_DOWN -> "pagedown"
            KeyEvent.KEYCODE_INSERT -> "insert"
            KeyEvent.KEYCODE_MINUS -> "minus"
            KeyEvent.KEYCODE_EQUALS -> "equals"
            KeyEvent.KEYCODE_LEFT_BRACKET -> "lbracket"
            KeyEvent.KEYCODE_RIGHT_BRACKET -> "rbracket"
            KeyEvent.KEYCODE_BACKSLASH -> "backslash"
            KeyEvent.KEYCODE_SEMICOLON -> "semicolon"
            KeyEvent.KEYCODE_APOSTROPHE -> "apostrophe"
            KeyEvent.KEYCODE_GRAVE -> "grave"
            KeyEvent.KEYCODE_COMMA -> "comma"
            KeyEvent.KEYCODE_PERIOD -> "period"
            KeyEvent.KEYCODE_SLASH -> "slash"
            else -> null
        }
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        when (event.keyCode) {
            KeyEvent.KEYCODE_VOLUME_UP,
            KeyEvent.KEYCODE_VOLUME_DOWN,
            KeyEvent.KEYCODE_VOLUME_MUTE,
            KeyEvent.KEYCODE_POWER,
            KeyEvent.KEYCODE_HOME,
            KeyEvent.KEYCODE_APP_SWITCH,
            KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE,
            KeyEvent.KEYCODE_MEDIA_STOP,
            KeyEvent.KEYCODE_MEDIA_NEXT,
            KeyEvent.KEYCODE_MEDIA_PREVIOUS,
            KeyEvent.KEYCODE_MEDIA_REWIND,
            KeyEvent.KEYCODE_MEDIA_FAST_FORWARD,
            KeyEvent.KEYCODE_MEDIA_PLAY,
            KeyEvent.KEYCODE_MEDIA_PAUSE,
            KeyEvent.KEYCODE_MEDIA_CLOSE,
            KeyEvent.KEYCODE_MEDIA_EJECT,
            KeyEvent.KEYCODE_MEDIA_RECORD,
            KeyEvent.KEYCODE_HEADSETHOOK,
            KeyEvent.KEYCODE_CAMERA,
            KeyEvent.KEYCODE_ASSIST,
            KeyEvent.KEYCODE_VOICE_ASSIST,
            KeyEvent.KEYCODE_SYSRQ -> {
                return super.dispatchKeyEvent(event)
            }
            KeyEvent.KEYCODE_BACK -> {
                if (HardwareInputDetector.isGamepadKeyEvent(event) && gamepadProcessor?.handleKeyEvent(event) == true) {
                    return true
                }
                if (isMouseRightClickBackKey(event)) {
                    if (!hardwareMouseConnected) {
                        hardwareMouseConnected = true
                        HorizonNativeBridge.setHardwareMouseConnected(true)
                    }
                    lastHardwareRightClickUptimeMs = SystemClock.uptimeMillis()
                    if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) {
                        if ((lastMouseButtonsMask and MotionEvent.BUTTON_SECONDARY) == 0 && !mouseRightClickFromBackKeyDown) {
                            mouseRightClickFromBackKeyDown = true
                            postNativeMouseButton(1, true)
                        }
                    } else if (event.action == KeyEvent.ACTION_UP) {
                        if (mouseRightClickFromBackKeyDown) {
                            mouseRightClickFromBackKeyDown = false
                            if ((lastMouseButtonsMask and MotionEvent.BUTTON_SECONDARY) == 0) {
                                postNativeMouseButton(1, false)
                            }
                        }
                    }
                    return true
                }
                if (hardwareMouseConnected && (SystemClock.uptimeMillis() - lastHardwareRightClickUptimeMs) < 200L) {
                    return true
                }
                if (event.action == KeyEvent.ACTION_UP) {
                    handleBackNavigation()
                }
                return true
            }
            KeyEvent.KEYCODE_ESCAPE -> {
                if (HardwareInputDetector.isGamepadKeyEvent(event) && gamepadProcessor?.handleKeyEvent(event) == true) {
                    return true
                }
                val isDown = event.action == KeyEvent.ACTION_DOWN
                val isUp = event.action == KeyEvent.ACTION_UP
                if (quickSettingsDialog?.isShowing == true) {
                    if (isUp) quickSettingsDialog?.dismiss()
                    return true
                }
                val fromPhysicalKb = (event.source and InputDevice.SOURCE_KEYBOARD) == InputDevice.SOURCE_KEYBOARD &&
                    event.device?.isVirtual == false
                if (isDown && event.repeatCount == 0) {
                    if (fromPhysicalKb && !hardwareKeyboardConnected) {
                        hardwareKeyboardConnected = true
                        HorizonNativeBridge.setHardwareKeyboardConnected(true)
                    }
                    if (manualImeOpen || lastImeWanted || imeWasVisibleSinceRequest || imeBridgeView?.hasFocus() == true) {
                        imeDismissCooldownUntilMs = SystemClock.uptimeMillis() + 500L
                        manualImeOpen = false
                        lastImeWanted = false
                        imeWasVisibleSinceRequest = false
                        cachedNativeImeWanted = false
                        hideGameSoftKeyboard()
                    }
                    if (touchOverlay?.isHudInvisibleActive() == true) {
                        touchOverlay?.resetHudControlsVisibility()
                    }
                    touchOverlay?.releaseAllActiveInputs()
                    postNativeKey("escape", true)
                } else if (isUp) {
                    postNativeKey("escape", false)
                    touchOverlay?.postInvalidateDelayed(25L)
                }
                return true
            }
        }

        if (HardwareInputDetector.isGamepadKeyEvent(event)) {
            if (gamepadProcessor?.handleKeyEvent(event) == true) {
                return true
            }
        }

        val fromPhysicalKeyboard = (event.source and InputDevice.SOURCE_KEYBOARD) == InputDevice.SOURCE_KEYBOARD &&
            event.deviceId != android.view.KeyCharacterMap.VIRTUAL_KEYBOARD &&
            event.device?.isVirtual != true
        if (fromPhysicalKeyboard) {
            if (!hardwareKeyboardConnected) {
                hardwareKeyboardConnected = true
                HorizonNativeBridge.setHardwareKeyboardConnected(true)
            }
            setTouchControlsFadedByHardware(true)
        }
        val liveNativeImeWanted = runCatching { HorizonNativeBridge.isImeWanted() }.getOrDefault(cachedNativeImeWanted)
        cachedNativeImeWanted = liveNativeImeWanted
        val textInputActive = imeBridgeView?.hasFocus() == true || liveNativeImeWanted

        if (event.action == KeyEvent.ACTION_MULTIPLE) {
            val chars = event.characters
            if (textInputActive && !chars.isNullOrEmpty()) {
                if (imeBridgeView?.hasFocus() == true) {
                    imeBridgeView?.commitExternalText(chars)
                } else {
                    postNativeTextCommit(chars)
                }
                return true
            }
        }

        val isDown = event.action == KeyEvent.ACTION_DOWN
        val isUp = event.action == KeyEvent.ACTION_UP
        if (isDown || isUp) {
            if (textInputActive) {
                if (isDown && event.isCtrlPressed) {
                    when (event.keyCode) {
                        KeyEvent.KEYCODE_C -> {
                            HorizonNativeBridge.imeContextMenuAction(android.R.id.copy)
                            return true
                        }
                        KeyEvent.KEYCODE_X -> {
                            HorizonNativeBridge.imeContextMenuAction(android.R.id.cut)
                            return true
                        }
                        KeyEvent.KEYCODE_V -> {
                            syncAndroidClipboardToNative()
                            HorizonNativeBridge.imeContextMenuAction(android.R.id.paste)
                            return true
                        }
                        KeyEvent.KEYCODE_A -> {
                            HorizonNativeBridge.imeContextMenuAction(android.R.id.selectAll)
                            return true
                        }
                    }
                }
                if (!fromPhysicalKeyboard && imeBridgeView?.hasFocus() == true) {
                    // Let the active IME InputConnection handle soft-keyboard keys (including spacebar & autocorrect)
                    return super.dispatchKeyEvent(event)
                }
                val unicode = event.unicodeChar
                if (unicode > 0 && !Character.isISOControl(unicode) && !event.isCtrlPressed && !event.isAltPressed) {
                    if (isDown) {
                        val txt = String(Character.toChars(unicode))
                        if (imeBridgeView?.hasFocus() == true) {
                            imeBridgeView?.commitExternalText(txt)
                        } else {
                            postNativeTextCommit(txt)
                        }
                    }
                    return true
                }
            }
            val mappedKey = mapAndroidKeyCodeToHorizonKey(event.keyCode) ?: when (event.scanCode) {
                42 -> "lshift"
                54 -> "rshift"
                29 -> "lctrl"
                97 -> "rctrl"
                else -> null
            }
            if (mappedKey != null) {
                if (isDown && event.repeatCount > 0 &&
                    mappedKey != "backspace" &&
                    mappedKey != "delete" &&
                    mappedKey != "left" &&
                    mappedKey != "right" &&
                    mappedKey != "up" &&
                    mappedKey != "down"
                ) {
                    return true
                }
                postNativeKey(mappedKey, isDown)
            }
        }
        return true
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK || keyCode == KeyEvent.KEYCODE_ESCAPE) {
            return true
        }
        val mappedKey = mapAndroidKeyCodeToHorizonKey(keyCode)
        if (mappedKey != null) {
            if (event == null || event.repeatCount == 0 ||
                mappedKey == "backspace" ||
                mappedKey == "delete" ||
                mappedKey == "left" ||
                mappedKey == "right" ||
                mappedKey == "up" ||
                mappedKey == "down"
            ) {
                postNativeKey(mappedKey, true)
            }
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    override fun onKeyUp(keyCode: Int, event: KeyEvent?): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            if ((event != null && isMouseRightClickBackKey(event)) ||
                (hardwareMouseConnected && (SystemClock.uptimeMillis() - lastHardwareRightClickUptimeMs) < 200L)
            ) {
                return true
            }
            handleBackNavigation()
            return true
        }
        if (keyCode == KeyEvent.KEYCODE_ESCAPE) {
            handleBackNavigation()
            return true
        }
        val mappedKey = mapAndroidKeyCodeToHorizonKey(keyCode)
        if (mappedKey != null) {
            postNativeKey(mappedKey, false)
            return true
        }
        return super.onKeyUp(keyCode, event)
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (hardwareMouseConnected && (SystemClock.uptimeMillis() - lastHardwareRightClickUptimeMs) < 200L) {
            return
        }
        handleBackNavigation()
    }

    private fun requestGameAudioFocus(audioAttributes: AudioAttributes): Boolean {
        val am = (audioManagerRef ?: (getSystemService(Context.AUDIO_SERVICE) as? AudioManager))
            ?.also { audioManagerRef = it } ?: return true
        return runCatching {
            val res = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                val req = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(audioAttributes)
                    .setAcceptsDelayedFocusGain(true)
                    .setOnAudioFocusChangeListener(audioFocusChangeListener)
                    .build()
                audioFocusRequest = req
                am.requestAudioFocus(req)
            } else {
                @Suppress("DEPRECATION")
                am.requestAudioFocus(
                    audioFocusChangeListener,
                    AudioManager.STREAM_MUSIC,
                    AudioManager.AUDIOFOCUS_GAIN,
                )
            }
            res == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
        }.getOrDefault(true)
    }

    private fun abandonGameAudioFocus() {
        val am = audioManagerRef ?: return
        runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                audioFocusRequest?.let { req ->
                    am.abandonAudioFocusRequest(req)
                }
                audioFocusRequest = null
            } else {
                @Suppress("DEPRECATION")
                am.abandonAudioFocus(audioFocusChangeListener)
            }
        }
        audioFocusPaused = false
    }

    private fun startAudioThread() {
        if (isFinishing || isDestroyed) return
        val gen = audioGeneration.incrementAndGet()
        if (audioLifecycleExecutor.isShutdown) return
        runCatching {
            audioLifecycleExecutor.execute {
                if (audioGeneration.get() != gen || isFinishing || isDestroyed) return@execute
                stopAudioThreadInternal()
                if (audioGeneration.get() != gen || isFinishing || isDestroyed) return@execute
                audioRunning = true
                audioThread = Thread {
                    var track: AudioTrack? = null
                    try {
                        Process.setThreadPriority(Process.THREAD_PRIORITY_AUDIO)
                        val audioAttributes = AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_GAME)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                            .build()
                        val audioFormat = AudioFormat.Builder()
                            .setSampleRate(48000)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                            .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                            .build()
                        val minBuf = AudioTrack.getMinBufferSize(
                            48000,
                            AudioFormat.CHANNEL_OUT_STEREO,
                            AudioFormat.ENCODING_PCM_FLOAT,
                        )
                        val bufSize = (if (minBuf > 0) minBuf else 960 * 4 * 4).coerceAtLeast(960 * 4 * 4)
                        fun buildTrack(lowLatency: Boolean): AudioTrack {
                            val builder = AudioTrack.Builder()
                                .setAudioAttributes(audioAttributes)
                                .setAudioFormat(audioFormat)
                                .setBufferSizeInBytes(bufSize)
                                .setTransferMode(AudioTrack.MODE_STREAM)
                            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && lowLatency) {
                                builder.setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY)
                            }
                            return builder.build()
                        }
                        val currentTrack = runCatching { buildTrack(lowLatency = true) }
                            .getOrElse { buildTrack(lowLatency = false) }
                        track = currentTrack
                        if (currentTrack.state != AudioTrack.STATE_INITIALIZED) {
                            return@Thread
                        }
                        if (!audioRunning || audioGeneration.get() != gen || isFinishing || isDestroyed) {
                            return@Thread
                        }
                        val focusGranted = requestGameAudioFocus(audioAttributes)
                        synchronized(audioTrackLock) {
                            if (!audioRunning || audioGeneration.get() != gen || isFinishing || isDestroyed) {
                                return@Thread
                            }
                            audioFocusPaused = !focusGranted
                            activeAudioTrack = currentTrack
                            if (!audioFocusPaused) {
                                runCatching { currentTrack.play() }
                            }
                        }
                        val buffer = FloatArray(960)
                        while (audioRunning && audioGeneration.get() == gen && !isFinishing && !isDestroyed && !Thread.currentThread().isInterrupted) {
                            if (audioFocusPaused) {
                                try {
                                    Thread.sleep(25L)
                                } catch (_: InterruptedException) {
                                    break
                                }
                                continue
                            }
                            HorizonNativeBridge.mixAudio(buffer, 2, 48000)
                            if (!audioRunning || audioGeneration.get() != gen || isFinishing || isDestroyed) break
                            if (audioFocusPaused) continue
                            var offset = 0
                            while (offset < buffer.size && audioRunning && audioGeneration.get() == gen && !audioFocusPaused && !isFinishing && !isDestroyed && !Thread.currentThread().isInterrupted) {
                                val written = synchronized(audioTrackLock) {
                                    if (activeAudioTrack !== currentTrack) -1
                                    else currentTrack.write(buffer, offset, buffer.size - offset, AudioTrack.WRITE_NON_BLOCKING)
                                }
                                if (written < 0) {
                                    offset = -1
                                    break
                                }
                                if (written == 0) {
                                    try {
                                        Thread.sleep(4L)
                                    } catch (_: InterruptedException) {
                                        offset = -1
                                        break
                                    }
                                } else {
                                    offset += written
                                }
                            }
                            if (offset < 0) break
                        }
                    } catch (_: Throwable) {
                    } finally {
                        synchronized(audioTrackLock) {
                            if (activeAudioTrack === track) {
                                activeAudioTrack = null
                            }
                            val t = track
                            if (t != null) {
                                runCatching { t.pause() }
                                runCatching { t.flush() }
                                runCatching { t.stop() }
                                runCatching { t.release() }
                            }
                        }
                    }
                }.apply {
                    isDaemon = true
                    name = "HorizonAudioDaemon"
                    start()
                }
            }
        }
    }

    private fun stopAudioThread() {
        val gen = audioGeneration.incrementAndGet()
        audioRunning = false
        if (audioLifecycleExecutor.isShutdown) return
        runCatching {
            audioLifecycleExecutor.execute {
                if (audioGeneration.get() != gen) return@execute
                stopAudioThreadInternal()
            }
        }
    }

    private fun stopAudioThreadInternal() {
        audioRunning = false
        abandonGameAudioFocus()
        synchronized(audioTrackLock) {
            val track = activeAudioTrack
            activeAudioTrack = null
            if (track != null) {
                runCatching { track.pause() }
                runCatching { track.flush() }
            }
        }
        val thread = audioThread
        audioThread = null
        if (thread != null && thread !== Thread.currentThread()) {
            try {
                thread.interrupt()
            } catch (_: Throwable) {
            }
            try {
                thread.join(600L)
            } catch (_: Throwable) {
            }
        }
    }


    private fun applyHighestRefreshRate() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            runCatching {
                val currentDisplay = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    display
                } else {
                    @Suppress("DEPRECATION")
                    windowManager.defaultDisplay
                }
                val curMode = currentDisplay?.mode
                val bestMode = currentDisplay?.supportedModes
                    ?.filter { curMode == null || (it.physicalWidth == curMode.physicalWidth && it.physicalHeight == curMode.physicalHeight) }
                    ?.maxByOrNull { it.refreshRate }
                if (bestMode != null) {
                    val lp = window.attributes
                    if (lp.preferredDisplayModeId != bestMode.modeId) {
                        lp.preferredDisplayModeId = bestMode.modeId
                        window.attributes = lp
                    }
                }
            }
        }
    }

    override fun onResume() {
        syncAndroidDnsServersToNative()
        super.onResume()
        activityResumed = true
        syncAndroidClipboardToNative()
        cachedGamepadSettings = GamepadConfigStore.loadSettings(this)
        syncPointerSettingsToNative()
        hardwareInputDetector?.start()
        hardwareInputDetector?.state?.value?.let { applyHardwareState(it) }
        gamepadProcessor?.reloadConfig()
        gamepadProcessor?.start()
        startAudioThread()
        enableImmersiveFullscreen()
        window.decorView.post {
            ensureImeBridgeView()
            val hadExistingPopup = touchPopup?.isShowing == true && touchOverlay != null
            ensureTouchControlsPopup()
            if (hadExistingPopup) {
                val g = TouchControlsManager.loadGlobalSettings(this)
                val l = TouchControlsManager.loadLayout(this, g.activeLayoutName)
                touchOverlay?.reloadConfig(l, g)
            }
            if (!lastImeWanted && !manualImeOpen) {
                touchOverlay?.visibility = View.VISIBLE
            }
            applyWindowAspectAndStretch()
        }
        mainHandler.removeCallbacks(imePollRunnable)
        mainHandler.postDelayed(imePollRunnable, 30L)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        enableImmersiveFullscreen()
        window.decorView.post {
            touchOverlay?.setSurfaceAnchorView(window.decorView)
            applyWindowAspectAndStretch()
            touchOverlay?.invalidate()
        }
    }

    override fun onPause() {
        activityResumed = false
        touchOverlay?.let { ov ->
            val (fx, fy) = ov.getFabNormalizedPosition()
            savedFabNormX = fx
            savedFabNormY = fy
            ov.releaseAllActiveInputs(releaseToggles = true)
        }
        runCatching { touchPopup?.dismiss() }
        touchPopup = null
        touchOverlay = null
        popupRoot = null
        gamepadProcessor?.stop()
        hardwareInputDetector?.stop()
        stopAudioThread()
        pendingImeHideRunnable?.let { mainHandler.removeCallbacks(it) }
        pendingImeHideRunnable = null
        lastAppliedPopupWidth = -1
        lastAppliedPopupHeight = -1
        lastAppliedPopupClipping = null
        applyImeInsetPermille(0)
        mainHandler.removeCallbacks(imePollRunnable)
        flushQuickPrefsNow()
        runCatching { quickSettingsDialog?.dismiss() }
        quickSettingsDialog = null
        runCatching { controlEditorDialog?.dismiss() }
        controlEditorDialog = null
        super.onPause()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            enableImmersiveFullscreen()
            window.decorView.post {
                ensureImeBridgeView()
                ensureTouchControlsPopup()
                applyWindowAspectAndStretch()
                syncAndroidClipboardToNative()
            }
        } else {
            gamepadProcessor?.releaseAll()
            touchOverlay?.releaseAllActiveInputs()
        }
    }

    override fun onStop() {
        runCatching { quickSettingsDialog?.dismiss() }
        quickSettingsDialog = null
        runCatching { controlEditorDialog?.dismiss() }
        controlEditorDialog = null
        if (isFinishing) {
            mainHandler.removeCallbacks(imePollRunnable)
            stopAudioThread()
            runCatching { touchPopup?.dismiss() }
            touchPopup = null
            touchOverlay = null
            CrashDetector.markGameSessionCleanExit(this)
        }
        super.onStop()
    }

    override fun onDestroy() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            backCallback?.let { cb ->
                runCatching { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(cb) }
            }
            backCallback = null
        }
        gamepadProcessor?.stop()
        hardwareInputDetector?.stop()
        HorizonNativeBridge.setHardwareKeyboardConnected(false)
        HorizonNativeBridge.setHardwareMouseConnected(false)
        stopAudioThread()
        runCatching { audioLifecycleExecutor.shutdown() }
        runCatching {
            textToSpeech?.stop()
            textToSpeech?.shutdown()
            textToSpeech = null
            ttsReady = false
        }
        mainHandler.removeCallbacks(imePollRunnable)
        flushQuickPrefsNow()
        runCatching { prefsExecutor.shutdown() }
        runCatching { inputDispatchExecutor.shutdownNow() }
        runCatching { quickSettingsDialog?.dismiss() }
        runCatching { controlEditorDialog?.dismiss() }
        runCatching { touchPopup?.dismiss() }
        quickSettingsDialog = null
        controlEditorDialog = null
        touchPopup = null
        popupRoot = null
        touchOverlay = null
        CrashDetector.markGameSessionCleanExit(this)
        if (isFinishing) {
            Thread {
                runCatching { Thread.sleep(600L) }
                Process.killProcess(Process.myPid())
            }.start()
        }
        super.onDestroy()
    }

    private fun applyPopupCutoutLayout(popupContent: View) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) return
        runCatching {
            val popupDecor = popupContent.rootView ?: return
            val lp = popupDecor.layoutParams as? WindowManager.LayoutParams ?: return
            val desiredMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            } else {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
            val desiredFlags = lp.flags or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN
            if (lp.layoutInDisplayCutoutMode != desiredMode || lp.flags != desiredFlags) {
                lp.layoutInDisplayCutoutMode = desiredMode
                lp.flags = desiredFlags
                windowManager.updateViewLayout(popupDecor, lp)
            }
        }
    }

    private fun configureWindowCutoutMode() {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            val lp = window.attributes
            val desiredMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            } else {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
            if (lp.layoutInDisplayCutoutMode != desiredMode) {
                lp.layoutInDisplayCutoutMode = desiredMode
                window.attributes = lp
            }
        }
    }

    private fun enableImmersiveFullscreen() {
        configureWindowCutoutMode()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.insetsController?.let { controller ->
                controller.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                controller.systemBarsBehavior =
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            }
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                    or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    or View.SYSTEM_UI_FLAG_FULLSCREEN
                )
        }
    }

    companion object {
        private val crashHandlerInstalled = AtomicBoolean(false)
        const val EXTRA_GAME_HOME = "horizon_game_home"
        const val EXTRA_GAME_DIR = "horizon_game_dir"
        const val EXTRA_SESSION_FILE = "horizon_session_file"
        const val EXTRA_GRAPHICS_API = "horizon_graphics_api"
        const val EXTRA_RESOURCES_DIR = "horizon_resources_dir"
        const val EXTRA_GAME_PROTOCOL_ID = "horizon_game_protocol_id"
        const val EXTRA_ACTIVE_VERSION_ID = "horizon_active_version_id"
        const val EXTRA_SKIN_MODEL = "horizon_skin_model"
        const val EXTRA_PRESENT_MODE = "horizon_present_mode"
    }
}

private data class M3DynamicPalette(
    val primary: Int,
    val onPrimary: Int,
    val primaryContainer: Int,
    val onPrimaryContainer: Int,
    val secondaryContainer: Int,
    val onSecondaryContainer: Int,
    val surfaceContainer: Int,
    val surfaceContainerHigh: Int,
    val surfaceContainerHighest: Int,
    val onSurface: Int,
    val onSurfaceVariant: Int,
    val outline: Int,
    val outlineVariant: Int,
    val rippleOnSurface: Int,
) {
    companion object {
        fun fromContext(@Suppress("UNUSED_PARAMETER") context: Context): M3DynamicPalette {
            return M3DynamicPalette(
                primary = Color.rgb(255, 255, 255),
                onPrimary = Color.rgb(5, 5, 8),
                primaryContainer = Color.rgb(27, 27, 34),
                onPrimaryContainer = Color.rgb(255, 255, 255),
                secondaryContainer = Color.rgb(27, 27, 34),
                onSecondaryContainer = Color.rgb(240, 240, 244),
                surfaceContainer = Color.rgb(19, 19, 24),
                surfaceContainerHigh = Color.rgb(11, 11, 15),
                surfaceContainerHighest = Color.rgb(27, 27, 34),
                onSurface = Color.rgb(255, 255, 255),
                onSurfaceVariant = Color.rgb(164, 164, 174),
                outline = Color.rgb(72, 72, 84),
                outlineVariant = Color.rgb(42, 42, 50),
                rippleOnSurface = Color.argb(42, 255, 255, 255),
            )
        }
    }
}

private class M3ExpressiveSwitch(
    context: Context,
    private val palette: M3DynamicPalette,
    initialChecked: Boolean,
    private val onCheckedChange: (Boolean) -> Unit,
) : View(context) {

    private var checked: Boolean = initialChecked
    private var progress: Float = if (initialChecked) 1f else 0f
    private var animator: ValueAnimator? = null

    private val trackPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val outlinePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val thumbPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val iconPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val trackRect = RectF()
    private val checkPath = Path()

    private fun dp(v: Float): Float =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, resources.displayMetrics)

    init {
        layoutParams = LinearLayout.LayoutParams(dp(52f).roundToInt(), dp(32f).roundToInt())
        setOnClickListener { toggleWithSpring() }
    }

    override fun onDetachedFromWindow() {
        animator?.cancel()
        animator = null
        super.onDetachedFromWindow()
    }

    fun setCheckedSilent(nextChecked: Boolean) {
        checked = nextChecked
        animator?.cancel()
        progress = if (checked) 1f else 0f
        invalidate()
    }

    fun toggleWithSpring() {
        checked = !checked
        onCheckedChange(checked)
        animator?.cancel()
        val target = if (checked) 1f else 0f
        animator = ValueAnimator.ofFloat(progress, target).apply {
            duration = 160L
            interpolator = OvershootInterpolator(1.35f)
            addUpdateListener {
                progress = it.animatedValue as Float
                invalidate()
            }
            start()
        }
    }

    private fun blendColor(c1: Int, c2: Int, t: Float): Int {
        val f = t.coerceIn(0f, 1f)
        val a = (Color.alpha(c1) + (Color.alpha(c2) - Color.alpha(c1)) * f).roundToInt()
        val r = (Color.red(c1) + (Color.red(c2) - Color.red(c1)) * f).roundToInt()
        val g = (Color.green(c1) + (Color.green(c2) - Color.green(c1)) * f).roundToInt()
        val b = (Color.blue(c1) + (Color.blue(c2) - Color.blue(c1)) * f).roundToInt()
        return Color.argb(a, r, g, b)
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        val pad = dp(2f)
        trackRect.set(pad, pad, w - pad, h - pad)
        val radius = trackRect.height() / 2f

        val p = progress.coerceIn(0f, 1f)
        trackPaint.color = blendColor(palette.surfaceContainerHighest, palette.primary, p)
        canvas.drawRoundRect(trackRect, radius, radius, trackPaint)

        if (p < 0.95f) {
            outlinePaint.strokeWidth = dp(2f)
            outlinePaint.color = blendColor(palette.outline, Color.TRANSPARENT, p)
            canvas.drawRoundRect(trackRect, radius, radius, outlinePaint)
        }

        val minX = pad + radius
        val maxX = w - pad - radius
        val cx = minX + (maxX - minX) * progress
        val cy = h / 2f
        val thumbRadius = dp(8f) + dp(4f) * p
        thumbPaint.color = blendColor(palette.outline, palette.onPrimary, p)
        canvas.drawCircle(cx, cy, thumbRadius, thumbPaint)

        if (p > 0.35f) {
            val alpha = ((p - 0.35f) / 0.65f * 255f).roundToInt().coerceIn(0, 255)
            iconPaint.color = Color.argb(alpha, Color.red(palette.primary), Color.green(palette.primary), Color.blue(palette.primary))
            iconPaint.strokeWidth = dp(1.8f)
            val s = dp(4.2f)
            checkPath.reset()
            checkPath.moveTo(cx - s * 0.85f, cy + s * 0.05f)
            checkPath.lineTo(cx - s * 0.15f, cy + s * 0.75f)
            checkPath.lineTo(cx + s * 0.95f, cy - s * 0.65f)
            canvas.drawPath(checkPath, iconPaint)
        }
    }
}

private class M3ExpressiveSlider(
    context: Context,
    palette: M3DynamicPalette,
    private val minVal: Int,
    private val maxVal: Int,
    initialVal: Int,
    private val onValueChanged: (Int) -> Unit,
) : View(context) {

    private var currentVal: Int = initialVal.coerceIn(minVal, maxVal)
    private val activePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = palette.primary
    }
    private val inactivePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = palette.surfaceContainerHighest
    }
    private val handlePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = palette.primary
    }
    private val rect = RectF()

    private fun dp(v: Float): Float =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, resources.displayMetrics)

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_MOVE -> {
                parent?.requestDisallowInterceptTouchEvent(true)
                val pad = dp(12f)
                val avail = (width - pad * 2f).coerceAtLeast(1f)
                val frac = ((event.x - pad) / avail).coerceIn(0f, 1f)
                val next = (minVal + frac * (maxVal - minVal)).roundToInt().coerceIn(minVal, maxVal)
                if (next != currentVal) {
                    currentVal = next
                    onValueChanged(currentVal)
                    invalidate()
                }
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        val cy = h / 2f
        val pad = dp(12f)
        val trackH = dp(12f)
        val trackR = trackH / 2f
        val gap = dp(6f)
        val frac = ((currentVal - minVal).toFloat() / max(1, maxVal - minVal).toFloat()).coerceIn(0f, 1f)
        val thumbX = pad + (w - pad * 2f) * frac

        if (thumbX - gap > pad) {
            rect.set(pad, cy - trackH / 2f, thumbX - gap, cy + trackH / 2f)
            canvas.drawRoundRect(rect, trackR, trackR, activePaint)
        }
        if (thumbX + gap < w - pad) {
            rect.set(thumbX + gap, cy - trackH / 2f, w - pad, cy + trackH / 2f)
            canvas.drawRoundRect(rect, trackR, trackR, inactivePaint)
            canvas.drawCircle(w - pad - dp(4f), cy, dp(2f), activePaint)
        }

        val handleW = dp(4f)
        val handleH = dp(28f)
        rect.set(thumbX - handleW / 2f, cy - handleH / 2f, thumbX + handleW / 2f, cy + handleH / 2f)
        canvas.drawRoundRect(rect, handleW / 2f, handleW / 2f, handlePaint)
    }
}

private class ImeBridgeView(
    context: Context,
    private val inputExecutor: ExecutorService,
    private val onSyncClipboard: () -> Unit,
    private val onDismissRequested: () -> Unit,
) : View(context) {
    private val shadowText = StringBuilder()
    private var selStart: Int = 0
    private var selEnd: Int = 0
    private var compStart: Int = -1
    private var compEnd: Int = -1
    private var maxLength: Int = 256
    private var multiline: Boolean = false
    private var lastSyncedRevision: Long = -1L
    private var lastLocalEditUptimeMs: Long = 0L
    private var batchDepth: Int = 0
    private var selectionDirtyInBatch: Boolean = false

    private fun postTap(key: String) {
        if (inputExecutor.isShutdown) return
        runCatching {
            inputExecutor.execute {
                HorizonNativeBridge.sendKey(key, true)
                HorizonNativeBridge.sendKey(key, false)
            }
        }
    }

    private fun postDismiss() {
        if (inputExecutor.isShutdown) return
        runCatching {
            inputExecutor.execute {
                HorizonNativeBridge.dismissIme()
            }
        }
    }

    private fun postImeAction(block: () -> Unit) {
        if (inputExecutor.isShutdown) return
        runCatching {
            inputExecutor.execute(block)
        }
    }

    private fun notifyImmSelection() {
        if (batchDepth > 0) {
            selectionDirtyInBatch = true
            return
        }
        val imm = context.getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager ?: return
        imm.updateSelection(this, selStart, selEnd, compStart, compEnd)
    }

    fun syncFromNativeIfNeeded(force: Boolean = false) {
        if (!force && SystemClock.uptimeMillis() - lastLocalEditUptimeMs < 350L) return
        val rev = HorizonNativeBridge.imeGetRevision()
        if (!force && rev == lastSyncedRevision) return
        val raw = HorizonNativeBridge.imeGetSnapshot() ?: return
        runCatching {
            val obj = org.json.JSONObject(raw)
            val nextText = obj.optString("text", "")
            val nextSelStart = obj.optInt("selStart", 0).coerceIn(0, nextText.length)
            val nextSelEnd = obj.optInt("selEnd", nextSelStart).coerceIn(0, nextText.length)
            val nextCompStart = obj.optInt("compStart", -1)
            val nextCompEnd = obj.optInt("compEnd", -1)
            val nextMax = obj.optInt("maxLength", 256).coerceAtLeast(1)
            val nextMultiline = obj.optBoolean("multiline", false)
            val nextRev = obj.optLong("revision", rev)
            val changed = nextText != shadowText.toString() ||
                nextSelStart != selStart ||
                nextSelEnd != selEnd ||
                nextCompStart != compStart ||
                nextCompEnd != compEnd
            shadowText.setLength(0)
            shadowText.append(nextText)
            selStart = nextSelStart
            selEnd = nextSelEnd
            compStart = if (nextCompStart in 0..nextText.length && nextCompEnd in nextCompStart..nextText.length) nextCompStart else -1
            compEnd = if (compStart >= 0) nextCompEnd else -1
            maxLength = nextMax
            multiline = nextMultiline
            lastSyncedRevision = nextRev
            if (changed) {
                notifyImmSelection()
            }
        }
    }

    private fun clampPos(pos: Int): Int = pos.coerceIn(0, shadowText.length)

    private fun filterInput(raw: String): String {
        val sb = StringBuilder(raw.length)
        for (c in raw) {
            if (multiline) {
                if (c == '\n' || (c >= ' ' && c != '\u007F' && c != '§')) sb.append(c)
            } else {
                if (c >= ' ' && c != '\u007F' && c != '§') sb.append(c)
            }
        }
        return sb.toString()
    }

    private fun applyReplaceToShadow(start: Int, end: Int, replacement: String, newCursorPosition: Int, keepComposing: Boolean) {
        val a = clampPos(minOf(start, end))
        val b = clampPos(maxOf(start, end))
        val filtered = filterInput(replacement)
        val room = (maxLength - (shadowText.length - (b - a))).coerceAtLeast(0)
        val clipped = if (filtered.length > room) filtered.substring(0, room) else filtered
        shadowText.replace(a, b, clipped)
        if (keepComposing && clipped.isNotEmpty()) {
            compStart = a
            compEnd = a + clipped.length
        } else {
            compStart = -1
            compEnd = -1
        }
        val nextCursor = if (newCursorPosition > 0) {
            (a + clipped.length + newCursorPosition - 1).coerceIn(0, shadowText.length)
        } else {
            (a + newCursorPosition).coerceIn(0, shadowText.length)
        }
        selStart = nextCursor
        selEnd = nextCursor
        notifyImmSelection()
    }

    override fun onKeyPreIme(keyCode: Int, event: KeyEvent?): Boolean {
        if (keyCode == KeyEvent.KEYCODE_ESCAPE && event != null) {
            if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) {
                compStart = -1
                compEnd = -1
                postTap("escape")
                onDismissRequested()
            }
            return true
        }
        return super.onKeyPreIme(keyCode, event)
    }

    override fun onCheckIsTextEditor(): Boolean = true

    override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection {
        syncFromNativeIfNeeded(force = true)
        var inputType = InputType.TYPE_CLASS_TEXT or
            InputType.TYPE_TEXT_FLAG_AUTO_CORRECT or
            InputType.TYPE_TEXT_FLAG_AUTO_COMPLETE or
            InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
        if (multiline) {
            inputType = inputType or InputType.TYPE_TEXT_FLAG_MULTI_LINE
        }
        outAttrs.inputType = inputType
        outAttrs.imeOptions = (if (multiline) EditorInfo.IME_ACTION_NONE else EditorInfo.IME_ACTION_DONE) or
            EditorInfo.IME_FLAG_NO_EXTRACT_UI or
            EditorInfo.IME_FLAG_NO_FULLSCREEN
        outAttrs.initialSelStart = selStart
        outAttrs.initialSelEnd = selEnd
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            outAttrs.setInitialSurroundingText(shadowText.toString())
        }
        return object : BaseInputConnection(this, true) {
            override fun beginBatchEdit(): Boolean {
                batchDepth++
                return true
            }

            override fun endBatchEdit(): Boolean {
                if (batchDepth > 0) {
                    batchDepth--
                    if (batchDepth == 0 && selectionDirtyInBatch) {
                        selectionDirtyInBatch = false
                        notifyImmSelection()
                    }
                }
                return batchDepth > 0
            }

            override fun getTextBeforeCursor(n: Int, flags: Int): CharSequence {
                if (n <= 0) return ""
                val a = clampPos(minOf(selStart, selEnd))
                val from = (a - n).coerceAtLeast(0)
                return shadowText.substring(from, a)
            }

            override fun getTextAfterCursor(n: Int, flags: Int): CharSequence {
                if (n <= 0) return ""
                val b = clampPos(maxOf(selStart, selEnd))
                val to = (b + n).coerceAtMost(shadowText.length)
                return shadowText.substring(b, to)
            }

            override fun getSelectedText(flags: Int): CharSequence? {
                val a = clampPos(minOf(selStart, selEnd))
                val b = clampPos(maxOf(selStart, selEnd))
                if (a >= b) return null
                return shadowText.substring(a, b)
            }

            @androidx.annotation.RequiresApi(Build.VERSION_CODES.S)
            override fun getSurroundingText(beforeLength: Int, afterLength: Int, flags: Int): SurroundingText {
                val a = clampPos(minOf(selStart, selEnd))
                val b = clampPos(maxOf(selStart, selEnd))
                val start = (a - beforeLength.coerceAtLeast(0)).coerceAtLeast(0)
                val end = (b + afterLength.coerceAtLeast(0)).coerceAtMost(shadowText.length)
                val slice = shadowText.substring(start, end)
                return SurroundingText(slice, a - start, b - start, start)
            }

            override fun getExtractedText(request: ExtractedTextRequest?, flags: Int): ExtractedText {
                return ExtractedText().apply {
                    text = shadowText.toString()
                    startOffset = 0
                    selectionStart = selStart
                    selectionEnd = selEnd
                    this.flags = if (multiline) 0 else ExtractedText.FLAG_SINGLE_LINE
                }
            }

            override fun setComposingText(text: CharSequence?, newCursorPosition: Int): Boolean {
                lastLocalEditUptimeMs = SystemClock.uptimeMillis()
                val next = text?.toString().orEmpty()
                val start = if (compStart >= 0 && compEnd >= compStart) compStart else minOf(selStart, selEnd)
                val end = if (compStart >= 0 && compEnd >= compStart) compEnd else maxOf(selStart, selEnd)
                applyReplaceToShadow(start, end, next, newCursorPosition, keepComposing = true)
                postImeAction {
                    HorizonNativeBridge.imeSetComposing(next, newCursorPosition)
                }
                return true
            }

            override fun setComposingRegion(start: Int, end: Int): Boolean {
                lastLocalEditUptimeMs = SystemClock.uptimeMillis()
                val a = clampPos(minOf(start, end))
                val b = clampPos(maxOf(start, end))
                compStart = if (a < b) a else -1
                compEnd = if (a < b) b else -1
                notifyImmSelection()
                postImeAction {
                    HorizonNativeBridge.imeSetComposingRegion(compStart, compEnd)
                }
                return true
            }

            override fun finishComposingText(): Boolean {
                lastLocalEditUptimeMs = SystemClock.uptimeMillis()
                compStart = -1
                compEnd = -1
                notifyImmSelection()
                postImeAction {
                    HorizonNativeBridge.imeFinishComposing()
                }
                return true
            }

            override fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
                lastLocalEditUptimeMs = SystemClock.uptimeMillis()
                val raw = text?.toString().orEmpty()
                val hasNewline = raw.contains('\n') || raw.contains('\r')
                val clean = if (multiline) raw.replace("\r\n", "\n").replace("\r", "\n") else raw.replace("\r", "").replace("\n", "")
                val start = if (compStart >= 0 && compEnd >= compStart) compStart else minOf(selStart, selEnd)
                val end = if (compStart >= 0 && compEnd >= compStart) compEnd else maxOf(selStart, selEnd)
                applyReplaceToShadow(start, end, clean, newCursorPosition, keepComposing = false)
                postImeAction {
                    HorizonNativeBridge.imeCommitText(clean, newCursorPosition)
                }
                if (hasNewline && !multiline) {
                    postTap("enter")
                    onDismissRequested()
                }
                return true
            }

            override fun deleteSurroundingText(beforeLength: Int, afterLength: Int): Boolean {
                lastLocalEditUptimeMs = SystemClock.uptimeMillis()
                val before = beforeLength.coerceAtLeast(0)
                val after = afterLength.coerceAtLeast(0)
                if (before == 0 && after == 0) return true
                compStart = -1
                compEnd = -1
                val a = clampPos(minOf(selStart, selEnd))
                val b = clampPos(maxOf(selStart, selEnd))
                val delAfterEnd = (b + after).coerceAtMost(shadowText.length)
                if (delAfterEnd > b) {
                    shadowText.delete(b, delAfterEnd)
                }
                val delBeforeStart = (a - before).coerceAtLeast(0)
                if (a > delBeforeStart) {
                    shadowText.delete(delBeforeStart, a)
                }
                val shift = a - delBeforeStart
                selStart = delBeforeStart
                selEnd = (b - shift).coerceIn(0, shadowText.length)
                notifyImmSelection()
                postImeAction {
                    HorizonNativeBridge.imeDeleteSurrounding(before, after)
                }
                return true
            }

            override fun deleteSurroundingTextInCodePoints(beforeLength: Int, afterLength: Int): Boolean {
                val a = clampPos(minOf(selStart, selEnd))
                val b = clampPos(maxOf(selStart, selEnd))
                var u16Before = 0
                var idx = a
                var count = beforeLength.coerceAtLeast(0)
                while (count > 0 && idx > 0) {
                    val cp = Character.codePointBefore(shadowText, idx)
                    val w = Character.charCount(cp)
                    idx -= w
                    u16Before += w
                    count--
                }
                var u16After = 0
                idx = b
                count = afterLength.coerceAtLeast(0)
                while (count > 0 && idx < shadowText.length) {
                    val cp = Character.codePointAt(shadowText, idx)
                    val w = Character.charCount(cp)
                    idx += w
                    u16After += w
                    count--
                }
                return deleteSurroundingText(u16Before, u16After)
            }

            override fun setSelection(start: Int, end: Int): Boolean {
                lastLocalEditUptimeMs = SystemClock.uptimeMillis()
                selStart = clampPos(start)
                selEnd = clampPos(end)
                notifyImmSelection()
                val s = selStart
                val e = selEnd
                postImeAction {
                    HorizonNativeBridge.imeSetSelection(s, e)
                }
                return true
            }

            override fun performContextMenuAction(id: Int): Boolean {
                return when (id) {
                    android.R.id.selectAll,
                    android.R.id.cut,
                    android.R.id.copy,
                    android.R.id.paste -> {
                        if (id == android.R.id.paste) {
                            onSyncClipboard()
                        }
                        if (id == android.R.id.selectAll) {
                            compStart = -1
                            compEnd = -1
                            selStart = 0
                            selEnd = shadowText.length
                            notifyImmSelection()
                        }
                        postImeAction {
                            HorizonNativeBridge.imeContextMenuAction(id)
                        }
                        true
                    }
                    else -> super.performContextMenuAction(id)
                }
            }

            override fun performEditorAction(actionCode: Int): Boolean {
                compStart = -1
                compEnd = -1
                postImeAction {
                    HorizonNativeBridge.imeFinishComposing()
                }
                postTap("enter")
                onDismissRequested()
                return true
            }

            override fun sendKeyEvent(event: KeyEvent): Boolean {
                val isDown = event.action == KeyEvent.ACTION_DOWN
                val isUp = event.action == KeyEvent.ACTION_UP
                if (isDown || isUp) {
                    when (event.keyCode) {
                        KeyEvent.KEYCODE_DEL -> {
                            if (isDown) {
                                if (selStart != selEnd) {
                                    commitText("", 1)
                                } else {
                                    deleteSurroundingText(1, 0)
                                }
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_FORWARD_DEL -> {
                            if (isDown) {
                                if (selStart != selEnd) {
                                    commitText("", 1)
                                } else {
                                    deleteSurroundingText(0, 1)
                                }
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_DPAD_LEFT -> {
                            if (isDown) {
                                if (shadowText.isEmpty()) {
                                    postTap("left")
                                } else {
                                    val next = (minOf(selStart, selEnd) - 1).coerceAtLeast(0)
                                    setSelection(next, next)
                                }
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_DPAD_RIGHT -> {
                            if (isDown) {
                                if (shadowText.isEmpty()) {
                                    postTap("right")
                                } else {
                                    val next = (maxOf(selStart, selEnd) + 1).coerceAtMost(shadowText.length)
                                    setSelection(next, next)
                                }
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> {
                            if (isDown) {
                                if (multiline) {
                                    commitText("\n", 1)
                                } else {
                                    compStart = -1
                                    compEnd = -1
                                    postTap("enter")
                                    onDismissRequested()
                                }
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_BACK -> {
                            if (isDown) {
                                compStart = -1
                                compEnd = -1
                                postDismiss()
                                onDismissRequested()
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_ESCAPE -> {
                            if (isDown && event.repeatCount == 0) {
                                compStart = -1
                                compEnd = -1
                                postTap("escape")
                                onDismissRequested()
                            }
                            return true
                        }
                        KeyEvent.KEYCODE_SPACE -> {
                            if (isDown) {
                                if (compStart >= 0 && compEnd >= compStart) {
                                    finishComposingText()
                                }
                                commitText(" ", 1)
                            }
                            return true
                        }
                        else -> {
                            val ch = event.unicodeChar
                            if (ch > 0 && !Character.isISOControl(ch)) {
                                if (isDown) {
                                    if (compStart >= 0 && compEnd >= compStart) {
                                        finishComposingText()
                                    }
                                    commitText(String(Character.toChars(ch)), 1)
                                }
                                return true
                            }
                        }
                    }
                }
                return super.sendKeyEvent(event)
            }
        }
    }

    fun commitExternalText(text: String) {
        lastLocalEditUptimeMs = SystemClock.uptimeMillis()
        if (compStart >= 0 && compEnd >= compStart) {
            compStart = -1
            compEnd = -1
            postImeAction { HorizonNativeBridge.imeFinishComposing() }
        }
        val start = minOf(selStart, selEnd)
        val end = maxOf(selStart, selEnd)
        applyReplaceToShadow(start, end, text, 1, keepComposing = false)
        postImeAction {
            HorizonNativeBridge.imeCommitText(text, 1)
        }
    }

    fun resetComposingState() {
        compStart = -1
        compEnd = -1
        lastSyncedRevision = -1L
    }
}
