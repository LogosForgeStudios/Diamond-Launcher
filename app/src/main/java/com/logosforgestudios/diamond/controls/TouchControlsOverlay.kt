package com.logosforgestudios.diamond.controls

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.os.Build
import android.util.TypedValue
import android.view.InputDevice
import android.view.MotionEvent
import android.view.View
import android.widget.ImageView
import androidx.core.content.res.ResourcesCompat
import com.logosforgestudios.diamond.R
import com.logosforgestudios.diamond.engine.HorizonNativeBridge
import java.io.File
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min

class TouchControlsOverlay(
    context: Context,
    private var layout: TouchControlLayout,
    private var globalSettings: GlobalTouchSettings,
    private val onRequestKeyboard: () -> Unit = {},
    private val onToggleKeyboard: () -> Unit = {},
    private val onOpenQuickSettings: () -> Unit = {},
) : View(context) {

    init {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            isContextClickable = true
            setOnContextClickListener { true }
        }
    }

    private val fillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val strokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textAlign = Paint.Align.CENTER
        isFakeBoldText = true
    }
    private val splashTitlePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textAlign = Paint.Align.CENTER
        color = Color.WHITE
        typeface = runCatching { ResourcesCompat.getFont(context, R.font.great_vibes_regular) }.getOrNull()
    }
    private val letterboxPaint = Paint().apply {
        style = Paint.Style.FILL
        color = Color.BLACK
    }
    private val fabFillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.argb(236, 11, 11, 15)
    }
    private val fabStrokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = Color.argb(238, 200, 200, 210)
    }
    private val fabGlyphPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = Color.rgb(255, 255, 255)
        strokeJoin = Paint.Join.ROUND
        strokeCap = Paint.Cap.ROUND
    }
    private val cursorShadowPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.argb(140, 0, 0, 0)
    }
    private val cursorFillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.WHITE
    }
    private val cursorOutlinePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = Color.rgb(8, 8, 8)
        strokeJoin = Paint.Join.ROUND
        strokeCap = Paint.Cap.ROUND
    }
    private val cursorRingPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        color = Color.argb(220, 232, 232, 238)
    }
    private val pixelPointerFillPaint = Paint().apply {
        style = Paint.Style.FILL
        isAntiAlias = false
    }
    private val pixelPointerStrokePaint = Paint().apply {
        style = Paint.Style.STROKE
        isAntiAlias = false
    }
    private val customPointerPaint = Paint().apply {
        isAntiAlias = false
        isFilterBitmap = false
    }
    private val customPointerDestRect = RectF()

    var onVirtualMouseStateChanged: ((Boolean) -> Unit)? = null
    var onHudHiddenStateChanged: ((Boolean) -> Unit)? = null
    var onTouchWhileHardwareHidden: (() -> Unit)? = null
    var onHardwareMouseEvent: ((MotionEvent) -> Boolean)? = null
    var onCapturedPointerEventCallback: ((MotionEvent) -> Boolean)? = null

    private fun buttonIsVirtualMouseHelper(btn: TouchButtonElement): Boolean =
        btn.normalizedSlots().any { slot ->
            (slot.type == ControlEventType.MOUSE && (slot.value.equals("mouse_left", true) || slot.value.equals("mouse_right", true))) ||
                (slot.type == ControlEventType.KEYBOARD && (slot.value.equals("lshift", true) || slot.value.equals("rshift", true)))
        }

    private fun buttonIsMouseClick(btn: TouchButtonElement): Boolean =
        btn.normalizedSlots().any { slot ->
            slot.type == ControlEventType.MOUSE && (slot.value.equals("mouse_left", true) || slot.value.equals("mouse_right", true))
        }

    private fun isButtonVisibleNow(btn: TouchButtonElement, captured: Boolean): Boolean {
        val isHudToggleBtn = buttonHasSpecial(btn, "toggle_hud_controls")
        val isImeToggleBtn = buttonHasSpecial(btn, "toggle_ime")
        if (hudControlsHidden && !isHudToggleBtn) return false
        if (imeActive) {
            val isEsc = btn.normalizedSlots().any { it.type == ControlEventType.KEYBOARD && it.value.equals("escape", true) }
            return isImeToggleBtn || isEsc
        }
        if (btn.visibilityMode == ButtonVisibilityMode.IN_GAME && !captured) {
            return virtualMouseEnabled && buttonIsVirtualMouseHelper(btn)
        }
        if (btn.visibilityMode == ButtonVisibilityMode.IN_MENU && captured) return false
        return true
    }

    private val buttonRect = RectF()
    private val strokeRect = RectF()
    private val fabRect = RectF()
    private val fabShadowRect = RectF()
    private val cornerRadii = FloatArray(8)
    private val cursorClickResetRunnable = Runnable {
        cursorClicking = false
        invalidate()
    }
    private val viewportRect = RectF()
    private val clipPath = Path()
    private val strokeRadiiScratch = FloatArray(8)
    private var lastJoyDrawX = Float.NaN
    private var lastJoyDrawY = Float.NaN
    private val cursorPath = Path()
    private val cursorShadowPath = Path()
    private val diamondGlyphPath = Path()

    private val activePressedButtons = mutableSetOf<String>()
    private val toggledButtons = mutableSetOf<String>()
    private val pointerOwnedButton = mutableMapOf<Int, String>()
    private val pointerPassThroughCamera = mutableSetOf<Int>()
    private val pointerPassThroughDragActive = mutableSetOf<Int>()
    private val pointerBackgroundCamera = mutableSetOf<Int>()
    private val pointerDownX = mutableMapOf<Int, Float>()
    private val pointerDownY = mutableMapOf<Int, Float>()
    private val pointerDownTime = mutableMapOf<Int, Long>()
    private val pointerLastX = mutableMapOf<Int, Float>()
    private val pointerLastY = mutableMapOf<Int, Float>()
    private val pointerMenuGestureMode = mutableMapOf<Int, Int>()
    private val pointerSentCapturedDown = mutableSetOf<Int>()
    private val pendingMacroRunnables = mutableMapOf<String, MutableList<Runnable>>()
    private val activeMacroPressedSlots = mutableMapOf<String, MutableList<ControlEventSlot>>()

    private var surfaceAnchorView: View? = null
    private val overlayScreenLoc = IntArray(2)
    private val surfaceScreenLoc = IntArray(2)

    private var activeCameraPointerId: Int = MotionEvent.INVALID_POINTER_ID
    private var fabPointerId: Int = MotionEvent.INVALID_POINTER_ID
    private var fabDragging: Boolean = false
    private var fabNormX: Float = 0.055f
    private var fabNormY: Float = 0.065f

    private var joystickPointerId: Int = MotionEvent.INVALID_POINTER_ID
    private var activeJoystickId: String? = null
    private var joystickKnobOffsetX: Float = 0f
    private var joystickKnobOffsetY: Float = 0f
    private var joystickSprintLocked: Boolean = false
    private val activeJoystickKeys = mutableSetOf<String>()

    private var cachedCustomPointerPath: String = ""
    private var cachedCustomPointerBitmap: Bitmap? = null

    private var virtualMouseEnabled: Boolean = false
    private var virtualCursorView: ImageView? = null
    private var virtualCursorBitmap: Bitmap? = null
    private var virtualCursorHotspotX: Float = 0f
    private var virtualCursorHotspotY: Float = 0f

    fun attachVirtualCursorView(view: ImageView) {
        virtualCursorView = view
        rebuildVirtualCursorBitmap()
        syncVirtualCursorView(HorizonNativeBridge.isCursorCaptured())
    }

    private fun rebuildVirtualCursorBitmap() {
        val view = virtualCursorView ?: return
        val density = resources.displayMetrics.density
        val sizeScale = (globalSettings.pointerSizePercent / 100f).coerceIn(0.5f, 2.0f)
        val opacityFrac = (globalSettings.pointerOpacityPercent / 100f).coerceIn(0.25f, 1f)
        val fillColor = parseHexColor(globalSettings.pointerColorHex, Color.WHITE)
        val style = globalSettings.pointerStyle.lowercase()

        if (style == "custom_png" && globalSettings.customPointerPath.isNotBlank()) {
            val customFile = java.io.File(globalSettings.customPointerPath)
            if (customFile.isFile) {
                val decoded = runCatching { android.graphics.BitmapFactory.decodeFile(customFile.absolutePath) }.getOrNull()
                if (decoded != null) {
                    val targetPx = (24f * density * sizeScale).toInt().coerceIn(16, 160)
                    val scaled = Bitmap.createScaledBitmap(decoded, targetPx, targetPx, true)
                    if (scaled !== decoded) decoded.recycle()
                    virtualCursorBitmap?.recycle()
                    virtualCursorBitmap = scaled
                    virtualCursorHotspotX = 0f
                    virtualCursorHotspotY = 0f
                    view.alpha = opacityFrac
                    view.setImageBitmap(scaled)
                    return
                }
            }
        }

        val dim = (28f * density * sizeScale).toInt().coerceIn(20, 140)
        val bmp = Bitmap.createBitmap(dim, dim, Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val strokeW = (1.6f * density * sizeScale).coerceAtLeast(1.2f)
        val fillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            this.style = Paint.Style.FILL
            color = applyAlphaFactor(fillColor, opacityFrac)
        }
        val outlinePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            this.style = Paint.Style.STROKE
            this.strokeWidth = strokeW
            strokeJoin = Paint.Join.ROUND
            strokeCap = Paint.Cap.ROUND
            color = Color.argb((235f * opacityFrac).toInt().coerceIn(0, 255), 8, 8, 10)
        }
        val shadowPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            this.style = Paint.Style.FILL
            color = Color.argb((95f * opacityFrac).toInt().coerceIn(0, 255), 0, 0, 0)
        }

        when (style) {
            "dot_ring" -> {
                val cx = dim * 0.5f
                val cy = dim * 0.5f
                val outerR = dim * 0.34f
                val innerR = dim * 0.12f
                c.drawCircle(cx, cy, outerR, outlinePaint)
                val ringPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                    this.style = Paint.Style.STROKE
                    this.strokeWidth = strokeW * 1.15f
                    color = applyAlphaFactor(fillColor, opacityFrac)
                }
                c.drawCircle(cx, cy, outerR, ringPaint)
                c.drawCircle(cx, cy, innerR + strokeW * 0.4f, shadowPaint)
                c.drawCircle(cx, cy, innerR, fillPaint)
                virtualCursorHotspotX = cx
                virtualCursorHotspotY = cy
            }
            "pixel_crosshair", "minecraft_cross" -> {
                val cx = dim * 0.5f
                val cy = dim * 0.5f
                val arm = dim * 0.36f
                val gap = if (style == "minecraft_cross") 0f else dim * 0.10f
                val thick = (2.1f * density * sizeScale).coerceAtLeast(1.8f)
                val lineOutline = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                    this.style = Paint.Style.STROKE
                    this.strokeWidth = thick + strokeW * 1.4f
                    strokeCap = Paint.Cap.SQUARE
                    color = Color.argb((220f * opacityFrac).toInt().coerceIn(0, 255), 8, 8, 10)
                }
                val lineFill = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                    this.style = Paint.Style.STROKE
                    this.strokeWidth = thick
                    strokeCap = Paint.Cap.SQUARE
                    color = applyAlphaFactor(fillColor, opacityFrac)
                }
                for (paint in listOf(lineOutline, lineFill)) {
                    if (gap <= 0.1f) {
                        c.drawLine(cx - arm, cy, cx + arm, cy, paint)
                        c.drawLine(cx, cy - arm, cx, cy + arm, paint)
                    } else {
                        c.drawLine(cx - arm, cy, cx - gap, cy, paint)
                        c.drawLine(cx + gap, cy, cx + arm, cy, paint)
                        c.drawLine(cx, cy - arm, cx, cy - gap, paint)
                        c.drawLine(cx, cy + gap, cx, cy + arm, paint)
                    }
                }
                virtualCursorHotspotX = cx
                virtualCursorHotspotY = cy
            }
            "classic_arrow" -> {
                val pad = strokeW * 1.2f
                val s = dim - pad * 2f
                val path = android.graphics.Path().apply {
                    moveTo(pad, pad)
                    lineTo(pad, pad + s * 0.84f)
                    lineTo(pad + s * 0.24f, pad + s * 0.62f)
                    lineTo(pad + s * 0.42f, pad + s * 0.94f)
                    lineTo(pad + s * 0.54f, pad + s * 0.88f)
                    lineTo(pad + s * 0.36f, pad + s * 0.56f)
                    lineTo(pad + s * 0.66f, pad + s * 0.56f)
                    close()
                }
                c.save()
                c.translate(density * 0.9f, density * 1.1f)
                c.drawPath(path, shadowPaint)
                c.restore()
                c.drawPath(path, fillPaint)
                c.drawPath(path, outlinePaint)
                virtualCursorHotspotX = pad
                virtualCursorHotspotY = pad
            }
            else -> {
                // Sleek modern "diamond_arrow" pointer (default)
                val pad = strokeW * 1.2f
                val s = dim - pad * 2f
                val path = android.graphics.Path().apply {
                    moveTo(pad, pad)
                    lineTo(pad + s * 0.24f, pad + s * 0.84f)
                    lineTo(pad + s * 0.42f, pad + s * 0.52f)
                    lineTo(pad + s * 0.78f, pad + s * 0.36f)
                    close()
                }
                c.save()
                c.translate(density * 0.9f, density * 1.1f)
                c.drawPath(path, shadowPaint)
                c.restore()
                c.drawPath(path, fillPaint)
                c.drawPath(path, outlinePaint)
                virtualCursorHotspotX = pad
                virtualCursorHotspotY = pad
            }
        }
        virtualCursorBitmap?.recycle()
        virtualCursorBitmap = bmp
        view.alpha = 1f
        view.setImageBitmap(bmp)
    }

    private fun syncVirtualCursorView(captured: Boolean) {
        val view = virtualCursorView ?: return
        val shouldShow = virtualMouseEnabled && !captured
        if (!shouldShow) {
            if (view.visibility != View.GONE) view.visibility = View.GONE
            return
        }
        ensureCursorCentered()
        if (view.visibility != View.VISIBLE) view.visibility = View.VISIBLE
        view.translationX = cursorX - virtualCursorHotspotX
        view.translationY = cursorY - virtualCursorHotspotY
    }
    private var hudControlsHidden: Boolean = false
    private var hardwareControlsHidden: Boolean = false
    private var hardwareControlsAlpha: Float = 1f
    private var hardwareFadeAnimator: android.animation.ValueAnimator? = null
    private var imeActive: Boolean = false
    private var windowAspectRatio: Float = 0f
    private var stretchWindowToFullscreen: Boolean = false
    private var cursorX: Float = -1f
    private var cursorY: Float = -1f
    private var lastSentGameCursorX: Float = Float.NaN
    private var lastSentGameCursorY: Float = Float.NaN
    private var cursorClicking: Boolean = false
    private var lastCapturedState: Boolean = false
    private var wasRiding: Boolean = false

    private fun syncToggleButtons(specialKey: String, active: Boolean) {
        for (btn in layout.buttons) {
            if (buttonHasSpecial(btn, specialKey)) {
                if (active) {
                    toggledButtons.add(btn.id)
                } else {
                    toggledButtons.remove(btn.id)
                }
            }
        }
    }

    private fun clearCustomPointerCache() {
        cachedCustomPointerBitmap?.let { bmp ->
            if (!bmp.isRecycled) {
                bmp.recycle()
            }
        }
        cachedCustomPointerBitmap = null
        cachedCustomPointerPath = ""
    }

    private fun resolveCustomPointerBitmap(path: String): Bitmap? {
        if (path.isBlank()) {
            if (cachedCustomPointerPath.isNotEmpty()) {
                clearCustomPointerCache()
            }
            return null
        }
        if (path == cachedCustomPointerPath && cachedCustomPointerBitmap != null && cachedCustomPointerBitmap?.isRecycled == false) {
            return cachedCustomPointerBitmap
        }
        clearCustomPointerCache()
        val file = File(path)
        if (!file.isFile) {
            return null
        }
        val decoded = runCatching { BitmapFactory.decodeFile(file.absolutePath) }.getOrNull()
        cachedCustomPointerPath = path
        cachedCustomPointerBitmap = decoded
        return decoded
    }

    fun setSurfaceAnchorView(anchor: View?) {
        surfaceAnchorView = anchor
    }

    fun getFabNormalizedPosition(): Pair<Float, Float> = fabNormX to fabNormY

    fun setFabNormalizedPosition(nx: Float, ny: Float) {
        fabNormX = nx.coerceIn(0.04f, 0.96f)
        fabNormY = ny.coerceIn(0.05f, 0.95f)
        invalidate()
    }

    fun reloadConfig(newLayout: TouchControlLayout, newSettings: GlobalTouchSettings) {
        releaseAllActiveInputs(releaseToggles = true)
        if (globalSettings.customPointerPath != newSettings.customPointerPath) {
            clearCustomPointerCache()
        }
        layout = newLayout
        globalSettings = newSettings
        syncToggleButtons("toggle_mouse", virtualMouseEnabled)
        syncToggleButtons("toggle_hud_controls", hudControlsHidden)
        syncNativePointerConfig()
        rebuildVirtualCursorBitmap()
        centerCursor()
        invalidate()
    }

    fun resetHudControlsVisibility() {
        val changed = hudControlsHidden
        hudControlsHidden = false
        HorizonNativeBridge.setHudHidden(false)
        syncToggleButtons("toggle_hud_controls", false)
        if (changed) {
            onHudHiddenStateChanged?.invoke(false)
        }
        invalidate()
    }

    fun setHudInvisibleActive(hidden: Boolean) {
        val changed = hudControlsHidden != hidden
        hudControlsHidden = hidden
        HorizonNativeBridge.setHudHidden(hidden)
        syncToggleButtons("toggle_hud_controls", hidden)
        if (changed) {
            onHudHiddenStateChanged?.invoke(hidden)
        }
        invalidate()
    }

    fun isHudInvisibleActive(): Boolean = hudControlsHidden

    fun setHardwareControlsHidden(hidden: Boolean) {
        if (hardwareControlsHidden == hidden) return
        hardwareControlsHidden = hidden
        if (hidden) {
            releaseAllActiveInputs()
        }
        hardwareFadeAnimator?.cancel()
        val target = if (hidden) 0f else 1f
        val anim = android.animation.ValueAnimator.ofFloat(hardwareControlsAlpha, target).apply {
            duration = if (hidden) 240L else 200L
            addUpdateListener { va ->
                hardwareControlsAlpha = (va.animatedValue as Float).coerceIn(0f, 1f)
                invalidate()
            }
        }
        hardwareFadeAnimator = anim
        anim.start()
    }

    private var fullScreenHeightPx: Int = 0

    fun setFullScreenHeightPx(fullHeightPx: Int) {
        if (fullHeightPx > 0 && fullScreenHeightPx != fullHeightPx) {
            fullScreenHeightPx = fullHeightPx
            invalidate()
        }
    }

    private fun layoutHeightPx(): Int = if (fullScreenHeightPx > 0) fullScreenHeightPx else height

    fun setImeActive(active: Boolean) {
        if (imeActive != active) {
            imeActive = active
            if (active) {
                releaseAllActiveInputs()
                if (height > 0 && cursorY > height.toFloat()) {
                    cursorY = (height.toFloat() * 0.5f).coerceAtLeast(0f)
                }
            }
            visibility = VISIBLE
            syncVirtualCursorView(lastCapturedState)
            invalidate()
        }
    }

    fun isImeActive(): Boolean = imeActive

    fun setVirtualMouseActive(enabled: Boolean) {
        val changed = virtualMouseEnabled != enabled
        virtualMouseEnabled = enabled
        HorizonNativeBridge.setVirtualMouse(enabled)
        syncToggleButtons("toggle_mouse", enabled)
        centerCursor()
        if (enabled && !HorizonNativeBridge.isCursorCaptured()) {
            HorizonNativeBridge.sendCursorPos(mapToGameX(cursorX), mapToGameY(cursorY))
        }
        syncVirtualCursorView(HorizonNativeBridge.isCursorCaptured())
        if (changed) {
            onVirtualMouseStateChanged?.invoke(enabled)
        }
        invalidate()
    }

    fun isVirtualMouseActive(): Boolean = virtualMouseEnabled

    fun syncNativePointerConfig() {
        val styleId = when (globalSettings.pointerStyle.lowercase()) {
            "classic_arrow" -> 1
            "minecraft_cross" -> 2
            "dot_ring" -> 3
            else -> 0
        }
        val colorRgb = parseHexColor(globalSettings.pointerColorHex, Color.WHITE) and 0x00FFFFFF
        HorizonNativeBridge.setPointerConfig(
            styleId = styleId,
            sizePercent = globalSettings.pointerSizePercent,
            opacityPercent = globalSettings.pointerOpacityPercent,
            colorRgb = colorRgb,
        )
    }

    fun setSensitivityPercent(percent: Int) {
        globalSettings = globalSettings.copy(sensitivityPercent = percent.coerceIn(20, 300))
    }

    fun getSensitivityPercent(): Int = globalSettings.sensitivityPercent

    fun setInvertedY(inverted: Boolean) {
        globalSettings = globalSettings.copy(invertedY = inverted)
    }

    fun isInvertedY(): Boolean = globalSettings.invertedY

    fun setTapGesturesEnabled(enabled: Boolean) {
        globalSettings = globalSettings.copy(tapGesturesEnabled = enabled)
        if (!enabled) {
            cancelTapGestureHold()
        }
    }

    fun isTapGesturesEnabled(): Boolean = globalSettings.tapGesturesEnabled

    private var tapGesturePointerId: Int = MotionEvent.INVALID_POINTER_ID
    private var tapGestureHoldActive: Boolean = false
    private val tapGestureLongPressRunnable = Runnable {
        if (globalSettings.tapGesturesEnabled &&
            tapGesturePointerId != MotionEvent.INVALID_POINTER_ID &&
            pointerBackgroundCamera.contains(tapGesturePointerId) &&
            HorizonNativeBridge.isCursorCaptured()
        ) {
            tapGestureHoldActive = true
            HorizonNativeBridge.sendMouseButton(0, true)
        }
    }

    private fun cancelTapGestureHold() {
        removeCallbacks(tapGestureLongPressRunnable)
        if (tapGestureHoldActive) {
            tapGestureHoldActive = false
            HorizonNativeBridge.sendMouseButton(0, false)
        }
        tapGesturePointerId = MotionEvent.INVALID_POINTER_ID
    }

    fun setControlOpacityPercent(percent: Int) {
        globalSettings = globalSettings.copy(controlOpacityPercent = percent.coerceIn(15, 100))
        invalidate()
    }

    fun getControlOpacityPercent(): Int = globalSettings.controlOpacityPercent

    fun getActiveLayoutName(): String = layout.name

    fun getGlobalSettings(): GlobalTouchSettings = globalSettings

    fun setWindowAspectMode(aspectRatio: Float, stretchToFullscreen: Boolean) {
        windowAspectRatio = aspectRatio.coerceAtLeast(0f)
        stretchWindowToFullscreen = stretchToFullscreen
        updateViewportRect()
        invalidate()
    }

    private fun updateViewportRect() {
        val w = width.coerceAtLeast(1).toFloat()
        val h = height.coerceAtLeast(1).toFloat()
        if (windowAspectRatio <= 0.01f || stretchWindowToFullscreen) {
            viewportRect.set(0f, 0f, w, h)
            return
        }
        val screenRatio = w / h
        if (screenRatio > windowAspectRatio) {
            val targetW = (h * windowAspectRatio).coerceAtMost(w)
            val left = (w - targetW) * 0.5f
            viewportRect.set(left, 0f, left + targetW, h)
        } else {
            val targetH = (w / windowAspectRatio).coerceAtMost(h)
            val top = (h - targetH) * 0.5f
            viewportRect.set(0f, top, w, top + targetH)
        }
    }

    private fun resolveSurfaceBounds(): Pair<Float, Float> {
        val anchor = surfaceAnchorView
        if (anchor != null && anchor.width > 0 && anchor.height > 0) {
            return anchor.width.toFloat() to anchor.height.toFloat()
        }
        return width.coerceAtLeast(1).toFloat() to height.coerceAtLeast(1).toFloat()
    }

    private fun mapToGameX(rawX: Float): Float {
        updateViewportRect()
        val anchor = surfaceAnchorView
        val (surfW, surfH) = resolveSurfaceBounds()
        val translated = if (anchor != null && anchor.width > 0 && anchor.height > 0 && isAttachedToWindow && anchor.isAttachedToWindow) {
            getLocationOnScreen(overlayScreenLoc)
            anchor.getLocationOnScreen(surfaceScreenLoc)
            rawX + (overlayScreenLoc[0] - surfaceScreenLoc[0]).toFloat()
        } else {
            rawX
        }
        if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && surfW > 1f && surfH > 1f) {
            val screenRatio = surfW / surfH
            if (screenRatio > windowAspectRatio) {
                val targetW = (surfH * windowAspectRatio).coerceAtMost(surfW)
                val left = (surfW - targetW) * 0.5f
                return translated.coerceIn(left, left + targetW)
            }
        }
        return translated.coerceIn(0f, surfW)
    }

    private fun mapToGameY(rawY: Float): Float {
        updateViewportRect()
        val anchor = surfaceAnchorView
        val (surfW, surfH) = resolveSurfaceBounds()
        val translated = if (anchor != null && anchor.width > 0 && anchor.height > 0 && isAttachedToWindow && anchor.isAttachedToWindow) {
            getLocationOnScreen(overlayScreenLoc)
            anchor.getLocationOnScreen(surfaceScreenLoc)
            rawY + (overlayScreenLoc[1] - surfaceScreenLoc[1]).toFloat()
        } else {
            rawY
        }
        if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && surfW > 1f && surfH > 1f) {
            val screenRatio = surfW / surfH
            if (screenRatio <= windowAspectRatio) {
                val targetH = (surfW / windowAspectRatio).coerceAtMost(surfH)
                val top = (surfH - targetH) * 0.5f
                return translated.coerceIn(top, top + targetH)
            }
        }
        return translated.coerceIn(0f, surfH)
    }

    private fun dpToPx(dp: Float): Float =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, dp, resources.displayMetrics)

    private fun centerCursor() {
        updateViewportRect()
        val w = width.coerceAtLeast(1).toFloat()
        val h = height.coerceAtLeast(1).toFloat()
        if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && viewportRect.width() > 1f) {
            cursorX = viewportRect.centerX()
            cursorY = viewportRect.centerY()
        } else {
            cursorX = w / 2f
            cursorY = h / 2f
        }
        syncVirtualCursorView(lastCapturedState)
    }

    private fun ensureCursorCentered() {
        updateViewportRect()
        val w = width.coerceAtLeast(1).toFloat()
        val h = height.coerceAtLeast(1).toFloat()
        val minX = if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && viewportRect.width() > 1f) viewportRect.left else 0f
        val maxX = if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && viewportRect.width() > 1f) viewportRect.right else w
        val minY = if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && viewportRect.height() > 1f) viewportRect.top else 0f
        val maxY = if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && viewportRect.height() > 1f) viewportRect.bottom else h
        if (cursorX <= 0f || cursorY <= 0f || cursorX < minX || cursorX > maxX || cursorY < minY || cursorY > maxY) {
            cursorX = (minX + maxX) * 0.5f
            cursorY = (minY + maxY) * 0.5f
        }
    }

    fun syncCaptureStateFromPoll(capturedNow: Boolean) {
        if (capturedNow != lastCapturedState) {
            applyCaptureTransition(capturedNow)
        }
    }

    private fun applyCaptureTransition(capturedNow: Boolean) {
        val wasCaptured = lastCapturedState
        lastCapturedState = capturedNow
        syncVirtualCursorView(capturedNow)
        if (wasCaptured && !capturedNow) {
            releaseJoystickInputs()
            for (id in activePressedButtons.toList()) {
                val btn = layout.buttons.firstOrNull { it.id == id }
                if (btn != null && btn.visibilityMode == ButtonVisibilityMode.IN_GAME) {
                    activePressedButtons.remove(id)
                    dispatchButtonSlots(btn, pressed = false, captured = false)
                }
            }
            pointerPassThroughCamera.clear()
            pointerPassThroughDragActive.clear()
            pointerBackgroundCamera.clear()
            pointerSentCapturedDown.clear()
            activeCameraPointerId = MotionEvent.INVALID_POINTER_ID
            centerCursor()
            HorizonNativeBridge.sendCursorPos(mapToGameX(cursorX), mapToGameY(cursorY))
        } else if (!wasCaptured && capturedNow) {
            for ((pid, mode) in pointerMenuGestureMode.entries.toList()) {
                if (mode == MENU_GESTURE_DRAG) {
                    val lx = pointerLastX[pid] ?: cursorX
                    val ly = pointerLastY[pid] ?: cursorY
                    HorizonNativeBridge.sendTouch(2, mapToGameX(lx), mapToGameY(ly), 0f, 0f)
                }
            }
            pointerMenuGestureMode.clear()
            cursorClicking = false
            centerCursor()
        }
        invalidate()
    }

    private fun syncCaptureTransition(): Boolean {
        val capturedNow = HorizonNativeBridge.isCursorCaptured()
        if (capturedNow != lastCapturedState) {
            applyCaptureTransition(capturedNow)
        } else if (capturedNow) {
            centerCursor()
        }
        return capturedNow
    }

    private fun buttonHasSpecial(btn: TouchButtonElement, specialVal: String): Boolean {
        val slots = btn.slots
        val limit = min(slots.size, 4)
        for (i in 0 until limit) {
            val slot = slots[i]
            if ((slot.type == ControlEventType.SPECIAL || slot.type == ControlEventType.MOUSE) &&
                slot.value.equals(specialVal, ignoreCase = true)
            ) {
                return true
            }
        }
        return false
    }

    private fun buttonOpensChatOrText(btn: TouchButtonElement): Boolean {
        val slots = btn.slots
        val limit = min(slots.size, 4)
        for (i in 0 until limit) {
            val slot = slots[i]
            if ((slot.type == ControlEventType.KEYBOARD &&
                    (slot.value.equals("t", ignoreCase = true) || slot.value.equals("slash", ignoreCase = true))) ||
                (slot.type == ControlEventType.SPECIAL && slot.value.equals("chat_slash", ignoreCase = true))
            ) {
                return true
            }
        }
        return false
    }

    private fun hexHasExplicitAlpha(hex: String): Boolean {
        var start = 0
        var end = hex.length
        while (start < end && hex[start] <= ' ') start++
        while (end > start && hex[end - 1] <= ' ') end--
        if (start < end && hex[start] == '#') start++
        return (end - start) == 8
    }

    private fun computeButtonBounds(btn: TouchButtonElement, out: RectF) {
        val scale = (globalSettings.controlSizePercent / 100f).coerceIn(0.5f, 1.5f)
        val w = dpToPx(btn.widthDp * scale)
        val h = dpToPx(btn.heightDp * scale)
        val left = (btn.normX * width - w / 2f).coerceIn(0f, max(0f, width - w))
        val lh = layoutHeightPx()
        val top = (btn.normY * lh - h / 2f).coerceIn(0f, max(0f, lh - h))
        out.set(left, top, left + w, top + h)
    }

    private fun isJoystickVisible(joy: TouchJoystickElement, captured: Boolean): Boolean {
        if (hudControlsHidden) return false
        if (joy.visibilityMode == ButtonVisibilityMode.IN_GAME && !captured) return false
        if (joy.visibilityMode == ButtonVisibilityMode.IN_MENU && captured) return false
        return true
    }

    private fun joystickRadiusPx(joy: TouchJoystickElement): Float {
        val scale = (globalSettings.controlSizePercent / 100f).coerceIn(0.5f, 1.5f)
        return dpToPx(joy.sizeDp * scale) * 0.5f
    }

    private fun joystickCenterX(joy: TouchJoystickElement, radius: Float): Float =
        (joy.normX * width).coerceIn(radius, max(radius, width - radius))

    private fun joystickCenterY(joy: TouchJoystickElement, radius: Float): Float =
        (joy.normY * layoutHeightPx()).coerceIn(radius, max(radius, layoutHeightPx() - radius))

    private fun findJoystickAt(x: Float, y: Float, captured: Boolean): TouchJoystickElement? {
        if (hudControlsHidden) return null
        for (i in layout.joysticks.indices.reversed()) {
            val joy = layout.joysticks[i]
            if (!isJoystickVisible(joy, captured)) continue
            val r = joystickRadiusPx(joy)
            val cx = joystickCenterX(joy, r)
            val cy = joystickCenterY(joy, r)
            if (hypot((x - cx).toDouble(), (y - cy).toDouble()).toFloat() <= r * 1.15f) {
                return joy
            }
        }
        return null
    }

    private fun computeFabBounds(out: RectF) {
        val size = dpToPx(42f)
        val cx = (fabNormX * width).coerceIn(size * 0.6f, max(size * 0.6f, width - size * 0.6f))
        val lh = layoutHeightPx()
        val cy = (fabNormY * lh).coerceIn(size * 0.6f, max(size * 0.6f, lh - size * 0.6f))
        out.set(cx - size * 0.5f, cy - size * 0.5f, cx + size * 0.5f, cy + size * 0.5f)
    }

    private val parsedColorCache = HashMap<String, Int>(32)

    private fun parseHexColor(hex: String, fallback: Int): Int {
        val cached = parsedColorCache[hex]
        if (cached != null) return cached
        val parsed = runCatching {
            val clean = if (hex.startsWith("#")) hex else "#$hex"
            Color.parseColor(clean)
        }.getOrDefault(fallback)
        if (parsedColorCache.size >= 128) parsedColorCache.clear()
        parsedColorCache[hex] = parsed
        return parsed
    }

    private fun applyAlphaFactor(color: Int, alphaFraction: Float): Int {
        val baseA = Color.alpha(color) / 255f
        val finalA = (baseA * alphaFraction.coerceIn(0f, 1f) * 255f).toInt().coerceIn(0, 255)
        return Color.argb(finalA, Color.red(color), Color.green(color), Color.blue(color))
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        updateViewportRect()
        cursorX = w.coerceAtLeast(1) / 2f
        cursorY = h.coerceAtLeast(1) / 2f
        if (!HorizonNativeBridge.isCursorCaptured()) {
            HorizonNativeBridge.sendCursorPos(mapToGameX(cursorX), mapToGameY(cursorY))
        }
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (!HorizonNativeBridge.isGameLoaded() && !HorizonNativeBridge.isBootDrawn()) {
            canvas.drawColor(Color.BLACK)
            splashTitlePaint.color = Color.WHITE
            splashTitlePaint.textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, 48f, resources.displayMetrics)
            val cx = width / 2f
            val cy = height / 2f
            val fm = splashTitlePaint.fontMetrics
            val baseline = cy - (fm.ascent + fm.descent) / 2f - TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, 10f, resources.displayMetrics)
            canvas.drawText("Diamond", cx, baseline, splashTitlePaint)

            textPaint.color = Color.rgb(184, 184, 184)
            textPaint.textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, 14f, resources.displayMetrics)
            val subBaseline = baseline + TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, 32f, resources.displayMetrics)
            canvas.drawText("Rust based minecraft client", cx, subBaseline, textPaint)
            postInvalidateDelayed(32L)
            return
        }

        updateViewportRect()
        if (windowAspectRatio > 0.01f && !stretchWindowToFullscreen && !HorizonNativeBridge.isNativeLoaded) {
            val w = width.toFloat()
            val h = height.toFloat()
            if (viewportRect.left > 0.5f) {
                canvas.drawRect(0f, 0f, viewportRect.left, h, letterboxPaint)
                canvas.drawRect(viewportRect.right, 0f, w, h, letterboxPaint)
            }
            if (viewportRect.top > 0.5f) {
                canvas.drawRect(0f, 0f, w, viewportRect.top, letterboxPaint)
                canvas.drawRect(0f, viewportRect.bottom, w, h, letterboxPaint)
            }
        }

        val captured = syncCaptureTransition()
        val globalOpacity = (globalSettings.controlOpacityPercent / 100f).coerceIn(0.1f, 1f) * hardwareControlsAlpha

        if (hardwareControlsAlpha > 0.01f) {
            for (btn in layout.buttons) {
                val isMouseToggleBtn = buttonHasSpecial(btn, "toggle_mouse")
                val isHudToggleBtn = buttonHasSpecial(btn, "toggle_hud_controls")
                val isImeToggleBtn = buttonHasSpecial(btn, "toggle_ime")
                if (!isButtonVisibleNow(btn, captured)) {
                    continue
                }
            computeButtonBounds(btn, buttonRect)
                val isActive = activePressedButtons.contains(btn.id) ||
                    toggledButtons.contains(btn.id) ||
                    (isMouseToggleBtn && virtualMouseEnabled) ||
                    (isHudToggleBtn && hudControlsHidden) ||
                    (isImeToggleBtn && imeActive)
                val btnOpacity = (btn.opacityPercent / 100f).coerceIn(0.01f, 1f) * globalOpacity

                val bgSolid = if (isActive) {
                    Color.rgb(32, 32, 32)
                } else {
                    parseHexColor(btn.bgColorHex, Color.rgb(8, 8, 8))
                }
                val bgVisFraction = ((100 - btn.bgTransparencyPercent).coerceIn(0, 100) / 100f) * btnOpacity
                val activeBoost = if (isActive) 0.22f else 0f
                fillPaint.color = applyAlphaFactor(bgSolid, (bgVisFraction + activeBoost).coerceIn(0f, 1f))

                val minSide = min(buttonRect.width(), buttonRect.height())
                val radii = computeCornerRadii(btn, minSide)

                clipPath.reset()
                clipPath.addRoundRect(buttonRect, radii, Path.Direction.CW)
                canvas.drawPath(clipPath, fillPaint)

                if (btn.strokeEnabled) {
                    val sw = dpToPx(max(0.5f, (btn.strokeThicknessPercent / 100f) * 6f))
                    val halfSw = sw / 2f
                    val mx = dpToPx(btn.strokeMarginX)
                    val my = dpToPx(btn.strokeMarginY)
                    strokeRect.set(
                        buttonRect.left - mx + halfSw,
                        buttonRect.top - my + halfSw,
                        buttonRect.right + mx - halfSw,
                        buttonRect.bottom + my - halfSw,
                    )
                    val strokeSolid = when {
                        isMouseToggleBtn && virtualMouseEnabled -> Color.rgb(255, 255, 255)
                        isHudToggleBtn && hudControlsHidden -> Color.rgb(240, 240, 240)
                        isActive -> Color.rgb(255, 255, 255)
                        else -> parseHexColor(btn.strokeColorHex, Color.rgb(208, 208, 208))
                    }
                    val strokeVis = ((100 - btn.strokeTransparencyPercent).coerceIn(0, 100) / 100f) * btnOpacity
                    strokePaint.color = applyAlphaFactor(
                        strokeSolid,
                        (strokeVis + if (isActive) 0.28f else 0f).coerceIn(0f, 1f),
                    )
                    strokePaint.strokeWidth = sw
                    val baseStrokeRadii = if (btn.strokeMarginX == 0f && btn.strokeMarginY == 0f) {
                        radii
                    } else {
                        computeCornerRadii(btn, min(strokeRect.width(), strokeRect.height()))
                    }
                    for (i in 0 until 8) { strokeRadiiScratch[i] = max(0f, baseStrokeRadii[i] - halfSw) }
                    val strokeRadii = strokeRadiiScratch
                    clipPath.reset()
                    clipPath.addRoundRect(strokeRect, strokeRadii, Path.Direction.CW)
                    canvas.drawPath(clipPath, strokePaint)
                }

                if (btn.text.isNotBlank()) {
                    val textSolid = parseHexColor(btn.textColorHex, Color.WHITE)
                    val textVis = (btn.textOpacityPercent.coerceIn(1, 100) / 100f) * btnOpacity
                    textPaint.color = applyAlphaFactor(textSolid, textVis)
                    textPaint.textSize = btn.textSizeSp.coerceIn(7f, 24f) * resources.displayMetrics.scaledDensity
                    val fm = textPaint.fontMetrics
                    val baseline = buttonRect.centerY() - (fm.ascent + fm.descent) / 2f
                    canvas.drawText(btn.text, buttonRect.centerX(), baseline, textPaint)
                }
        }

        }

        if (hardwareControlsAlpha > 0.01f) {
            drawVirtualJoysticks(canvas, captured, globalOpacity)
        }
        drawFloatingDiamondButton(canvas)

        if (virtualMouseEnabled && !captured) {
            ensureCursorCentered()
        }
        syncVirtualCursorView(captured)
    }

    private fun drawVirtualJoysticks(canvas: Canvas, captured: Boolean, globalOpacity: Float) {
        if (hudControlsHidden || imeActive) return
        for (joy in layout.joysticks) {
            if (!isJoystickVisible(joy, captured)) continue
            val radius = joystickRadiusPx(joy)
            val cx = joystickCenterX(joy, radius)
            val cy = joystickCenterY(joy, radius)
            val joyAlpha = (joy.opacityPercent / 100f).coerceIn(0.05f, 1f) * globalOpacity
            val isThisActive = activeJoystickId == joy.id &&
                (joystickPointerId != MotionEvent.INVALID_POINTER_ID || joystickSprintLocked)

            val bgHasAlpha = hexHasExplicitAlpha(joy.bgColorHex)
            val bgSolid = parseHexColor(joy.bgColorHex, Color.rgb(8, 8, 8))
            val bgScale = if (bgHasAlpha) joyAlpha else (0.55f * joyAlpha)
            fillPaint.color = applyAlphaFactor(bgSolid, (bgScale + if (isThisActive) 0.12f else 0f).coerceIn(0f, 1f))
            canvas.drawCircle(cx, cy, radius, fillPaint)

            val strokeHasAlpha = hexHasExplicitAlpha(joy.strokeColorHex)
            val strokeSolid = parseHexColor(joy.strokeColorHex, Color.rgb(208, 208, 208))
            val strokeScale = if (strokeHasAlpha) joyAlpha else (0.82f * joyAlpha)
            strokePaint.color = applyAlphaFactor(strokeSolid, (strokeScale + if (isThisActive) 0.15f else 0f).coerceIn(0f, 1f))
            strokePaint.strokeWidth = dpToPx(1.8f)
            canvas.drawCircle(cx, cy, radius - strokePaint.strokeWidth * 0.5f, strokePaint)

            val dzRadius = radius * joy.deadzoneFraction.coerceIn(0.05f, 0.45f)
            strokePaint.color = applyAlphaFactor(strokeSolid, (0.28f * joyAlpha).coerceIn(0f, 1f))
            strokePaint.strokeWidth = dpToPx(1f)
            canvas.drawCircle(cx, cy, dzRadius, strokePaint)

            if (joy.forwardSprintLock) {
                val lockY = cy - radius * joy.sprintLockThreshold.coerceIn(0.5f, 0.98f)
                val lockColor = if (isThisActive && joystickSprintLocked) {
                    Color.rgb(255, 255, 255)
                } else {
                    strokeSolid
                }
                fillPaint.color = applyAlphaFactor(lockColor, (if (isThisActive && joystickSprintLocked) 0.95f else 0.45f) * joyAlpha)
                canvas.drawCircle(cx, lockY, dpToPx(if (isThisActive && joystickSprintLocked) 4.5f else 3f), fillPaint)
            }

            val knobRadius = radius * joy.knobScale.coerceIn(0.22f, 0.65f)
            val knobX = cx + if (isThisActive) joystickKnobOffsetX else 0f
            val knobY = cy + if (isThisActive) joystickKnobOffsetY else 0f
            val knobSolid = if (isThisActive && joystickSprintLocked) {
                Color.rgb(255, 255, 255)
            } else {
                parseHexColor(joy.knobColorHex, Color.rgb(240, 240, 240))
            }
            fillPaint.color = applyAlphaFactor(knobSolid, (0.82f * joyAlpha).coerceIn(0f, 1f))
            canvas.drawCircle(knobX, knobY, knobRadius, fillPaint)

            strokePaint.color = applyAlphaFactor(Color.WHITE, (0.65f * joyAlpha).coerceIn(0f, 1f))
            strokePaint.strokeWidth = dpToPx(1.4f)
            canvas.drawCircle(knobX, knobY, knobRadius - strokePaint.strokeWidth * 0.5f, strokePaint)
        }
    }

    private fun drawFloatingDiamondButton(canvas: Canvas) {
        computeFabBounds(fabRect)
        val radius = fabRect.width() * 0.38f
        fabShadowRect.set(fabRect)
        val shadowRect = fabShadowRect
        shadowRect.offset(0f, dpToPx(2.5f))
        fillPaint.color = Color.argb(110, 0, 0, 0)
        canvas.drawRoundRect(shadowRect, radius, radius, fillPaint)

        fabFillPaint.color = Color.argb(238, 11, 11, 15)
        fabStrokePaint.color = Color.argb(240, 200, 200, 210)
        fabStrokePaint.strokeWidth = dpToPx(1.5f)
        canvas.drawRoundRect(fabRect, radius, radius, fabFillPaint)
        canvas.drawRoundRect(fabRect, radius, radius, fabStrokePaint)

        val cx = fabRect.centerX()
        val cy = fabRect.centerY()
        val outer = fabRect.width() * 0.26f
        val inner = outer * 0.42f
        diamondGlyphPath.reset()
        diamondGlyphPath.moveTo(cx, cy - outer)
        diamondGlyphPath.quadTo(cx + inner * 0.35f, cy - inner * 0.35f, cx + outer, cy)
        diamondGlyphPath.quadTo(cx + inner * 0.35f, cy + inner * 0.35f, cx, cy + outer)
        diamondGlyphPath.quadTo(cx - inner * 0.35f, cy + inner * 0.35f, cx - outer, cy)
        diamondGlyphPath.quadTo(cx - inner * 0.35f, cy - inner * 0.35f, cx, cy - outer)
        diamondGlyphPath.close()
        fillPaint.color = Color.rgb(255, 255, 255)
        canvas.drawPath(diamondGlyphPath, fillPaint)
    }

    private fun drawVirtualMouseCursor(canvas: Canvas, x: Float, y: Float) {
        val sizeScale = (globalSettings.pointerSizePercent / 100f).coerceIn(0.5f, 2.5f)
        val opacityFrac = (globalSettings.pointerOpacityPercent / 100f).coerceIn(0.15f, 1f)
        val baseColor = parseHexColor(globalSettings.pointerColorHex, Color.WHITE)
        val activeColor = if (cursorClicking) Color.rgb(224, 224, 224) else baseColor
        val fillColor = applyAlphaFactor(activeColor, opacityFrac)
        val outlineColor = applyAlphaFactor(Color.rgb(8, 8, 8), opacityFrac)

        val style = globalSettings.pointerStyle
        when {
            style.equals("custom_png", ignoreCase = true) -> {
                val bmp = resolveCustomPointerBitmap(globalSettings.customPointerPath)
                if (bmp != null) {
                    val targetPx = dpToPx(24f) * sizeScale
                    val aspect = if (bmp.height > 0) bmp.width.toFloat() / bmp.height.toFloat() else 1f
                    val drawW = if (aspect >= 1f) targetPx else targetPx * aspect
                    val drawH = if (aspect >= 1f) targetPx / aspect else targetPx
                    customPointerDestRect.set(
                        x - drawW * 0.5f,
                        y - drawH * 0.5f,
                        x + drawW * 0.5f,
                        y + drawH * 0.5f,
                    )
                    customPointerPaint.isFilterBitmap = false
                    customPointerPaint.isAntiAlias = false
                    customPointerPaint.alpha = (opacityFrac * 255f).toInt().coerceIn(25, 255)
                    canvas.drawBitmap(bmp, null, customPointerDestRect, customPointerPaint)
                    return
                }
                drawPixelCrosshairPointer(canvas, x, y, sizeScale, fillColor, outlineColor)
            }
            style.equals("classic_arrow", ignoreCase = true) -> {
                val s = dpToPx(1.18f) * sizeScale
                val shadowOffset = 1.8f * s
                cursorPath.reset()
                cursorPath.moveTo(x, y)
                cursorPath.lineTo(x, y + 20f * s)
                cursorPath.lineTo(x + 5.0f * s, y + 15.5f * s)
                cursorPath.lineTo(x + 8.5f * s, y + 23.2f * s)
                cursorPath.lineTo(x + 11.6f * s, y + 21.6f * s)
                cursorPath.lineTo(x + 8.1f * s, y + 13.9f * s)
                cursorPath.lineTo(x + 14.4f * s, y + 13.9f * s)
                cursorPath.close()

                cursorShadowPath.set(cursorPath)
                cursorShadowPath.offset(shadowOffset, shadowOffset)
                cursorShadowPaint.color = applyAlphaFactor(Color.BLACK, 0.48f * opacityFrac)
                canvas.drawPath(cursorShadowPath, cursorShadowPaint)

                cursorOutlinePaint.color = outlineColor
                cursorOutlinePaint.strokeWidth = 2.6f * s
                canvas.drawPath(cursorPath, cursorOutlinePaint)

                cursorFillPaint.color = fillColor
                canvas.drawPath(cursorPath, cursorFillPaint)

                if (cursorClicking) {
                    cursorRingPaint.color = applyAlphaFactor(Color.WHITE, 0.85f * opacityFrac)
                    cursorRingPaint.strokeWidth = 1.8f * s
                    canvas.drawCircle(x, y, 5.5f * s, cursorRingPaint)
                }
            }
            style.equals("minecraft_cross", ignoreCase = true) -> {
                val px = max(1f, dpToPx(1.5f) * sizeScale)
                val halfLen = 6f * px
                val halfThick = 1f * px
                val border = px
                val sx = kotlin.math.floor(x)
                val sy = kotlin.math.floor(y)

                pixelPointerFillPaint.isAntiAlias = false
                pixelPointerFillPaint.color = outlineColor
                canvas.drawRect(sx - halfLen - border, sy - halfThick - border, sx + halfLen + border, sy + halfThick + border, pixelPointerFillPaint)
                canvas.drawRect(sx - halfThick - border, sy - halfLen - border, sx + halfThick + border, sy + halfLen + border, pixelPointerFillPaint)

                pixelPointerFillPaint.color = fillColor
                canvas.drawRect(sx - halfLen, sy - halfThick, sx + halfLen, sy + halfThick, pixelPointerFillPaint)
                canvas.drawRect(sx - halfThick, sy - halfLen, sx + halfThick, sy + halfLen, pixelPointerFillPaint)
            }
            style.equals("dot_ring", ignoreCase = true) -> {
                val s = dpToPx(1f) * sizeScale
                val outerR = (if (cursorClicking) 9.5f else 7.5f) * s
                val dotR = 2.2f * s
                cursorOutlinePaint.color = outlineColor
                cursorOutlinePaint.strokeWidth = 3.2f * s
                canvas.drawCircle(x, y, outerR, cursorOutlinePaint)

                cursorRingPaint.color = fillColor
                cursorRingPaint.strokeWidth = 1.6f * s
                canvas.drawCircle(x, y, outerR, cursorRingPaint)

                cursorFillPaint.color = outlineColor
                canvas.drawCircle(x, y, dotR + s, cursorFillPaint)
                cursorFillPaint.color = fillColor
                canvas.drawCircle(x, y, dotR, cursorFillPaint)
            }
            else -> {
                drawPixelCrosshairPointer(canvas, x, y, sizeScale, fillColor, outlineColor)
            }
        }
    }

    private fun drawPixelCrosshairPointer(
        canvas: Canvas,
        x: Float,
        y: Float,
        sizeScale: Float,
        fillColor: Int,
        outlineColor: Int,
    ) {
        val px = max(1f, dpToPx(1.4f) * sizeScale)
        val sx = kotlin.math.floor(x)
        val sy = kotlin.math.floor(y)
        val ringR = (if (cursorClicking) 4.2f else 3.5f) * px
        val armStart = 4.5f * px
        val armEnd = 9.0f * px
        val halfArm = 0.75f * px
        val border = 0.85f * px

        pixelPointerFillPaint.isAntiAlias = false
        pixelPointerStrokePaint.isAntiAlias = false

        pixelPointerStrokePaint.color = outlineColor
        pixelPointerStrokePaint.strokeWidth = 3.0f * px
        canvas.drawCircle(sx, sy, ringR, pixelPointerStrokePaint)

        pixelPointerFillPaint.color = outlineColor
        canvas.drawRect(sx - halfArm - border, sy - armEnd - border, sx + halfArm + border, sy - armStart + border, pixelPointerFillPaint)
        canvas.drawRect(sx - halfArm - border, sy + armStart - border, sx + halfArm + border, sy + armEnd + border, pixelPointerFillPaint)
        canvas.drawRect(sx - armEnd - border, sy - halfArm - border, sx - armStart + border, sy + halfArm + border, pixelPointerFillPaint)
        canvas.drawRect(sx + armStart - border, sy - halfArm - border, sx + armEnd + border, sy + halfArm + border, pixelPointerFillPaint)

        pixelPointerStrokePaint.color = fillColor
        pixelPointerStrokePaint.strokeWidth = 1.4f * px
        canvas.drawCircle(sx, sy, ringR, pixelPointerStrokePaint)

        pixelPointerFillPaint.color = fillColor
        canvas.drawRect(sx - halfArm, sy - armEnd, sx + halfArm, sy - armStart, pixelPointerFillPaint)
        canvas.drawRect(sx - halfArm, sy + armStart, sx + halfArm, sy + armEnd, pixelPointerFillPaint)
        canvas.drawRect(sx - armEnd, sy - halfArm, sx - armStart, sy + halfArm, pixelPointerFillPaint)
        canvas.drawRect(sx + armStart, sy - halfArm, sx + armEnd, sy + halfArm, pixelPointerFillPaint)
    }

    private fun computeCornerRadii(btn: TouchButtonElement, minSide: Float): FloatArray {
        val tlPct: Int
        val trPct: Int
        val brPct: Int
        val blPct: Int
        when (btn.shapePreset) {
            ButtonShapePreset.SHARP -> {
                tlPct = 0; trPct = 0; brPct = 0; blPct = 0
            }
            ButtonShapePreset.PILL -> {
                tlPct = 100; trPct = 100; brPct = 100; blPct = 100
            }
            ButtonShapePreset.ROUNDED,
            ButtonShapePreset.SQUIRCLE,
            ButtonShapePreset.CUT_CORNER,
            -> {
                tlPct = btn.cornerTopLeftPercent
                trPct = btn.cornerTopRightPercent
                brPct = btn.cornerBottomRightPercent
                blPct = btn.cornerBottomLeftPercent
            }
        }
        val half = minSide * 0.5f
        val tl = ((tlPct.coerceIn(0, 100) / 100f) * minSide).coerceAtMost(half)
        val tr = ((trPct.coerceIn(0, 100) / 100f) * minSide).coerceAtMost(half)
        val br = ((brPct.coerceIn(0, 100) / 100f) * minSide).coerceAtMost(half)
        val bl = ((blPct.coerceIn(0, 100) / 100f) * minSide).coerceAtMost(half)
        cornerRadii[0] = tl
        cornerRadii[1] = tl
        cornerRadii[2] = tr
        cornerRadii[3] = tr
        cornerRadii[4] = br
        cornerRadii[5] = br
        cornerRadii[6] = bl
        cornerRadii[7] = bl
        return cornerRadii
    }

    private fun findButtonAt(x: Float, y: Float): TouchButtonElement? {
        for (i in layout.buttons.indices.reversed()) {
            val btn = layout.buttons[i]
            if (!isButtonVisibleNow(btn, lastCapturedState)) {
                continue
            }
            computeButtonBounds(btn, buttonRect)
            if (buttonRect.contains(x, y)) {
                return btn
            }
        }
        return null
    }

    private fun isHardwareMouseMotionEvent(event: MotionEvent): Boolean {
        val evSrc = event.source
        return (evSrc and InputDevice.SOURCE_MOUSE) == InputDevice.SOURCE_MOUSE ||
            (evSrc and InputDevice.SOURCE_MOUSE_RELATIVE) == InputDevice.SOURCE_MOUSE_RELATIVE ||
            (event.pointerCount > 0 && event.getToolType(event.actionIndex) == MotionEvent.TOOL_TYPE_MOUSE)
    }

    override fun onCapturedPointerEvent(event: MotionEvent): Boolean {
        if (onCapturedPointerEventCallback?.invoke(event) == true) {
            return true
        }
        return super.onCapturedPointerEvent(event)
    }

    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if (isHardwareMouseMotionEvent(event) && onHardwareMouseEvent?.invoke(event) == true) {
            return true
        }
        return super.onGenericMotionEvent(event)
    }

    override fun onHoverEvent(event: MotionEvent): Boolean {
        if (isHardwareMouseMotionEvent(event) && onHardwareMouseEvent?.invoke(event) == true) {
            return true
        }
        return super.onHoverEvent(event)
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (!HorizonNativeBridge.isGameLoaded() && !HorizonNativeBridge.isBootDrawn()) {
            // Consume touches during early boot/pipeline compilation so events never leak.
            return true
        }
        if (isHardwareMouseMotionEvent(event) && onHardwareMouseEvent?.invoke(event) == true) {
            return true
        }

        val action = event.actionMasked
        if (action == MotionEvent.ACTION_DOWN) {
            // Request unbuffered touch delivery to eliminate Android VSync input batching delay.
            runCatching { requestUnbufferedDispatch(event) }
        }
        val captured = if (action == MotionEvent.ACTION_MOVE) {
            lastCapturedState
        } else {
            syncCaptureTransition()
        }
        val index = event.actionIndex
        val pointerId = event.getPointerId(index)
        val dpiNorm = (2.0f / resources.displayMetrics.density.coerceAtLeast(0.75f)).coerceIn(0.6f, 2.2f)
        val sensitivity = (globalSettings.sensitivityPercent / 100f).coerceIn(0.1f, 3.0f) * 0.68f * dpiNorm
        val invertSign = if (globalSettings.invertedY) -1f else 1f
        val tapSlopPx = dpToPx(12f)
        val virtualMouseTapSlopPx = dpToPx(18f)
        val menuDragSlopPx = dpToPx(8f)
        val scrollRatioPx = dpToPx(14f).coerceAtLeast(1f)

        when (action) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val x = event.getX(index)
                val y = event.getY(index)
                pointerDownX[pointerId] = x
                pointerDownY[pointerId] = y
                pointerDownTime[pointerId] = System.currentTimeMillis()
                pointerLastX[pointerId] = x
                pointerLastY[pointerId] = y

                computeFabBounds(fabRect)
                if (fabPointerId == MotionEvent.INVALID_POINTER_ID && fabRect.contains(x, y)) {
                    fabPointerId = pointerId
                    fabDragging = false
                    invalidate()
                    return true
                }

                if (hardwareControlsHidden) {
                    setHardwareControlsHidden(false)
                    onTouchWhileHardwareHidden?.invoke()
                }

                if (joystickPointerId == MotionEvent.INVALID_POINTER_ID) {
                    val hitJoy = findJoystickAt(x, y, captured)
                    if (hitJoy != null) {
                        joystickPointerId = pointerId
                        activeJoystickId = hitJoy.id
                        joystickSprintLocked = false
                        updateJoystickFromTouch(hitJoy, x, y)
                        invalidate()
                        return true
                    }
                }

                val hit = findButtonAt(x, y)
                if (hit != null) {
                    pointerOwnedButton[pointerId] = hit.id
                    onButtonTouchDown(hit, captured)
                    val allowPassThrough = (hit.passThrough && (captured || virtualMouseEnabled)) ||
                        (!captured && virtualMouseEnabled && buttonIsMouseClick(hit))
                    if (allowPassThrough) {
                        pointerPassThroughCamera.add(pointerId)
                        pointerPassThroughDragActive.remove(pointerId)
                        if (activeCameraPointerId == MotionEvent.INVALID_POINTER_ID) {
                            activeCameraPointerId = pointerId
                        }
                    }
                    invalidate()
                } else {
                    pointerBackgroundCamera.add(pointerId)
                    if (activeCameraPointerId == MotionEvent.INVALID_POINTER_ID) {
                        activeCameraPointerId = pointerId
                    }
                    if (captured) {
                        centerCursor()
                        val viewH = height.coerceAtLeast(1).toFloat()
                        if (y >= viewH * 0.80f) {
                            val gx = mapToGameX(x)
                            val gy = mapToGameY(y)
                            pointerSentCapturedDown.add(pointerId)
                            HorizonNativeBridge.sendTouch(0, gx, gy, 0f, 0f)
                        } else if (globalSettings.tapGesturesEnabled &&
                            tapGesturePointerId == MotionEvent.INVALID_POINTER_ID
                        ) {
                            tapGesturePointerId = pointerId
                            tapGestureHoldActive = false
                            removeCallbacks(tapGestureLongPressRunnable)
                            postDelayed(tapGestureLongPressRunnable, 180L)
                        }
                    } else if (virtualMouseEnabled) {
                    } else if (pointerId == activeCameraPointerId) {
                        cursorX = x
                        cursorY = y
                        pointerMenuGestureMode[pointerId] = MENU_GESTURE_PENDING
                        val gx = mapToGameX(x)
                        val gy = mapToGameY(y)
                        HorizonNativeBridge.sendCursorPos(gx, gy)
                    }
                }
            }

            MotionEvent.ACTION_MOVE -> {
                val histSize = event.historySize
                for (i in 0 until event.pointerCount) {
                    val pid = event.getPointerId(i)
                    val x = event.getX(i)
                    val y = event.getY(i)
                    if (pid == fabPointerId) {
                        val downX = pointerDownX[pid] ?: x
                        val downY = pointerDownY[pid] ?: y
                        if (!fabDragging && hypot((x - downX).toDouble(), (y - downY).toDouble()).toFloat() > tapSlopPx) {
                            fabDragging = true
                        }
                        if (fabDragging && width > 0 && height > 0) {
                            fabNormX = (x / width.toFloat()).coerceIn(0.05f, 0.95f)
                            fabNormY = (y / layoutHeightPx().coerceAtLeast(1).toFloat()).coerceIn(0.05f, 0.95f)
                            invalidate()
                        }
                        pointerLastX[pid] = x
                        pointerLastY[pid] = y
                        continue
                    }

                    if (pid == joystickPointerId) {
                        val activeJoy = layout.joysticks.firstOrNull { it.id == activeJoystickId }
                        if (activeJoy != null) {
                            updateJoystickFromTouch(activeJoy, x, y)
                            val dx = x - lastJoyDrawX
                            val dy = y - lastJoyDrawY
                            if (lastJoyDrawX.isNaN() || dx * dx + dy * dy >= 2.25f) {
                                lastJoyDrawX = x
                                lastJoyDrawY = y
                                invalidate()
                            }
                        }
                        pointerLastX[pid] = x
                        pointerLastY[pid] = y
                        continue
                    }

                    var prevX = pointerLastX[pid] ?: x
                    var prevY = pointerLastY[pid] ?: y
                    var accDx = 0f
                    var accDy = 0f
                    for (h in 0 until histSize) {
                        val hx = event.getHistoricalX(i, h)
                        val hy = event.getHistoricalY(i, h)
                        accDx += (hx - prevX)
                        accDy += (hy - prevY)
                        prevX = hx
                        prevY = hy
                    }
                    accDx += (x - prevX)
                    accDy += (y - prevY)
                    pointerLastX[pid] = x
                    pointerLastY[pid] = y

                    val dx = accDx * sensitivity
                    val dy = accDy * sensitivity * invertSign

                    val ownedId = pointerOwnedButton[pid]
                    if (ownedId != null) {
                        val ownedBtn = layout.buttons.firstOrNull { it.id == ownedId }
                        if (ownedBtn != null && ownedBtn.swipe) {
                            val hovered = findButtonAt(x, y)
                            if (hovered != null && hovered.id != ownedBtn.id && hovered.swipe) {
                                val stillHeldByOther = pointerOwnedButton.any { (otherPid, btnId) ->
                                    otherPid != pid && btnId == ownedBtn.id
                                }
                                if (!stillHeldByOther) {
                                    onButtonTouchUp(ownedBtn, captured)
                                }
                                pointerOwnedButton[pid] = hovered.id
                                onButtonTouchDown(hovered, captured)
                                invalidate()
                            }
                        }
                        if (pointerPassThroughCamera.contains(pid) && (captured || virtualMouseEnabled) && (accDx != 0f || accDy != 0f)) {
                            if (activeCameraPointerId == MotionEvent.INVALID_POINTER_ID) {
                                activeCameraPointerId = pid
                            }
                            if (pid == activeCameraPointerId) {
                                val passSlopPx = dpToPx(2f)
                                val startX = pointerDownX[pid] ?: x
                                val startY = pointerDownY[pid] ?: y
                                if (pointerPassThroughDragActive.contains(pid) ||
                                    hypot((x - startX).toDouble(), (y - startY).toDouble()).toFloat() > passSlopPx
                                ) {
                                    pointerPassThroughDragActive.add(pid)
                                    if (captured) {
                                        HorizonNativeBridge.sendCursorDelta(dx, dy)
                                    } else if (virtualMouseEnabled) {
                                        val mouseScale = (globalSettings.sensitivityPercent / 100f).coerceIn(0.15f, 3.0f)
                                        val speedScale = (globalSettings.pointerSpeedPercent / 100f).coerceIn(0.3f, 2.5f)
                                        moveVirtualCursorBy(accDx * mouseScale * speedScale, accDy * mouseScale * speedScale)
                                    }
                                }
                            }
                        }
                    } else if (pointerBackgroundCamera.contains(pid)) {
                        if (captured) {
                            if (pid == tapGesturePointerId && !tapGestureHoldActive) {
                                val startX = pointerDownX[pid] ?: x
                                val startY = pointerDownY[pid] ?: y
                                if (hypot((x - startX).toDouble(), (y - startY).toDouble()).toFloat() > tapSlopPx) {
                                    removeCallbacks(tapGestureLongPressRunnable)
                                    tapGesturePointerId = MotionEvent.INVALID_POINTER_ID
                                }
                            }
                            if (activeCameraPointerId == MotionEvent.INVALID_POINTER_ID) {
                                activeCameraPointerId = pid
                            }
                            val allowCamDelta = if (pointerSentCapturedDown.contains(pid)) {
                                val startX = pointerDownX[pid] ?: x
                                val startY = pointerDownY[pid] ?: y
                                hypot((x - startX).toDouble(), (y - startY).toDouble()).toFloat() > tapSlopPx
                            } else {
                                true
                            }
                            if (allowCamDelta && pid == activeCameraPointerId && (accDx != 0f || accDy != 0f)) {
                                HorizonNativeBridge.sendCursorDelta(dx, dy)
                            }
                        } else if (virtualMouseEnabled) {
                            if (activeCameraPointerId == MotionEvent.INVALID_POINTER_ID || !pointerBackgroundCamera.contains(activeCameraPointerId)) {
                                activeCameraPointerId = pid
                            }
                            if (pid == activeCameraPointerId && (accDx != 0f || accDy != 0f)) {
                                val mouseScale = (globalSettings.sensitivityPercent / 100f).coerceIn(0.15f, 3.0f)
                                val speedScale = (globalSettings.pointerSpeedPercent / 100f).coerceIn(0.3f, 2.5f); moveVirtualCursorBy(accDx * mouseScale * speedScale, accDy * mouseScale * speedScale)
                            }
                        } else if (pid == activeCameraPointerId && pointerMenuGestureMode.containsKey(pid)) {
                            cursorX = x
                            cursorY = y
                            val startX = pointerDownX[pid] ?: x
                            val startY = pointerDownY[pid] ?: y
                            val totalDx = x - startX
                            val totalDy = y - startY
                            val mode = pointerMenuGestureMode[pid] ?: MENU_GESTURE_PENDING
                            val gx = mapToGameX(x)
                            val gy = mapToGameY(y)
                            val gStartX = mapToGameX(startX)
                            val gStartY = mapToGameY(startY)
                            when (mode) {
                                MENU_GESTURE_PENDING -> {
                                    HorizonNativeBridge.sendCursorPos(gx, gy)
                                    if (hypot(totalDx.toDouble(), totalDy.toDouble()).toFloat() > menuDragSlopPx) {
                                        if (abs(totalDy) >= abs(totalDx) * 1.15f) {
                                            pointerMenuGestureMode[pid] = MENU_GESTURE_SCROLL
                                            HorizonNativeBridge.sendCursorPos(gStartX, gStartY)
                                            HorizonNativeBridge.sendScroll(0f, totalDy / scrollRatioPx)
                                        } else {
                                            pointerMenuGestureMode[pid] = MENU_GESTURE_DRAG
                                            HorizonNativeBridge.sendTouch(0, gStartX, gStartY, 0f, 0f)
                                            HorizonNativeBridge.sendTouch(1, gx, gy, accDx, accDy)
                                        }
                                    }
                                }
                                MENU_GESTURE_SCROLL -> {
                                    if (accDy != 0f) {
                                        HorizonNativeBridge.sendCursorPos(gx, gy)
                                        HorizonNativeBridge.sendScroll(0f, accDy / scrollRatioPx)
                                    }
                                }
                                MENU_GESTURE_DRAG -> {
                                    HorizonNativeBridge.sendTouch(1, gx, gy, accDx, accDy)
                                }
                            }
                        }
                    }
                }
            }

            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                val x = event.getX(index)
                val y = event.getY(index)
                val downX = pointerDownX.remove(pointerId) ?: x
                val downY = pointerDownY.remove(pointerId) ?: y
                val downTime = pointerDownTime.remove(pointerId) ?: 0L
                val ownedId = pointerOwnedButton.remove(pointerId)
                val menuMode = pointerMenuGestureMode.remove(pointerId)
                val hadCapturedDown = pointerSentCapturedDown.remove(pointerId)
                pointerPassThroughCamera.remove(pointerId)
                pointerPassThroughDragActive.remove(pointerId)
                pointerLastX.remove(pointerId)
                pointerLastY.remove(pointerId)

                if (pointerId == fabPointerId) {
                    fabPointerId = MotionEvent.INVALID_POINTER_ID
                    val wasDragging = fabDragging
                    fabDragging = false
                    if (!wasDragging) {
                        onOpenQuickSettings()
                    }
                    invalidate()
                    return true
                }

                if (pointerId == joystickPointerId) {
                    joystickPointerId = MotionEvent.INVALID_POINTER_ID
                    if (joystickSprintLocked) {
                        val activeJoy = layout.joysticks.firstOrNull { it.id == activeJoystickId }
                        if (activeJoy != null) {
                            val r = joystickRadiusPx(activeJoy)
                            val maxTravel = r * (1f - activeJoy.knobScale.coerceIn(0.22f, 0.65f) * 0.5f)
                            joystickKnobOffsetX = 0f
                            joystickKnobOffsetY = -maxTravel
                            applyJoystickKeys(setOf("w", "lctrl"))
                        } else {
                            releaseJoystickInputs()
                        }
                    } else {
                        releaseJoystickInputs()
                    }
                    invalidate()
                    return true
                }

                if (activeCameraPointerId == pointerId) {
                    val nextCam = pointerBackgroundCamera.firstOrNull { it != pointerId }
                        ?: pointerPassThroughCamera.firstOrNull { it != pointerId }
                        ?: MotionEvent.INVALID_POINTER_ID
                    activeCameraPointerId = nextCam
                    if (nextCam != MotionEvent.INVALID_POINTER_ID) {
                        val nextIdx = event.findPointerIndex(nextCam)
                        if (nextIdx >= 0) {
                            pointerLastX[nextCam] = event.getX(nextIdx)
                            pointerLastY[nextCam] = event.getY(nextIdx)
                        }
                    }
                }

                if (ownedId != null) {
                    val stillHeldByOtherPointer = pointerOwnedButton.containsValue(ownedId)
                    if (!stillHeldByOtherPointer) {
                        layout.buttons.firstOrNull { it.id == ownedId }?.let { onButtonTouchUp(it, captured) }
                    }
                    invalidate()
                } else if (pointerBackgroundCamera.remove(pointerId)) {
                    val wasTapGesturePtr = (pointerId == tapGesturePointerId)
                    var wasTapHold = false
                    if (wasTapGesturePtr) {
                        removeCallbacks(tapGestureLongPressRunnable)
                        wasTapHold = tapGestureHoldActive
                        tapGestureHoldActive = false
                        tapGesturePointerId = MotionEvent.INVALID_POINTER_ID
                    }
                    if (captured) {
                        val gx = mapToGameX(x)
                        val gy = mapToGameY(y)
                        val gDownX = mapToGameX(downX)
                        val gDownY = mapToGameY(downY)
                        if (wasTapHold) {
                            HorizonNativeBridge.sendMouseButton(0, false)
                        } else if (hadCapturedDown) {
                            HorizonNativeBridge.sendTouch(2, gx, gy, 0f, 0f)
                        } else {
                            val totalMove = hypot((x - downX).toDouble(), (y - downY).toDouble()).toFloat()
                            val elapsed = System.currentTimeMillis() - downTime
                            if (totalMove <= tapSlopPx && elapsed <= 260L && action != MotionEvent.ACTION_CANCEL) {
                                if (globalSettings.tapGesturesEnabled && wasTapGesturePtr) {
                                    HorizonNativeBridge.sendMouseButton(1, true)
                                    postDelayed({ HorizonNativeBridge.sendMouseButton(1, false) }, 35L)
                                } else {
                                    HorizonNativeBridge.sendTouch(0, gDownX, gDownY, 0f, 0f)
                                    HorizonNativeBridge.sendTouch(2, gDownX, gDownY, 0f, 0f)
                                }
                            }
                        }
                    } else if (wasTapHold) {
                        HorizonNativeBridge.sendMouseButton(0, false)
                    } else {
                        if (virtualMouseEnabled) {
                            val totalMove = hypot((x - downX).toDouble(), (y - downY).toDouble()).toFloat()
                            val elapsed = System.currentTimeMillis() - downTime
                            if (totalMove <= virtualMouseTapSlopPx && elapsed <= 350L) {
                                cursorClicking = true
                                removeCallbacks(cursorClickResetRunnable)
                                postDelayed(cursorClickResetRunnable, 110L)
                                HorizonNativeBridge.sendMouseButton(0, true)
                                HorizonNativeBridge.sendMouseButton(0, false)
                                invalidate()
                            }
                        } else {
                            val gx = mapToGameX(x)
                            val gy = mapToGameY(y)
                            val gDownX = mapToGameX(downX)
                            val gDownY = mapToGameY(downY)
                            when (menuMode) {
                                MENU_GESTURE_PENDING -> {
                                    HorizonNativeBridge.sendCursorPos(gDownX, gDownY)
                                    HorizonNativeBridge.sendTouch(0, gDownX, gDownY, 0f, 0f)
                                    HorizonNativeBridge.sendTouch(2, gDownX, gDownY, 0f, 0f)
                                }
                                MENU_GESTURE_DRAG -> {
                                    HorizonNativeBridge.sendTouch(2, gx, gy, 0f, 0f)
                                }
                                MENU_GESTURE_SCROLL, null -> {}
                            }
                        }
                    }
                }
            }

            MotionEvent.ACTION_CANCEL -> {
                releaseAllActiveInputs()
                invalidate()
            }
        }
        return true
    }

    private fun applyJoystickKeys(desiredKeys: Set<String>) {
        for (key in activeJoystickKeys.toList()) {
            if (key !in desiredKeys) {
                HorizonNativeBridge.sendKey(key, false)
                activeJoystickKeys.remove(key)
            }
        }
        for (key in desiredKeys) {
            if (activeJoystickKeys.add(key)) {
                HorizonNativeBridge.sendKey(key, true)
            }
        }
    }

    private fun updateJoystickFromTouch(joy: TouchJoystickElement, x: Float, y: Float) {
        val radius = joystickRadiusPx(joy).coerceAtLeast(1f)
        val cx = joystickCenterX(joy, radius)
        val cy = joystickCenterY(joy, radius)
        val dx = x - cx
        val dy = y - cy
        val dist = hypot(dx.toDouble(), dy.toDouble()).toFloat()
        val maxTravel = radius * (1f - joy.knobScale.coerceIn(0.22f, 0.65f) * 0.5f)
        if (dist > maxTravel && dist > 0.001f) {
            joystickKnobOffsetX = (dx / dist) * maxTravel
            joystickKnobOffsetY = (dy / dist) * maxTravel
        } else {
            joystickKnobOffsetX = dx
            joystickKnobOffsetY = dy
        }

        val deadzonePx = radius * joy.deadzoneFraction.coerceIn(0.05f, 0.45f)
        val desired = mutableSetOf<String>()
        if (dist >= deadzonePx) {
            val angleDeg = Math.toDegrees(atan2(dy.toDouble(), dx.toDouble())).toFloat()
            if (angleDeg in -157.5f..-22.5f) {
                desired.add("w")
            }
            if (angleDeg in 22.5f..157.5f) {
                desired.add("s")
            }
            if (angleDeg in -67.5f..67.5f) {
                desired.add("d")
            }
            if (angleDeg <= -112.5f || angleDeg >= 112.5f) {
                desired.add("a")
            }

            if (joy.forwardSprintLock && "w" in desired && dist >= radius * joy.sprintLockThreshold.coerceIn(0.65f, 1.45f)) {
                joystickSprintLocked = true
                desired.add("lctrl")
            } else {
                joystickSprintLocked = false
            }
        } else {
            joystickSprintLocked = false
        }
        applyJoystickKeys(desired)
    }

    private fun releaseJoystickInputs() {
        applyJoystickKeys(emptySet())
        joystickPointerId = MotionEvent.INVALID_POINTER_ID
        activeJoystickId = null
        joystickKnobOffsetX = 0f
        joystickKnobOffsetY = 0f
        joystickSprintLocked = false
    }

    private fun moveVirtualCursorBy(dx: Float, dy: Float) {
        ensureCursorCentered()
        if (viewportRect.isEmpty) {
            updateViewportRect()
        }
        val w = width.coerceAtLeast(1).toFloat()
        val h = height.coerceAtLeast(1).toFloat()
        val constrained = viewportRect.width() > 1f && viewportRect.height() > 1f
        val minX = if (constrained) viewportRect.left else 0f
        val maxX = if (constrained) viewportRect.right else w
        val minY = if (constrained) viewportRect.top else 0f
        val maxY = if (constrained) viewportRect.bottom else h
        val nextX = (cursorX + dx).coerceIn(minX, maxX)
        val nextY = (cursorY + dy).coerceIn(minY, maxY)
        if (nextX == cursorX && nextY == cursorY) return
        cursorX = nextX
        cursorY = nextY
        // Instant 0-latency RenderThread GPU translation (zero onDraw / zero Vulkan swapchain lag)
        syncVirtualCursorView(captured = false)
        val gx = mapToGameX(cursorX)
        val gy = mapToGameY(cursorY)
        if (lastSentGameCursorX.isNaN() || gx != lastSentGameCursorX || gy != lastSentGameCursorY) {
            lastSentGameCursorX = gx
            lastSentGameCursorY = gy
            HorizonNativeBridge.sendCursorPos(gx, gy)
        }
    }

    fun moveVirtualCursorByHardware(dx: Float, dy: Float) {
        if (!virtualMouseEnabled) {
            virtualMouseEnabled = true
            HorizonNativeBridge.setVirtualMouse(true)
            syncToggleButtons("toggle_mouse", true)
            onVirtualMouseStateChanged?.invoke(true)
        }
        val speedScale = (globalSettings.pointerSpeedPercent / 100f).coerceIn(0.3f, 2.5f)
        moveVirtualCursorBy(dx * speedScale, dy * speedScale)
    }

    fun setCursorFromHardwarePos(rawX: Float, rawY: Float) {
        if (viewportRect.isEmpty) {
            updateViewportRect()
        }
        val w = width.coerceAtLeast(1).toFloat()
        val h = height.coerceAtLeast(1).toFloat()
        val constrained = viewportRect.width() > 1f && viewportRect.height() > 1f
        val minX = if (constrained) viewportRect.left else 0f
        val maxX = if (constrained) viewportRect.right else w
        val minY = if (constrained) viewportRect.top else 0f
        val maxY = if (constrained) viewportRect.bottom else h
        cursorX = rawX.coerceIn(minX, maxX)
        cursorY = rawY.coerceIn(minY, maxY)
        syncVirtualCursorView(captured = false)
        val gx = mapToGameX(cursorX)
        val gy = mapToGameY(cursorY)
        if (lastSentGameCursorX.isNaN() || gx != lastSentGameCursorX || gy != lastSentGameCursorY) {
            lastSentGameCursorX = gx
            lastSentGameCursorY = gy
            HorizonNativeBridge.sendCursorPos(gx, gy)
        }
    }

    private fun onButtonTouchDown(btn: TouchButtonElement, captured: Boolean) {
        if (buttonHasSpecial(btn, "toggle_mouse")) {
            virtualMouseEnabled = !virtualMouseEnabled
            HorizonNativeBridge.setVirtualMouse(virtualMouseEnabled)
            syncToggleButtons("toggle_mouse", virtualMouseEnabled)
            centerCursor()
            if (virtualMouseEnabled && !captured) {
                HorizonNativeBridge.sendCursorPos(mapToGameX(cursorX), mapToGameY(cursorY))
            }
            syncVirtualCursorView(captured)
            onVirtualMouseStateChanged?.invoke(virtualMouseEnabled)
            val otherSlots = btn.normalizedSlots().filter {
                it.isAssigned && !it.value.equals("toggle_mouse", ignoreCase = true)
            }
            if (otherSlots.isNotEmpty()) {
                dispatchSlotList(otherSlots, pressed = virtualMouseEnabled, captured = captured)
            }
            invalidate()
            return
        }

        if (buttonHasSpecial(btn, "toggle_hud_controls")) {
            hudControlsHidden = !hudControlsHidden
            HorizonNativeBridge.setHudHidden(hudControlsHidden)
            syncToggleButtons("toggle_hud_controls", hudControlsHidden)
            onHudHiddenStateChanged?.invoke(hudControlsHidden)
            invalidate()
            return
        }

        if (buttonHasSpecial(btn, "toggle_ime")) {
            onToggleKeyboard()
            invalidate()
            return
        }

        if (btn.toggleable) {
            val nowActive = if (toggledButtons.contains(btn.id)) {
                toggledButtons.remove(btn.id)
                false
            } else {
                toggledButtons.add(btn.id)
                true
            }
            dispatchButtonSlots(btn, pressed = nowActive, captured = captured)
        } else {
            if (activePressedButtons.add(btn.id)) {
                dispatchButtonSlots(btn, pressed = true, captured = captured)
            }
        }
        if (buttonOpensChatOrText(btn)) {
            onRequestKeyboard()
        }
    }

    private fun isJumpButton(btn: TouchButtonElement): Boolean {
        return btn.normalizedSlots().any { slot ->
            slot.isAssigned && slot.type == ControlEventType.KEYBOARD &&
                (slot.value.equals("space", ignoreCase = true) ||
                    slot.value.equals("key.keyboard.space", ignoreCase = true))
        }
    }

    private fun isSneakButton(btn: TouchButtonElement): Boolean {
        return btn.normalizedSlots().any { slot ->
            slot.isAssigned && slot.type == ControlEventType.KEYBOARD &&
                (slot.value.equals("lshift", ignoreCase = true) ||
                    slot.value.equals("shift", ignoreCase = true) ||
                    slot.value.equals("key.keyboard.left.shift", ignoreCase = true))
        }
    }

    fun updateRidingState(riding: Boolean) {
        if (wasRiding && !riding) {
            val captured = HorizonNativeBridge.isCursorCaptured()
            var changed = false
            for (btn in layout.buttons) {
                if (btn.toggleable && toggledButtons.contains(btn.id) && isSneakButton(btn)) {
                    toggledButtons.remove(btn.id)
                    dispatchButtonSlots(btn, pressed = false, captured = captured)
                    changed = true
                }
            }
            if (changed) {
                invalidate()
            }
        }
        wasRiding = riding
    }

    private fun onButtonTouchUp(btn: TouchButtonElement, captured: Boolean) {
        if (buttonHasSpecial(btn, "toggle_mouse") || buttonHasSpecial(btn, "toggle_hud_controls") || buttonHasSpecial(btn, "toggle_ime")) {
            return
        }
        if (!btn.toggleable) {
            if (activePressedButtons.remove(btn.id)) {
                dispatchButtonSlots(btn, pressed = false, captured = captured)
            }
        }
    }

    private fun dispatchButtonSlots(btn: TouchButtonElement, pressed: Boolean, captured: Boolean) {
        val ordered = btn.normalizedSlots().filter { it.isAssigned }
        if (isSequentialMacro(ordered)) {
            if (pressed) {
                runSequentialMacro(btn.id, ordered)
            } else if (btn.toggleable) {
                cancelMacroForButton(btn.id, captured)
            }
        } else {
            dispatchSlotList(ordered, pressed, captured)
        }
    }

    private fun runSequentialMacro(btnId: String, ordered: List<ControlEventSlot>) {
        cancelMacroForButton(btnId, HorizonNativeBridge.isCursorCaptured())
        val scheduled = mutableListOf<Runnable>()
        pendingMacroRunnables[btnId] = scheduled

        for ((index, slot) in ordered.withIndex()) {
            val pressDelayMs = index * MACRO_STEP_INTERVAL_MS
            val releaseDelayMs = pressDelayMs + MACRO_PULSE_HOLD_MS

            if (pressDelayMs == 0L) {
                activeMacroPressedSlots.getOrPut(btnId) { mutableListOf() }.add(slot)
                dispatchSingleSlot(slot, true, HorizonNativeBridge.isCursorCaptured())
            } else {
                val pressRunnable = object : Runnable {
                    override fun run() {
                        pendingMacroRunnables[btnId]?.let { list ->
                            list.remove(this)
                            if (list.isEmpty()) {
                                pendingMacroRunnables.remove(btnId)
                            }
                        }
                        activeMacroPressedSlots.getOrPut(btnId) { mutableListOf() }.add(slot)
                        dispatchSingleSlot(slot, true, HorizonNativeBridge.isCursorCaptured())
                    }
                }
                scheduled.add(pressRunnable)
                postDelayed(pressRunnable, pressDelayMs)
            }

            val releaseRunnable = object : Runnable {
                override fun run() {
                    pendingMacroRunnables[btnId]?.let { list ->
                        list.remove(this)
                        if (list.isEmpty()) {
                            pendingMacroRunnables.remove(btnId)
                        }
                    }
                    activeMacroPressedSlots[btnId]?.let { pressedList ->
                        pressedList.remove(slot)
                        if (pressedList.isEmpty()) {
                            activeMacroPressedSlots.remove(btnId)
                        }
                    }
                    dispatchSingleSlot(slot, false, HorizonNativeBridge.isCursorCaptured())
                }
            }
            scheduled.add(releaseRunnable)
            postDelayed(releaseRunnable, releaseDelayMs)
        }

        if (scheduled.isEmpty()) {
            pendingMacroRunnables.remove(btnId)
        }
    }

    private fun cancelMacroForButton(btnId: String, captured: Boolean) {
        pendingMacroRunnables.remove(btnId)?.forEach { runnable ->
            removeCallbacks(runnable)
        }
        activeMacroPressedSlots.remove(btnId)?.forEach { slot ->
            dispatchSingleSlot(slot, false, captured)
        }
    }

    private fun cancelAllMacros(captured: Boolean) {
        val runnablesToCancel = pendingMacroRunnables.values.flatten()
        pendingMacroRunnables.clear()
        for (runnable in runnablesToCancel) {
            removeCallbacks(runnable)
        }
        val slotsToRelease = activeMacroPressedSlots.values.flatten()
        activeMacroPressedSlots.clear()
        for (slot in slotsToRelease) {
            dispatchSingleSlot(slot, false, captured)
        }
    }

    private fun dispatchSlotList(ordered: List<ControlEventSlot>, pressed: Boolean, captured: Boolean) {
        for (slot in ordered) {
            dispatchSingleSlot(slot, pressed, captured)
        }
    }

    private fun dispatchSingleSlot(slot: ControlEventSlot, pressed: Boolean, captured: Boolean) {
        when (slot.type) {
            ControlEventType.KEYBOARD -> {
                val normKey = normalizeKeyName(slot.value)
                if (normKey.isNotEmpty()) {
                    HorizonNativeBridge.sendKey(normKey, pressed)
                }
            }
            ControlEventType.MOUSE -> {
                if (!captured && !virtualMouseEnabled) {
                    ensureCursorCentered()
                    HorizonNativeBridge.sendCursorPos(mapToGameX(cursorX), mapToGameY(cursorY))
                }
                when (slot.value.lowercase()) {
                    "mouse_left", "left", "lmb", "pri", "0", "key.mouse.left" -> {
                        cursorClicking = pressed
                        HorizonNativeBridge.sendMouseButton(0, pressed)
                        if (!captured) invalidate()
                    }
                    "mouse_right", "right", "rmb", "sec", "1", "key.mouse.right" -> {
                        cursorClicking = pressed
                        HorizonNativeBridge.sendMouseButton(1, pressed)
                        if (!captured) invalidate()
                    }
                    "mouse_middle", "middle", "mmb", "2", "key.mouse.middle" -> {
                        HorizonNativeBridge.sendMouseButton(2, pressed)
                    }
                    "scroll_up" -> if (pressed) HorizonNativeBridge.sendScroll(0f, 1f)
                    "scroll_down" -> if (pressed) HorizonNativeBridge.sendScroll(0f, -1f)
                    "toggle_mouse" -> if (pressed) {
                        setVirtualMouseActive(!virtualMouseEnabled)
                    }
                }
            }
            ControlEventType.SPECIAL -> {
                when (slot.value.lowercase()) {
                    "toggle_mouse" -> if (pressed) {
                        setVirtualMouseActive(!virtualMouseEnabled)
                    }
                    "toggle_hud_controls" -> if (pressed) {
                        setHudInvisibleActive(!hudControlsHidden)
                    }
                    "toggle_ime" -> if (pressed) {
                        onToggleKeyboard()
                    }
                    "chat_slash" -> {
                        HorizonNativeBridge.sendKey("slash", pressed)
                    }
                    "drop_stack" -> {
                        HorizonNativeBridge.sendKey("lctrl", pressed)
                        HorizonNativeBridge.sendKey("q", pressed)
                    }
                    "swap_offhand" -> {
                        HorizonNativeBridge.sendKey("f", pressed)
                    }
                    "hotbar_next" -> if (pressed) {
                        HorizonNativeBridge.sendScroll(0f, -1f)
                    }
                    "hotbar_prev" -> if (pressed) {
                        HorizonNativeBridge.sendScroll(0f, 1f)
                    }
                    "screenshot" -> {
                        HorizonNativeBridge.sendKey("f2", pressed)
                    }
                    "toggle_perspective" -> {
                        HorizonNativeBridge.sendKey("f5", pressed)
                    }
                    "toggle_debug" -> {
                        HorizonNativeBridge.sendKey("f3", pressed)
                    }
                }
            }
            ControlEventType.NONE -> {}
        }
    }

    private fun normalizeKeyName(raw: String): String {
        val lower = raw.trim().lowercase()
        return when (lower) {
            "digit0", "hotbar_0", "hotbar0" -> "0"
            "digit1", "hotbar_1", "hotbar1" -> "1"
            "digit2", "hotbar_2", "hotbar2" -> "2"
            "digit3", "hotbar_3", "hotbar3" -> "3"
            "digit4", "hotbar_4", "hotbar4" -> "4"
            "digit5", "hotbar_5", "hotbar5" -> "5"
            "digit6", "hotbar_6", "hotbar6" -> "6"
            "digit7", "hotbar_7", "hotbar7" -> "7"
            "digit8", "hotbar_8", "hotbar8" -> "8"
            "digit9", "hotbar_9", "hotbar9" -> "9"
            "spacebar" -> "space"
            "left_shift", "shift_left" -> "lshift"
            "right_shift" -> "rshift"
            "left_ctrl", "ctrl_left", "lcontrol" -> "lctrl"
            "right_ctrl", "rcontrol" -> "rctrl"
            "left_alt" -> "lalt"
            "right_alt" -> "ralt"
            else -> lower
        }
    }

    override fun onDetachedFromWindow() {
        removeCallbacks(cursorClickResetRunnable)
        runCatching { releaseAllActiveInputs(releaseToggles = true) }
        clearCustomPointerCache()
        parsedColorCache.clear()
        super.onDetachedFromWindow()
    }

    fun releaseAllActiveInputs(releaseToggles: Boolean = false) {
        val captured = HorizonNativeBridge.isCursorCaptured()
        cancelTapGestureHold()
        cancelAllMacros(captured)
        releaseJoystickInputs()
        for ((pid, mode) in pointerMenuGestureMode.entries.toList()) {
            if (mode == MENU_GESTURE_DRAG) {
                val lx = pointerLastX[pid] ?: cursorX
                val ly = pointerLastY[pid] ?: cursorY
                HorizonNativeBridge.sendTouch(2, mapToGameX(lx), mapToGameY(ly), 0f, 0f)
            }
        }
        for (id in activePressedButtons.toList()) {
            layout.buttons.firstOrNull { it.id == id }?.let { dispatchButtonSlots(it, pressed = false, captured = captured) }
        }
        activePressedButtons.clear()
        if (releaseToggles) {
            for (id in toggledButtons.toList()) {
                val btn = layout.buttons.firstOrNull { it.id == id } ?: continue
                if (!buttonHasSpecial(btn, "toggle_mouse") && !buttonHasSpecial(btn, "toggle_hud_controls") && !buttonHasSpecial(btn, "toggle_ime")) {
                    toggledButtons.remove(id)
                    dispatchButtonSlots(btn, pressed = false, captured = captured)
                }
            }
        }
        pointerOwnedButton.clear()
        pointerPassThroughCamera.clear()
        pointerPassThroughDragActive.clear()
        pointerBackgroundCamera.clear()
        pointerSentCapturedDown.clear()
        pointerDownX.clear()
        pointerDownY.clear()
        pointerDownTime.clear()
        pointerLastX.clear()
        pointerLastY.clear()
        pointerMenuGestureMode.clear()
        activeCameraPointerId = MotionEvent.INVALID_POINTER_ID
        fabPointerId = MotionEvent.INVALID_POINTER_ID
        fabDragging = false
        cursorClicking = false
    }

    companion object {
        private const val MENU_GESTURE_PENDING = 0
        private const val MENU_GESTURE_SCROLL = 1
        private const val MENU_GESTURE_DRAG = 2
        internal const val MACRO_STEP_INTERVAL_MS = 55L
        internal const val MACRO_PULSE_HOLD_MS = 25L

        private val HOTBAR_KEYBOARD_VALUES = setOf(
            "1", "2", "3", "4", "5", "6", "7", "8", "9",
            "digit1", "digit2", "digit3", "digit4", "digit5", "digit6", "digit7", "digit8", "digit9",
            "key.keyboard.1", "key.keyboard.2", "key.keyboard.3", "key.keyboard.4", "key.keyboard.5",
            "key.keyboard.6", "key.keyboard.7", "key.keyboard.8", "key.keyboard.9",
            "hotbar_1", "hotbar_2", "hotbar_3", "hotbar_4", "hotbar_5",
            "hotbar_6", "hotbar_7", "hotbar_8", "hotbar_9",
        )

        internal fun isSequentialMacro(ordered: List<ControlEventSlot>): Boolean {
            if (ordered.size < 2) return false
            var hasHotbar = false
            var hasMouseAction = false
            for (slot in ordered) {
                if (isHotbarSwitchSlot(slot)) {
                    hasHotbar = true
                } else if (slot.type == ControlEventType.MOUSE) {
                    hasMouseAction = true
                }
            }
            // Hotbar + attack/use swap macros (e.g. Key 4, LMB, Key 5, Key 4 for spear lunge swap)
            // must dispatch in the same tick so Minecraft's handleKeybinds processes hotbar slots
            // before LMB/RMB, matching vanilla Java and MojoLauncher.
            if (hasHotbar && hasMouseAction) {
                return false
            }
            val seen = HashSet<Pair<ControlEventType, String>>(ordered.size)
            var hotbarSwitchCount = 0
            for (slot in ordered) {
                val key = slot.type to slot.value.trim().lowercase()
                if (!seen.add(key)) {
                    return true
                }
                if (isHotbarSwitchSlot(slot)) {
                    hotbarSwitchCount += 1
                    if (hotbarSwitchCount >= 2) {
                        return true
                    }
                }
            }
            return false
        }

        private fun isHotbarSwitchSlot(slot: ControlEventSlot): Boolean {
            val normalized = slot.value.trim().lowercase()
            return when (slot.type) {
                ControlEventType.KEYBOARD -> normalized in HOTBAR_KEYBOARD_VALUES
                ControlEventType.SPECIAL -> normalized == "hotbar_next" || normalized == "hotbar_prev"
                ControlEventType.MOUSE -> normalized == "scroll_up" || normalized == "scroll_down"
                ControlEventType.NONE -> false
            }
        }
    }
}
