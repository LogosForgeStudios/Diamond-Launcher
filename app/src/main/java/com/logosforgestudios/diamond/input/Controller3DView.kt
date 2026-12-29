package com.logosforgestudios.diamond.input

import android.content.Context
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Gamepad
import androidx.compose.material.icons.rounded.Keyboard
import androidx.compose.material.icons.rounded.Mouse
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.roundToInt
import kotlin.math.sin

data class LiveControllerVisualState(
    val lx: Float = 0f,
    val ly: Float = 0f,
    val rx: Float = 0f,
    val ry: Float = 0f,
    val lt: Float = 0f,
    val rt: Float = 0f,
    val hatX: Float = 0f,
    val hatY: Float = 0f,
    val pressedButtons: Set<Int> = emptySet(),
    val highlightPart: String = "",
)

private class RawGamepadCaptureView(
    context: Context,
    var onKeyCaptured: (KeyEvent) -> Boolean,
    var onMotionCaptured: (MotionEvent) -> Boolean,
) : View(context) {
    init {
        isFocusable = true
        isFocusableInTouchMode = true
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        post { requestFocus() }
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        if (event != null && onKeyCaptured(event)) return true
        return super.onKeyDown(keyCode, event)
    }

    override fun onKeyUp(keyCode: Int, event: KeyEvent?): Boolean {
        if (event != null && onKeyCaptured(event)) return true
        return super.onKeyUp(keyCode, event)
    }

    override fun onGenericMotionEvent(event: MotionEvent?): Boolean {
        if (event != null && onMotionCaptured(event)) return true
        return super.onGenericMotionEvent(event)
    }
}

@Composable
fun HardwareConnectedLauncherDialog(
    title: String,
    subtitle: String,
    hasKeyboard: Boolean,
    hasMouse: Boolean,
    onDismiss: () -> Unit,
    onOpenControlsSettings: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Color(0xFF121318),
        titleContentColor = Color.White,
        textContentColor = Color(0xFFD2D8E6),
        icon = {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                if (hasKeyboard) {
                    Surface(shape = CircleShape, color = Color(0xFF232836), modifier = Modifier.size(40.dp)) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Rounded.Keyboard, contentDescription = null, tint = Color.White)
                        }
                    }
                }
                if (hasMouse) {
                    Surface(shape = CircleShape, color = Color(0xFF232836), modifier = Modifier.size(40.dp)) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Rounded.Mouse, contentDescription = null, tint = Color.White)
                        }
                    }
                }
            }
        },
        title = {
            Text(text = title, fontWeight = FontWeight.ExtraBold)
        },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (subtitle.isNotBlank()) {
                    Text(
                        text = subtitle,
                        style = MaterialTheme.typography.labelLarge,
                        color = Color(0xFF9AC2FF),
                    )
                }
                Text(
                    text = "Direct native input is ready. In-game touch controls will fade out automatically, typing uses your physical keyboard directly, and the chat bar stays at the Minecraft Java bottom position.",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        },
        dismissButton = {
            TextButton(onClick = onOpenControlsSettings) {
                Text("Control Settings")
            }
        },
        confirmButton = {
            Button(onClick = onDismiss) {
                Text("Got It", fontWeight = FontWeight.Bold)
            }
        },
    )
}

@Composable
fun Controller3DCanvas(
    visualState: LiveControllerVisualState,
    family: ControllerFamily,
    modifier: Modifier = Modifier,
) {
    val infinite = rememberInfiniteTransition(label = "ctrl_3d_idle")
    val idlePhase by infinite.animateFloat(
        initialValue = 0f,
        targetValue = 6.2831855f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 4800, easing = FastOutSlowInEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "idle_phase",
    )
    val pulse by infinite.animateFloat(
        initialValue = 0.45f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 900, easing = FastOutSlowInEasing),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "highlight_pulse",
    )

    Canvas(modifier = modifier) {
        if (size.width <= 1f || size.height <= 1f) return@Canvas
        val cx = size.width * 0.5f
        val cy = size.height * 0.52f
        val scale = minOf(size.width / 340f, size.height / 210f)
        if (!scale.isFinite() || scale <= 0.001f) return@Canvas

        val yaw = (visualState.lx * 0.24f + visualState.rx * 0.16f + sin(idlePhase) * 0.08f)
        val pitch = (-0.22f + visualState.ly * 0.14f + visualState.ry * 0.12f + cos(idlePhase) * 0.04f)
        val floatY = sin(idlePhase) * 4f * scale

        fun project(x: Float, y: Float, z: Float): Offset {
            val cosY = cos(yaw)
            val sinY = sin(yaw)
            val x1 = x * cosY + z * sinY
            val z1 = -x * sinY + z * cosY

            val cosP = cos(pitch)
            val sinP = sin(pitch)
            val y2 = y * cosP - z1 * sinP
            val z2 = y * sinP + z1 * cosP

            val depth = 520f / (520f - z2)
            return Offset(
                x = cx + x1 * scale * depth,
                y = cy + floatY + y2 * scale * depth,
            )
        }

        drawOval(
            brush = Brush.radialGradient(
                colors = listOf(Color(0x66000000), Color.Transparent),
                center = Offset(cx, cy + 72f * scale),
                radius = (128f * scale).coerceAtLeast(1f),
            ),
            topLeft = Offset(cx - 125f * scale, cy + 52f * scale),
            size = Size(250f * scale, 40f * scale),
        )

        val ltPressed = visualState.lt > 0.1f || visualState.highlightPart == "lt"
        val rtPressed = visualState.rt > 0.1f || visualState.highlightPart == "rt"
        drawTrigger3D(
            project = ::project,
            leftSide = true,
            depthAmount = visualState.lt,
            highlighted = ltPressed,
            pulse = pulse,
            scale = scale,
        )
        drawTrigger3D(
            project = ::project,
            leftSide = false,
            depthAmount = visualState.rt,
            highlighted = rtPressed,
            pulse = pulse,
            scale = scale,
        )

        drawShellLayer(::project, zDepth = -18f, fillColor = Color(0xFF0D0F15), strokeColor = Color(0xFF282E3E), strokeW = 2f * scale)
        drawShellLayer(::project, zDepth = -8f, fillColor = Color(0xFF151822), strokeColor = Color(0xFF394156), strokeW = 1.6f * scale)
        drawShellLayer(::project, zDepth = 0f, fillColor = Color(0xFF1E2230), strokeColor = Color(0xFF8FA6C8), strokeW = 1.8f * scale)

        val lbDown = KeyEvent.KEYCODE_BUTTON_L1 in visualState.pressedButtons || visualState.highlightPart == "buttons"
        val rbDown = KeyEvent.KEYCODE_BUTTON_R1 in visualState.pressedButtons || visualState.highlightPart == "buttons"
        drawBumper3D(::project, -76f, -52f, lbDown, scale)
        drawBumper3D(::project, 76f, -52f, rbDown, scale)

        val lsPos = project(-66f, -8f, 6f)
        val lsTip = project(-66f + visualState.lx * 15f, -8f + visualState.ly * 15f, 22f)
        drawStick3D(
            base = lsPos,
            tip = lsTip,
            radius = 17f * scale,
            highlighted = visualState.highlightPart == "lstick" || KeyEvent.KEYCODE_BUTTON_THUMBL in visualState.pressedButtons,
            pulse = pulse,
            scale = scale,
        )

        val rsPos = project(42f, 22f, 6f)
        val rsTip = project(42f + visualState.rx * 15f, 22f + visualState.ry * 15f, 22f)
        drawStick3D(
            base = rsPos,
            tip = rsTip,
            radius = 17f * scale,
            highlighted = visualState.highlightPart == "rstick" || KeyEvent.KEYCODE_BUTTON_THUMBR in visualState.pressedButtons,
            pulse = pulse,
            scale = scale,
        )

        val dpadCenter = project(-42f, 26f, 6f)
        drawDpad3D(
            center = dpadCenter,
            hatX = visualState.hatX,
            hatY = visualState.hatY,
            scale = scale,
        )

        val faceButtons = listOf(
            Triple(KeyEvent.KEYCODE_BUTTON_A, Offset(72f, 8f), if (family == ControllerFamily.PLAYSTATION) Color(0xFF4286F4) else Color(0xFF38A848)),
            Triple(KeyEvent.KEYCODE_BUTTON_B, Offset(90f, -8f), Color(0xFFE54B5A)),
            Triple(KeyEvent.KEYCODE_BUTTON_X, Offset(54f, -8f), if (family == ControllerFamily.PLAYSTATION) Color(0xFFDB66B3) else Color(0xFF367EE0)),
            Triple(KeyEvent.KEYCODE_BUTTON_Y, Offset(72f, -24f), if (family == ControllerFamily.PLAYSTATION) Color(0xFF34B898) else Color(0xFFE0B028)),
        )
        for ((code, pt, tint) in faceButtons) {
            val down = code in visualState.pressedButtons
            val zLift = if (down) 4f else 10f
            val p = project(pt.x, pt.y, zLift)
            val baseP = project(pt.x, pt.y, 2f)
            drawCircle(color = Color(0xFF0B0D12), radius = 8.5f * scale, center = baseP)
            drawCircle(
                color = if (down) tint else tint.copy(alpha = 0.72f),
                radius = 7.8f * scale,
                center = p,
            )
            drawCircle(
                color = if (down || visualState.highlightPart == "buttons") Color.White.copy(alpha = if (down) 1f else pulse) else Color.White.copy(alpha = 0.45f),
                radius = 7.8f * scale,
                center = p,
                style = Stroke(width = 1.6f * scale),
            )
        }

        val guideP = project(0f, -14f, 8f)
        drawCircle(color = Color(0xFF2C3448), radius = 10f * scale, center = guideP)
        drawCircle(color = Color(0xFF8CC5FF).copy(alpha = 0.75f), radius = 6f * scale, center = guideP, style = Stroke(width = 1.6f * scale))
    }
}

private fun DrawScope.drawShellLayer(
    project: (Float, Float, Float) -> Offset,
    zDepth: Float,
    fillColor: Color,
    strokeColor: Color,
    strokeW: Float,
) {
    val pts = listOf(
        project(-102f, -46f, zDepth),
        project(-32f, -48f, zDepth),
        project(32f, -48f, zDepth),
        project(102f, -46f, zDepth),
        project(128f, -10f, zDepth),
        project(124f, 48f, zDepth),
        project(94f, 70f, zDepth),
        project(58f, 44f, zDepth),
        project(28f, 38f, zDepth),
        project(-28f, 38f, zDepth),
        project(-58f, 44f, zDepth),
        project(-94f, 70f, zDepth),
        project(-124f, 48f, zDepth),
        project(-128f, -10f, zDepth),
    )
    val path = Path().apply {
        moveTo(pts.first().x, pts.first().y)
        for (i in 1 until pts.size) {
            lineTo(pts[i].x, pts[i].y)
        }
        close()
    }
    drawPath(path = path, color = fillColor)
    drawPath(path = path, color = strokeColor, style = Stroke(width = strokeW, join = StrokeJoin.Round))
}

private fun DrawScope.drawTrigger3D(
    project: (Float, Float, Float) -> Offset,
    leftSide: Boolean,
    depthAmount: Float,
    highlighted: Boolean,
    pulse: Float,
    scale: Float,
) {
    val sx = if (leftSide) -78f else 78f
    val clampedDepth = if (depthAmount.isFinite()) depthAmount.coerceIn(0f, 1f) else 0f
    val pressOffset = clampedDepth * 14f
    val p1 = project(sx - 20f, -68f + pressOffset, -14f)
    val p2 = project(sx + 20f, -68f + pressOffset, -14f)
    val p3 = project(sx + 22f, -46f, -6f)
    val p4 = project(sx - 22f, -46f, -6f)
    val path = Path().apply {
        moveTo(p1.x, p1.y)
        lineTo(p2.x, p2.y)
        lineTo(p3.x, p3.y)
        lineTo(p4.x, p4.y)
        close()
    }
    val safePulse = if (pulse.isFinite()) pulse.coerceIn(0f, 1f) else 0.7f
    val fill = if (highlighted) Color(0xFF4C9BFF).copy(alpha = (0.55f + clampedDepth * 0.45f).coerceIn(0f, 1f)) else Color(0xFF252B3B)
    val stroke = if (highlighted) Color.White.copy(alpha = safePulse) else Color(0xFF6B7792)
    drawPath(path = path, color = fill)
    drawPath(path = path, color = stroke, style = Stroke(width = 1.6f * scale, join = StrokeJoin.Round))
}

private fun DrawScope.drawBumper3D(
    project: (Float, Float, Float) -> Offset,
    x: Float,
    y: Float,
    active: Boolean,
    scale: Float,
) {
    val p = project(x, y, 2f)
    val w = 36f * scale
    val h = 9f * scale
    drawRoundRect(
        color = if (active) Color(0xFF6BB5FF) else Color(0xFF333B4E),
        topLeft = Offset(p.x - w * 0.5f, p.y - h * 0.5f),
        size = Size(w, h),
        cornerRadius = CornerRadius(4f * scale, 4f * scale),
    )
}

private fun DrawScope.drawStick3D(
    base: Offset,
    tip: Offset,
    radius: Float,
    highlighted: Boolean,
    pulse: Float,
    scale: Float,
) {
    drawCircle(color = Color(0xFF0E1118), radius = radius * 1.16f, center = base)
    drawCircle(
        color = if (highlighted) Color(0xFF68B6FF).copy(alpha = pulse) else Color(0xFF3C465C),
        radius = radius * 1.16f,
        center = base,
        style = Stroke(width = 2f * scale),
    )
    drawLine(color = Color(0xFF2A3142), start = base, end = tip, strokeWidth = 8f * scale, cap = StrokeCap.Round)
    drawCircle(color = Color(0xFF282F40), radius = radius, center = tip)
    drawCircle(
        color = if (highlighted) Color(0xFF8CC8FF) else Color(0xFF9EB0CC),
        radius = radius,
        center = tip,
        style = Stroke(width = 1.8f * scale),
    )
    drawCircle(color = Color(0xFF151A24), radius = radius * 0.52f, center = tip)
}

private fun DrawScope.drawDpad3D(
    center: Offset,
    hatX: Float,
    hatY: Float,
    scale: Float,
) {
    val arm = 14f * scale
    val thick = 6f * scale
    val baseColor = Color(0xFF2E3548)
    val activeColor = Color(0xFF72B9FF)
    drawRoundRect(
        color = if (abs(hatX) > 0.3f) activeColor else baseColor,
        topLeft = Offset(center.x - arm, center.y - thick * 0.5f),
        size = Size(arm * 2f, thick),
        cornerRadius = CornerRadius(2.5f * scale, 2.5f * scale),
    )
    drawRoundRect(
        color = if (abs(hatY) > 0.3f) activeColor else baseColor,
        topLeft = Offset(center.x - thick * 0.5f, center.y - arm),
        size = Size(thick, arm * 2f),
        cornerRadius = CornerRadius(2.5f * scale, 2.5f * scale),
    )
}

@Composable
fun ControllerCalibrationDialog(
    context: Context,
    gamepad: DetectedGamepad,
    onCompleted: (GamepadCalibration) -> Unit,
    onSkipped: (GamepadCalibration) -> Unit,
) {
    var step by remember { mutableIntStateOf(0) }
    var showSkipWarning by remember { mutableStateOf(false) }

    var visual by remember { mutableStateOf(LiveControllerVisualState(highlightPart = "lstick")) }
    var lxCenter by remember { mutableFloatStateOf(0f) }
    var lyCenter by remember { mutableFloatStateOf(0f) }
    var rxCenter by remember { mutableFloatStateOf(0f) }
    var ryCenter by remember { mutableFloatStateOf(0f) }
    var lMaxRange by remember { mutableFloatStateOf(0f) }
    var rMaxRange by remember { mutableFloatStateOf(0f) }
    var detectedRStickX by remember { mutableIntStateOf(MotionEvent.AXIS_Z) }
    var detectedRStickY by remember { mutableIntStateOf(MotionEvent.AXIS_RZ) }
    var detectedLTrigger by remember { mutableIntStateOf(MotionEvent.AXIS_LTRIGGER) }
    var detectedRTrigger by remember { mutableIntStateOf(MotionEvent.AXIS_RTRIGGER) }
    var ltDetected by remember { mutableStateOf(false) }
    var rtDetected by remember { mutableStateOf(false) }
    var lastPressedLabel by remember { mutableStateOf("None yet") }

    LaunchedEffect(step) {
        visual = visual.copy(
            highlightPart = when (step) {
                0 -> "lstick"
                1 -> "rstick"
                2 -> "lt"
                3 -> "rt"
                else -> "buttons"
            },
        )
    }

    val stepTitle = when (step) {
        0 -> "Step 1/5: Left Stick Calibration"
        1 -> "Step 2/5: Right Stick Calibration"
        2 -> "Step 3/5: Pull Left Trigger (L2 / LT)"
        3 -> "Step 4/5: Pull Right Trigger (R2 / RT)"
        else -> "Step 5/5: Test Buttons & Save"
    }

    val stepInstruction = when (step) {
        0 -> "Rotate the Left Stick in a full circle, then release it to center. (Detected range: ${(lMaxRange * 100).roundToInt()}%)"
        1 -> "Rotate the Right Stick in a full circle, then release it to center. (Detected range: ${(rMaxRange * 100).roundToInt()}%)"
        2 -> if (ltDetected) "Left Trigger detected (${GamepadBinding.formatAxisLabel(detectedLTrigger, true, gamepad.family)}). Tap Next!" else "Pull and release your Left Trigger now so third-party axes are mapped accurately."
        3 -> if (rtDetected) "Right Trigger detected (${GamepadBinding.formatAxisLabel(detectedRTrigger, true, gamepad.family)}). Tap Next!" else "Pull and release your Right Trigger now so third-party axes are mapped accurately."
        else -> "Press any buttons to verify they light up on the 3D controller. Last input: $lastPressedLabel"
    }

    Dialog(
        onDismissRequest = { showSkipWarning = true },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.94f)
                .padding(vertical = 12.dp),
            shape = RoundedCornerShape(24.dp),
            color = Color(0xFF11131A),
            border = BorderStroke(1.dp, Color(0xFF333C52)),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(18.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                AndroidView(
                    modifier = Modifier.size(1.dp),
                    factory = { ctx ->
                        RawGamepadCaptureView(
                            context = ctx,
                            onKeyCaptured = { ev ->
                                if (!HardwareInputDetector.isGamepadKeyEvent(ev)) return@RawGamepadCaptureView false
                                val down = ev.action == KeyEvent.ACTION_DOWN
                                val nextSet = visual.pressedButtons.toMutableSet()
                                if (down) {
                                    nextSet.add(ev.keyCode)
                                    lastPressedLabel = GamepadBinding.formatKeyCodeLabel(ev.keyCode, gamepad.family)
                                    if (step == 2 && ev.keyCode == KeyEvent.KEYCODE_BUTTON_L2) ltDetected = true
                                    if (step == 3 && ev.keyCode == KeyEvent.KEYCODE_BUTTON_R2) rtDetected = true
                                } else {
                                    nextSet.remove(ev.keyCode)
                                }
                                visual = visual.copy(pressedButtons = nextSet)
                                true
                            },
                            onMotionCaptured = { ev ->
                                fun safeAxis(ax: Int): Float {
                                    val v = ev.getAxisValue(ax)
                                    return if (v.isFinite()) v.coerceIn(-1f, 1f) else 0f
                                }
                                val lx = safeAxis(MotionEvent.AXIS_X)
                                val ly = safeAxis(MotionEvent.AXIS_Y)
                                val z = safeAxis(MotionEvent.AXIS_Z)
                                val rz = safeAxis(MotionEvent.AXIS_RZ)
                                val rxAlt = safeAxis(MotionEvent.AXIS_RX)
                                val ryAlt = safeAxis(MotionEvent.AXIS_RY)
                                val rx = if (abs(z) + abs(rz) >= abs(rxAlt) + abs(ryAlt)) {
                                    if (step == 1 && hypot(z.toDouble(), rz.toDouble()) > 0.35) {
                                        detectedRStickX = MotionEvent.AXIS_Z
                                        detectedRStickY = MotionEvent.AXIS_RZ
                                    }
                                    z
                                } else {
                                    if (step == 1 && hypot(rxAlt.toDouble(), ryAlt.toDouble()) > 0.35) {
                                        detectedRStickX = MotionEvent.AXIS_RX
                                        detectedRStickY = MotionEvent.AXIS_RY
                                    }
                                    rxAlt
                                }
                                val ry = if (detectedRStickY == MotionEvent.AXIS_RY) ryAlt else rz

                                val lMag = hypot(lx.toDouble(), ly.toDouble()).toFloat()
                                val rMag = hypot(rx.toDouble(), ry.toDouble()).toFloat()
                                if (step == 0) {
                                    if (lMag > lMaxRange) lMaxRange = lMag.coerceAtMost(1f)
                                    if (lMag < 0.25f) {
                                        lxCenter = lx
                                        lyCenter = ly
                                    }
                                } else if (step == 1) {
                                    if (rMag > rMaxRange) rMaxRange = rMag.coerceAtMost(1f)
                                    if (rMag < 0.25f) {
                                        rxCenter = rx
                                        ryCenter = ry
                                    }
                                }

                                val ltCandidates = listOf(MotionEvent.AXIS_LTRIGGER, MotionEvent.AXIS_BRAKE)
                                val rtCandidates = listOf(MotionEvent.AXIS_RTRIGGER, MotionEvent.AXIS_GAS)
                                var ltVal = 0f
                                var rtVal = 0f
                                for (ax in ltCandidates) {
                                    val v = safeAxis(ax).coerceIn(0f, 1f)
                                    if (v > ltVal) {
                                        ltVal = v
                                        if (step == 2 && v > 0.35f) {
                                            detectedLTrigger = ax
                                            ltDetected = true
                                        }
                                    }
                                }
                                for (ax in rtCandidates) {
                                    val v = safeAxis(ax).coerceIn(0f, 1f)
                                    if (v > rtVal) {
                                        rtVal = v
                                        if (step == 3 && v > 0.35f) {
                                            detectedRTrigger = ax
                                            rtDetected = true
                                        }
                                    }
                                }

                                visual = visual.copy(
                                    lx = lx,
                                    ly = ly,
                                    rx = rx,
                                    ry = ry,
                                    lt = ltVal.coerceIn(0f, 1f),
                                    rt = rtVal.coerceIn(0f, 1f),
                                    hatX = safeAxis(MotionEvent.AXIS_HAT_X),
                                    hatY = safeAxis(MotionEvent.AXIS_HAT_Y),
                                )
                                true
                            },
                        )
                    },
                )

                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Surface(shape = CircleShape, color = Color(0xFF23293A), modifier = Modifier.size(40.dp)) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(Icons.Rounded.Gamepad, contentDescription = null, tint = Color(0xFF8CC5FF))
                        }
                    }
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "3D Controller Calibration",
                            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.ExtraBold),
                            color = Color.White,
                        )
                        Text(
                            text = "${gamepad.name} • ${gamepad.family.displayName}",
                            style = MaterialTheme.typography.labelSmall,
                            color = Color(0xFF9FB0CE),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }

                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(190.dp),
                    shape = RoundedCornerShape(18.dp),
                    color = Color(0xFF0A0C12),
                    border = BorderStroke(1.dp, Color(0xFF232A3C)),
                ) {
                    Controller3DCanvas(
                        visualState = visual,
                        family = gamepad.family,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(190.dp),
                    )
                }

                Text(
                    text = stepTitle,
                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                    color = Color(0xFF8CC5FF),
                )
                Text(
                    text = stepInstruction,
                    style = MaterialTheme.typography.bodySmall,
                    color = Color(0xFFD0D7E5),
                )

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    TextButton(onClick = { showSkipWarning = true }) {
                        Text("Skip", color = Color(0xFFE8A45C))
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        if (step > 0) {
                            OutlinedButton(onClick = { step-- }) {
                                Text("Back")
                            }
                        }
                        Button(
                            onClick = {
                                if (step < 4) {
                                    step++
                                } else {
                                    val cal = GamepadCalibration(
                                        profileKey = gamepad.profileKey,
                                        deviceName = gamepad.name,
                                        calibrated = true,
                                        skipped = false,
                                        lxCenter = lxCenter,
                                        lyCenter = lyCenter,
                                        rxCenter = rxCenter,
                                        ryCenter = ryCenter,
                                        lDeadzone = (hypot(lxCenter.toDouble(), lyCenter.toDouble()).toFloat() + 0.12f).coerceIn(0.12f, 0.35f),
                                        rDeadzone = (hypot(rxCenter.toDouble(), ryCenter.toDouble()).toFloat() + 0.12f).coerceIn(0.12f, 0.35f),
                                        lTriggerAxis = detectedLTrigger,
                                        rTriggerAxis = detectedRTrigger,
                                        rStickXAxis = detectedRStickX,
                                        rStickYAxis = detectedRStickY,
                                    )
                                    GamepadConfigStore.saveCalibration(context, cal)
                                    onCompleted(cal)
                                }
                            },
                        ) {
                            Text(if (step < 4) "Next" else "Save Calibration", fontWeight = FontWeight.Bold)
                        }
                    }
                }
            }
        }
    }

    if (showSkipWarning) {
        AlertDialog(
            onDismissRequest = { showSkipWarning = false },
            containerColor = Color(0xFF151720),
            icon = { Icon(Icons.Rounded.Warning, contentDescription = null, tint = Color(0xFFF2B84B)) },
            title = { Text("Skip Calibration?", fontWeight = FontWeight.Bold, color = Color.White) },
            text = {
                Text(
                    text = "You can skip calibration if you want, but we can't guarantee stick deadzones, camera drift, or trigger axes on third-party controllers without calibrating. You can always calibrate later in Settings > Controls.",
                    style = MaterialTheme.typography.bodySmall,
                    color = Color(0xFFD2D8E6),
                )
            },
            dismissButton = {
                TextButton(onClick = { showSkipWarning = false }) {
                    Text("Keep Calibrating")
                }
            },
            confirmButton = {
                Button(
                    onClick = {
                        showSkipWarning = false
                        val cal = GamepadCalibration(
                            profileKey = gamepad.profileKey,
                            deviceName = gamepad.name,
                            calibrated = false,
                            skipped = true,
                        )
                        GamepadConfigStore.saveCalibration(context, cal)
                        onSkipped(cal)
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = Color(0xFFB36B1E)),
                ) {
                    Text("Skip Anyway", fontWeight = FontWeight.Bold)
                }
            },
        )
    }
}

@Composable
fun GamepadAndKbmSettingsSection(
    context: Context,
    hardwareState: ConnectedHardwareState,
    gamepadSettings: GamepadSettings,
    onUpdateGamepadSettings: (GamepadSettings) -> Unit,
    onRequestCalibrate: (DetectedGamepad) -> Unit,
) {
    var remappingAction by remember { mutableStateOf<GamepadAction?>(null) }
    val primaryGamepad = hardwareState.primaryGamepad
    val resolvedFamily = gamepadSettings.resolveFamily(primaryGamepad?.family)
    val calibration = remember(primaryGamepad?.profileKey) {
        primaryGamepad?.let { GamepadConfigStore.loadCalibration(context, it.profileKey) }
    }

    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(20.dp),
        color = Color(0xFF11131A),
        border = BorderStroke(1.dp, Color(0xFF282F40)),
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Surface(shape = CircleShape, color = Color(0xFF1E2536), modifier = Modifier.size(38.dp)) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(Icons.Rounded.Gamepad, contentDescription = null, tint = Color(0xFF8CC5FF))
                    }
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Keyboard, Mouse & Gamepad",
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.ExtraBold),
                        color = Color.White,
                    )
                    Text(
                        text = "Native hardware input & third-party controller support",
                        style = MaterialTheme.typography.bodySmall,
                        color = Color(0xFF9BA6BE),
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                DeviceStatusPill(
                    label = if (hardwareState.hasKeyboard) "Keyboard: Connected" else "Keyboard: None",
                    active = hardwareState.hasKeyboard,
                    modifier = Modifier.weight(1f),
                )
                DeviceStatusPill(
                    label = if (hardwareState.hasMouse) "Mouse: Connected" else "Mouse: None",
                    active = hardwareState.hasMouse,
                    modifier = Modifier.weight(1f),
                )
            }

            if (primaryGamepad != null) {
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(14.dp),
                    color = Color(0xFF171C28),
                    border = BorderStroke(1.dp, Color(0xFF334366)),
                ) {
                    Column(
                        modifier = Modifier.padding(12.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Icon(
                                imageVector = if (calibration?.calibrated == true) Icons.Rounded.CheckCircle else Icons.Rounded.Gamepad,
                                contentDescription = null,
                                tint = if (calibration?.calibrated == true) Color(0xFF56D68B) else Color(0xFF8CC5FF),
                                modifier = Modifier.size(18.dp),
                            )
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = primaryGamepad.name,
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                    color = Color.White,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "${primaryGamepad.family.displayName} • VID 0x${primaryGamepad.vendorId.toString(16).uppercase()} PID 0x${primaryGamepad.productId.toString(16).uppercase()} • ${if (calibration?.calibrated == true) "Calibrated" else "Not Calibrated"}",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = Color(0xFFA0AEC8),
                                )
                            }
                        }
                        Button(
                            onClick = { onRequestCalibrate(primaryGamepad) },
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(12.dp),
                        ) {
                            Icon(Icons.Rounded.Tune, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(modifier = Modifier.width(6.dp))
                            Text(
                                text = if (calibration?.calibrated == true) "Recalibrate 3D Controller" else "Calibrate Controller (3D)",
                                fontWeight = FontWeight.Bold,
                            )
                        }
                    }
                }
            } else {
                Text(
                    text = "No controller connected yet. Plug in or pair any Xbox, PlayStation, Nintendo, or third-party Bluetooth/USB gamepad to auto-detect and calibrate it.",
                    style = MaterialTheme.typography.bodySmall,
                    color = Color(0xFF8C97AE),
                )
            }

            HorizontalDivider(color = Color(0xFF252B3B))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text("Controller HUD Button Tips", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = Color.White)
                    Text("Pocket Edition style bottom-left & bottom-right button prompts", style = MaterialTheme.typography.bodySmall, color = Color(0xFF98A3BA))
                }
                Switch(
                    checked = gamepadSettings.showHudTips,
                    onCheckedChange = { onUpdateGamepadSettings(gamepadSettings.copy(showHudTips = it)) },
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text("Auto-Hide Touch Controls", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = Color.White)
                    Text("Fade out touch HUD when using Keyboard/Mouse or Controller", style = MaterialTheme.typography.bodySmall, color = Color(0xFF98A3BA))
                }
                Switch(
                    checked = gamepadSettings.autoHideTouchControls,
                    onCheckedChange = { onUpdateGamepadSettings(gamepadSettings.copy(autoHideTouchControls = it)) },
                )
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text("Invert Controller Y-Axis", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = Color.White)
                    Text("Invert vertical look on right analog stick", style = MaterialTheme.typography.bodySmall, color = Color(0xFF98A3BA))
                }
                Switch(
                    checked = gamepadSettings.invertY,
                    onCheckedChange = { onUpdateGamepadSettings(gamepadSettings.copy(invertY = it)) },
                )
            }

            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Controller Look Sensitivity", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = Color.White)
                Text("${gamepadSettings.lookSensitivityPercent}%", style = MaterialTheme.typography.labelLarge, color = Color(0xFF8CC5FF))
            }
            Slider(
                value = gamepadSettings.lookSensitivityPercent.toFloat(),
                onValueChange = { onUpdateGamepadSettings(gamepadSettings.copy(lookSensitivityPercent = it.roundToInt().coerceIn(20, 300))) },
                valueRange = 20f..300f,
            )

            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Stick Deadzone", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = Color.White)
                Text("${gamepadSettings.deadzonePercent}%", style = MaterialTheme.typography.labelLarge, color = Color(0xFF8CC5FF))
            }
            Slider(
                value = gamepadSettings.deadzonePercent.toFloat(),
                onValueChange = { onUpdateGamepadSettings(gamepadSettings.copy(deadzonePercent = it.roundToInt().coerceIn(5, 40))) },
                valueRange = 5f..40f,
            )

            Text("Controller Icon Style", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold), color = Color.White)
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                GlyphStyleOption.entries.forEach { opt ->
                    FilterChip(
                        selected = gamepadSettings.glyphStyle == opt,
                        onClick = { onUpdateGamepadSettings(gamepadSettings.copy(glyphStyle = opt)) },
                        label = { Text(opt.label) },
                    )
                }
            }

            HorizontalDivider(color = Color(0xFF252B3B))

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("Gamepad Key Mapping", style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.ExtraBold), color = Color.White)
                TextButton(
                    onClick = {
                        onUpdateGamepadSettings(gamepadSettings.copy(bindings = GamepadSettings.defaultBindings()))
                    },
                ) {
                    Icon(Icons.Rounded.Refresh, contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(modifier = Modifier.width(4.dp))
                    Text("Reset")
                }
            }

            val grouped = remember { GamepadAction.entries.groupBy { it.category } }
            grouped.forEach { (category, actions) ->
                Text(
                    text = category,
                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                    color = Color(0xFF8CC5FF),
                )
                actions.forEach { action ->
                    val currentBinding = gamepadSettings.bindings[action]
                    Surface(
                        onClick = { remappingAction = action },
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(12.dp),
                        color = Color(0xFF171A24),
                        border = BorderStroke(1.dp, Color(0xFF262D3E)),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = action.label,
                                style = MaterialTheme.typography.bodyMedium,
                                color = Color.White,
                                modifier = Modifier.weight(1f),
                            )
                            Surface(
                                shape = RoundedCornerShape(8.dp),
                                color = Color(0xFF252D40),
                            ) {
                                Text(
                                    text = currentBinding?.formatLabel(resolvedFamily) ?: "Unbound",
                                    style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                                    color = Color(0xFF9AC8FF),
                                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    val targetAction = remappingAction
    if (targetAction != null) {
        GamepadBindCaptureDialog(
            action = targetAction,
            family = resolvedFamily,
            onBound = { binding ->
                val updated = gamepadSettings.bindings.toMutableMap()
                updated[targetAction] = binding
                onUpdateGamepadSettings(gamepadSettings.copy(bindings = updated))
                remappingAction = null
            },
            onDismiss = { remappingAction = null },
        )
    }
}

@Composable
private fun DeviceStatusPill(
    label: String,
    active: Boolean,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(10.dp),
        color = if (active) Color(0xFF1A2F27) else Color(0xFF181B24),
        border = BorderStroke(1.dp, if (active) Color(0xFF3E9E72) else Color(0xFF2B3242)),
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.Bold),
            color = if (active) Color(0xFF7CE8B2) else Color(0xFF8C97AE),
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun GamepadBindCaptureDialog(
    action: GamepadAction,
    family: ControllerFamily,
    onBound: (GamepadBinding) -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = Color(0xFF12141C),
        title = {
            Text(text = "Map: ${action.label}", fontWeight = FontWeight.ExtraBold, color = Color.White)
        },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                AndroidView(
                    modifier = Modifier.size(1.dp),
                    factory = { ctx ->
                        RawGamepadCaptureView(
                            context = ctx,
                            onKeyCaptured = { ev ->
                                if (ev.action == KeyEvent.ACTION_DOWN && ev.keyCode != KeyEvent.KEYCODE_BACK) {
                                    onBound(GamepadBinding.Button(ev.keyCode))
                                    return@RawGamepadCaptureView true
                                }
                                false
                            },
                            onMotionCaptured = { ev ->
                                val src = ev.source
                                if ((src and InputDevice.SOURCE_JOYSTICK) == 0 && (src and InputDevice.SOURCE_GAMEPAD) == 0) {
                                    return@RawGamepadCaptureView false
                                }
                                val candidateAxes = listOf(
                                    MotionEvent.AXIS_LTRIGGER,
                                    MotionEvent.AXIS_RTRIGGER,
                                    MotionEvent.AXIS_BRAKE,
                                    MotionEvent.AXIS_GAS,
                                    MotionEvent.AXIS_HAT_X,
                                    MotionEvent.AXIS_HAT_Y,
                                )
                                for (ax in candidateAxes) {
                                    val v = ev.getAxisValue(ax)
                                    if (abs(v) >= 0.55f) {
                                        onBound(GamepadBinding.Axis(ax, v > 0f, 0.45f))
                                        return@RawGamepadCaptureView true
                                    }
                                }
                                false
                            },
                        )
                    },
                )
                Text(
                    text = "Press any button, D-pad direction, or pull any trigger on your connected gamepad (works with standard and third-party controllers).",
                    style = MaterialTheme.typography.bodySmall,
                    color = Color(0xFFD0D7E6),
                )
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Color(0xFF1B2030), RoundedCornerShape(12.dp))
                        .padding(14.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = "Listening for ${family.displayName} input…",
                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                        color = Color(0xFF8CC5FF),
                    )
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text("Cancel")
            }
        },
    )
}
