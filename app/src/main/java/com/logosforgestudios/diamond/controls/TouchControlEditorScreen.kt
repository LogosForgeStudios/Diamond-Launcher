package com.logosforgestudios.diamond.controls

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.content.pm.ActivityInfo
import android.os.Build
import android.view.View
import android.view.Window
import android.view.WindowManager
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Redo
import androidx.compose.material.icons.automirrored.rounded.Undo
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Link
import androidx.compose.material.icons.filled.LinkOff
import androidx.compose.material.icons.filled.Mouse
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.DragIndicator
import androidx.compose.material.icons.rounded.Menu
import androidx.compose.material.icons.rounded.SwapHoriz
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material.icons.rounded.UnfoldLess
import androidx.compose.material.icons.rounded.UnfoldMore
import androidx.compose.material.icons.rounded.VisibilityOff
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.window.DialogWindowProvider
import java.util.UUID
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin

private val MonoPitchBlack = Color(0xFF050505)
private val MonoObsidian = Color(0xFF0B0B0B)
private val MonoCharcoal = Color(0xFF141414)
private val MonoCharcoalElevated = Color(0xFF1C1C1C)
private val MonoBorder = Color(0xFF2B2B2B)
private val MonoBorderHighlight = Color(0xFF4A4A4A)
private val MonoWhite = Color(0xFFFFFFFF)
private val MonoMutedText = Color(0xFFA8A8A8)
private val MonoDimText = Color(0xFF7A7A7A)

@Composable
private fun editorSliderColors() = SliderDefaults.colors(
    thumbColor = MonoWhite,
    activeTrackColor = MonoWhite,
    inactiveTrackColor = MonoBorder,
    activeTickColor = MonoPitchBlack,
    inactiveTickColor = MonoBorderHighlight,
)

@Composable
private fun editorFilterChipColors() = FilterChipDefaults.filterChipColors(
    containerColor = MonoCharcoalElevated,
    labelColor = MonoMutedText,
    iconColor = MonoMutedText,
    selectedContainerColor = MonoWhite,
    selectedLabelColor = MonoPitchBlack,
    selectedLeadingIconColor = MonoPitchBlack,
)

@Composable
private fun editorOutlinedTextFieldColors() = OutlinedTextFieldDefaults.colors(
    focusedTextColor = MonoWhite,
    unfocusedTextColor = MonoWhite,
    disabledTextColor = MonoDimText,
    cursorColor = MonoWhite,
    focusedBorderColor = MonoWhite,
    unfocusedBorderColor = MonoBorderHighlight,
    disabledBorderColor = MonoBorder,
    focusedLabelColor = MonoWhite,
    unfocusedLabelColor = MonoMutedText,
    disabledLabelColor = MonoDimText,
    focusedContainerColor = Color.Transparent,
    unfocusedContainerColor = Color.Transparent,
    disabledContainerColor = Color.Transparent,
)

private tailrec fun Context.findHostActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.findHostActivity()
    else -> null
}

private fun applyImmersiveSystemBars(window: Window?, hideBars: Boolean) {
    val win = window ?: return
    WindowCompat.setDecorFitsSystemWindows(win, false)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            win.attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        } else {
            win.attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
    }
    val insetsController = WindowCompat.getInsetsController(win, win.decorView)
    if (hideBars) {
        insetsController.hide(WindowInsetsCompat.Type.systemBars())
        insetsController.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    } else {
        insetsController.show(WindowInsetsCompat.Type.systemBars())
    }
}

@Composable
fun TouchControlEditorScreen(
    initialLayout: TouchControlLayout,
    isInGameMode: Boolean = false,
    onSavedLayout: (TouchControlLayout) -> Unit,
    onExitEditor: () -> Unit,
) {
    val context = LocalContext.current
    val density = LocalDensity.current

    DisposableEffect(isInGameMode) {
        val activity = context.findHostActivity()
        val win = activity?.window
        val previousOrientation = activity?.requestedOrientation ?: ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        if (android.os.Build.VERSION.SDK_INT != android.os.Build.VERSION_CODES.O) { activity?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE }
        applyImmersiveSystemBars(win, hideBars = true)
        onDispose {
            if (!isInGameMode) {
                if (win != null) {
                    WindowCompat.getInsetsController(win, win.decorView).show(WindowInsetsCompat.Type.systemBars())
                }
                activity?.requestedOrientation = previousOrientation
            }
        }
    }

    var workingLayout by remember { mutableStateOf(initialLayout) }
    val undoStack = remember { mutableStateListOf<TouchControlLayout>() }
    val redoStack = remember { mutableStateListOf<TouchControlLayout>() }

    var selectedButtonId by remember {
        mutableStateOf(initialLayout.buttons.firstOrNull()?.id)
    }
    var selectedJoystickId by remember {
        mutableStateOf<String?>(null)
    }
    var showPropertyDrawer by remember { mutableStateOf(false) }
    var activePropertyTab by remember { mutableIntStateOf(0) }
    var manualSideOverride by remember { mutableStateOf<Boolean?>(null) }

    var showMenuDialog by remember { mutableStateOf(false) }
    var showSaveAsNewDialog by remember { mutableStateOf(false) }
    var showResetConfirmDialog by remember { mutableStateOf(false) }
    var showAddElementDialog by remember { mutableStateOf(false) }
    var showButtonTextDialog by remember { mutableStateOf(false) }

    var activeSlotIndexForPicker by remember { mutableStateOf<Int?>(null) }
    var showEventTypeDialog by remember { mutableStateOf(false) }
    var showKeyboardPickerDialog by remember { mutableStateOf(false) }
    var showMousePickerDialog by remember { mutableStateOf(false) }
    var showSpecialPickerDialog by remember { mutableStateOf(false) }

    var activeColorTarget by remember { mutableStateOf<String?>(null) }
    var statusBanner by remember { mutableStateOf<String?>(null) }
    androidx.compose.runtime.LaunchedEffect(statusBanner) {
        if (statusBanner != null) {
            kotlinx.coroutines.delay(2400L)
            statusBanner = null
        }
    }

    var toolbarOffsetX by remember { mutableStateOf(40f) }
    var toolbarOffsetY by remember { mutableStateOf(18f) }

    BackHandler {
        if (showEventTypeDialog) {
            showEventTypeDialog = false
        } else if (showKeyboardPickerDialog) {
            showKeyboardPickerDialog = false
        } else if (showMousePickerDialog) {
            showMousePickerDialog = false
        } else if (showSpecialPickerDialog) {
            showSpecialPickerDialog = false
        } else if (activeColorTarget != null) {
            activeColorTarget = null
        } else if (showButtonTextDialog) {
            showButtonTextDialog = false
        } else if (showAddElementDialog) {
            showAddElementDialog = false
        } else if (showResetConfirmDialog) {
            showResetConfirmDialog = false
        } else if (showSaveAsNewDialog) {
            showSaveAsNewDialog = false
        } else if (showMenuDialog) {
            showMenuDialog = false
        } else if (showPropertyDrawer) {
            showPropertyDrawer = false
        } else {
            onExitEditor()
        }
    }

    fun pushUndoState(beforeChange: TouchControlLayout) {
        if (undoStack.size >= 40) undoStack.removeAt(0)
        undoStack.add(beforeChange)
        redoStack.clear()
    }

    fun updateSelectedButton(transform: (TouchButtonElement) -> TouchButtonElement) {
        val targetId = selectedButtonId ?: return
        val current = workingLayout
        val updatedButtons = current.buttons.map { btn ->
            if (btn.id == targetId) transform(btn) else btn
        }
        workingLayout = current.copy(buttons = updatedButtons)
    }

    fun updateSelectedJoystick(transform: (TouchJoystickElement) -> TouchJoystickElement) {
        val targetId = selectedJoystickId ?: return
        val current = workingLayout
        val updatedJoysticks = current.joysticks.map { joy ->
            if (joy.id == targetId) transform(joy) else joy
        }
        workingLayout = current.copy(joysticks = updatedJoysticks)
    }

    val selectedButton = workingLayout.buttons.firstOrNull { it.id == selectedButtonId }
    val selectedJoystick = workingLayout.joysticks.firstOrNull { it.id == selectedJoystickId }

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .background(if (isInGameMode) MonoPitchBlack.copy(alpha = 0.72f) else MonoPitchBlack),
    ) {
        val canvasWidthPx = constraints.maxWidth.toFloat().coerceAtLeast(1f)
        val canvasHeightPx = constraints.maxHeight.toFloat().coerceAtLeast(1f)

        Canvas(
            modifier = Modifier
                .fillMaxSize()
                .pointerInput(Unit) {
                    detectTapGestures {
                        selectedButtonId = null
                        selectedJoystickId = null
                        showPropertyDrawer = false
                    }
                },
        ) {
            val step = 48.dp.toPx()
            var x = 0f
            while (x < size.width) {
                drawLine(
                    color = Color.White.copy(alpha = 0.04f),
                    start = Offset(x, 0f),
                    end = Offset(x, size.height),
                    strokeWidth = 1f,
                )
                x += step
            }
            var y = 0f
            while (y < size.height) {
                drawLine(
                    color = Color.White.copy(alpha = 0.04f),
                    start = Offset(0f, y),
                    end = Offset(size.width, y),
                    strokeWidth = 1f,
                )
                y += step
            }
            drawLine(
                color = MonoWhite.copy(alpha = 0.14f),
                start = Offset(size.width / 2f, 0f),
                end = Offset(size.width / 2f, size.height),
                strokeWidth = 1.5f,
            )
            drawLine(
                color = MonoWhite.copy(alpha = 0.14f),
                start = Offset(0f, size.height / 2f),
                end = Offset(size.width, size.height / 2f),
                strokeWidth = 1.5f,
            )
        }

        workingLayout.buttons.forEach { btn ->
            val wPx = with(density) { btn.widthDp.dp.toPx() }
            val hPx = with(density) { btn.heightDp.dp.toPx() }
            val leftPx = (btn.normX * canvasWidthPx - wPx / 2f).coerceIn(0f, (canvasWidthPx - wPx).coerceAtLeast(0f))
            val topPx = (btn.normY * canvasHeightPx - hPx / 2f).coerceIn(0f, (canvasHeightPx - hPx).coerceAtLeast(0f))
            val isSelected = btn.id == selectedButtonId

            val minSidePx = min(wPx, hPx)
            val shape = remember(
                btn.shapePreset,
                btn.cornerTopLeftPercent,
                btn.cornerTopRightPercent,
                btn.cornerBottomRightPercent,
                btn.cornerBottomLeftPercent,
                minSidePx,
            ) {
                when (btn.shapePreset) {
                    ButtonShapePreset.SHARP -> RoundedCornerShape(0.dp)
                    ButtonShapePreset.PILL -> RoundedCornerShape(minSidePx / 2f)
                    else -> {
                        val maxR = minSidePx / 2f
                        val rTl = (btn.cornerTopLeftPercent.toFloat().coerceIn(0f, 100f) / 100f) * maxR
                        val rTr = (btn.cornerTopRightPercent.toFloat().coerceIn(0f, 100f) / 100f) * maxR
                        val rBr = (btn.cornerBottomRightPercent.toFloat().coerceIn(0f, 100f) / 100f) * maxR
                        val rBl = (btn.cornerBottomLeftPercent.toFloat().coerceIn(0f, 100f) / 100f) * maxR
                        RoundedCornerShape(
                            topStart = androidx.compose.foundation.shape.CornerSize(rTl),
                            topEnd = androidx.compose.foundation.shape.CornerSize(rTr),
                            bottomEnd = androidx.compose.foundation.shape.CornerSize(rBr),
                            bottomStart = androidx.compose.foundation.shape.CornerSize(rBl),
                        )
                    }
                }
            }

            val btnAlpha = (btn.opacityPercent / 100f).coerceIn(0.05f, 1f)
            val bgColor = parseComposeHexColor(btn.bgColorHex, MonoCharcoal)
                .copy(alpha = (((100 - btn.bgTransparencyPercent).coerceIn(0, 100) / 100f) * btnAlpha).coerceIn(0.05f, 1f))
            val strokeColor = parseComposeHexColor(btn.strokeColorHex, MonoBorderHighlight)
                .copy(alpha = (((100 - btn.strokeTransparencyPercent).coerceIn(0, 100) / 100f) * btnAlpha).coerceIn(0.1f, 1f))
            val textColor = parseComposeHexColor(btn.textColorHex, MonoWhite)
                .copy(alpha = ((btn.textOpacityPercent.coerceIn(1, 100) / 100f) * btnAlpha).coerceIn(0.1f, 1f))

            Box(
                modifier = Modifier
                    .offset { IntOffset(leftPx.roundToInt(), topPx.roundToInt()) }
                    .size(width = btn.widthDp.dp, height = btn.heightDp.dp)
                    .clip(shape)
                    .background(bgColor, shape)
                    .then(
                        if (btn.strokeEnabled) {
                            Modifier.border(
                                width = ((btn.strokeThicknessPercent / 100f) * 6f).coerceAtLeast(1f).dp,
                                color = if (isSelected) MonoWhite else strokeColor,
                                shape = shape,
                            )
                        } else if (isSelected) {
                            Modifier.border(2.dp, MonoWhite, shape)
                        } else {
                            Modifier
                        },
                    )
                    .pointerInput(btn.id, canvasWidthPx, canvasHeightPx) {
                        var savedUndo = false
                        detectDragGestures(
                            onDragStart = {
                                if (selectedButtonId != btn.id) {
                                    manualSideOverride = null
                                }
                                selectedJoystickId = null
                                selectedButtonId = btn.id
                                savedUndo = false
                            },
                            onDrag = { change, dragAmount ->
                                change.consume()
                                if (!savedUndo) {
                                    pushUndoState(workingLayout)
                                    savedUndo = true
                                }
                                val currentBtn = workingLayout.buttons.firstOrNull { it.id == btn.id } ?: return@detectDragGestures
                                val nextNormX = (currentBtn.normX + dragAmount.x / canvasWidthPx).coerceIn(0.02f, 0.98f)
                                val nextNormY = (currentBtn.normY + dragAmount.y / canvasHeightPx).coerceIn(0.03f, 0.97f)
                                updateSelectedButton { it.copy(normX = nextNormX, normY = nextNormY) }
                            },
                        )
                    }
                    .clickable {
                        if (selectedButtonId != btn.id) {
                            manualSideOverride = null
                        }
                        selectedJoystickId = null
                        selectedButtonId = btn.id
                    },
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = btn.text,
                    color = textColor,
                    fontSize = btn.textSizeSp.coerceIn(7f, 24f).sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }

        workingLayout.joysticks.forEach { joy ->
            val sizePx = with(density) { joy.sizeDp.dp.toPx() }
            val leftPx = (joy.normX * canvasWidthPx - sizePx / 2f).coerceIn(0f, (canvasWidthPx - sizePx).coerceAtLeast(0f))
            val topPx = (joy.normY * canvasHeightPx - sizePx / 2f).coerceIn(0f, (canvasHeightPx - sizePx).coerceAtLeast(0f))
            val isSelected = joy.id == selectedJoystickId
            val joyAlpha = (joy.opacityPercent / 100f).coerceIn(0.1f, 1f)
            val baseBgColor = parseComposeHexColor(joy.bgColorHex, MonoCharcoal)
                .copy(alpha = (0.55f * joyAlpha).coerceIn(0.08f, 0.9f))
            val baseStrokeColor = if (isSelected) {
                MonoWhite
            } else {
                parseComposeHexColor(joy.strokeColorHex, MonoBorderHighlight)
                    .copy(alpha = (0.85f * joyAlpha).coerceIn(0.15f, 1f))
            }
            val knobColor = parseComposeHexColor(joy.knobColorHex, Color(0xFFE0E0E0))
                .copy(alpha = (0.85f * joyAlpha).coerceIn(0.2f, 1f))
            val knobSizeDp = (joy.sizeDp * joy.knobScale.coerceIn(0.22f, 0.65f)).dp

            Box(
                modifier = Modifier
                    .offset { IntOffset(leftPx.roundToInt(), topPx.roundToInt()) }
                    .size(joy.sizeDp.dp)
                    .clip(CircleShape)
                    .background(baseBgColor, CircleShape)
                    .border(
                        width = if (isSelected) 2.5.dp else 1.5.dp,
                        color = baseStrokeColor,
                        shape = CircleShape,
                    )
                    .pointerInput(joy.id, canvasWidthPx, canvasHeightPx) {
                        var savedUndo = false
                        detectDragGestures(
                            onDragStart = {
                                if (selectedJoystickId != joy.id) {
                                    manualSideOverride = null
                                }
                                selectedButtonId = null
                                selectedJoystickId = joy.id
                                savedUndo = false
                            },
                            onDrag = { change, dragAmount ->
                                change.consume()
                                if (!savedUndo) {
                                    pushUndoState(workingLayout)
                                    savedUndo = true
                                }
                                val currentJoy = workingLayout.joysticks.firstOrNull { it.id == joy.id } ?: return@detectDragGestures
                                val nextNormX = (currentJoy.normX + dragAmount.x / canvasWidthPx).coerceIn(0.05f, 0.95f)
                                val nextNormY = (currentJoy.normY + dragAmount.y / canvasHeightPx).coerceIn(0.05f, 0.95f)
                                updateSelectedJoystick { it.copy(normX = nextNormX, normY = nextNormY) }
                            },
                        )
                    }
                    .clickable {
                        if (selectedJoystickId != joy.id) {
                            manualSideOverride = null
                        }
                        selectedButtonId = null
                        selectedJoystickId = joy.id
                    },
                contentAlignment = Alignment.Center,
            ) {
                Canvas(modifier = Modifier.fillMaxSize()) {
                    val radius = size.minDimension / 2f
                    val dzRadius = radius * joy.deadzoneFraction.coerceIn(0.05f, 0.45f)
                    drawCircle(
                        color = baseStrokeColor.copy(alpha = 0.35f),
                        radius = dzRadius,
                        style = Stroke(width = 1.dp.toPx()),
                    )
                    if (joy.forwardSprintLock) {
                        val lockY = center.y - radius * joy.sprintLockThreshold.coerceIn(0.5f, 0.98f)
                        drawCircle(
                            color = MonoWhite.copy(alpha = 0.85f),
                            radius = 3.5.dp.toPx(),
                            center = Offset(center.x, lockY),
                        )
                    }
                }
                Box(
                    modifier = Modifier
                        .size(knobSizeDp)
                        .clip(CircleShape)
                        .background(knobColor, CircleShape)
                        .border(1.5.dp, Color.White.copy(alpha = 0.65f), CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        text = "JOY",
                        color = MonoPitchBlack,
                        fontSize = 10.sp,
                        fontWeight = FontWeight.ExtraBold,
                        maxLines = 1,
                    )
                }
            }
        }

        var dockCollapsed by remember { mutableStateOf(false) }

        Surface(
            modifier = Modifier
                .offset { IntOffset(toolbarOffsetX.roundToInt(), toolbarOffsetY.roundToInt()) },
            shape = RoundedCornerShape(18.dp),
            color = MonoObsidian.copy(alpha = 0.96f),
            border = BorderStroke(1.dp, MonoBorderHighlight),
            tonalElevation = 10.dp,
            shadowElevation = 16.dp,
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 8.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Surface(
                    shape = RoundedCornerShape(50),
                    color = MonoCharcoalElevated,
                    border = BorderStroke(1.dp, MonoBorder),
                    modifier = Modifier
                        .height(38.dp)
                        .pointerInput(canvasWidthPx, canvasHeightPx) {
                            detectDragGestures { change, dragAmount ->
                                change.consume()
                                toolbarOffsetX = (toolbarOffsetX + dragAmount.x)
                                    .coerceIn(8f, (canvasWidthPx - 180f).coerceAtLeast(8f))
                                toolbarOffsetY = (toolbarOffsetY + dragAmount.y)
                                    .coerceIn(8f, (canvasHeightPx - 64f).coerceAtLeast(8f))
                            }
                        }
                        .clickable { dockCollapsed = !dockCollapsed },
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.DragIndicator,
                            contentDescription = "Drag Dock",
                            tint = MonoWhite,
                            modifier = Modifier.size(18.dp),
                        )
                        Text(
                            text = workingLayout.name,
                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                            color = MonoWhite,
                            maxLines = 1,
                        )
                        Icon(
                            imageVector = if (dockCollapsed) Icons.Rounded.UnfoldMore else Icons.Rounded.UnfoldLess,
                            contentDescription = "Collapse or Expand Dock",
                            tint = MonoMutedText,
                            modifier = Modifier.size(16.dp),
                        )
                    }
                }

                AnimatedVisibility(visible = !dockCollapsed) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        FilledTonalButton(
                            onClick = { showMenuDialog = true },
                            modifier = Modifier.height(38.dp),
                            shape = RoundedCornerShape(50),
                            colors = ButtonDefaults.filledTonalButtonColors(
                                containerColor = MonoCharcoalElevated,
                                contentColor = MonoWhite,
                            ),
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                        ) {
                            Icon(Icons.Rounded.Menu, contentDescription = null, modifier = Modifier.size(17.dp))
                            Spacer(Modifier.width(5.dp))
                            Text("Menu", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold))
                        }

                        Surface(
                            shape = RoundedCornerShape(50),
                            color = MonoCharcoalElevated,
                            border = BorderStroke(1.dp, MonoBorder),
                            modifier = Modifier.height(38.dp),
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                modifier = Modifier.padding(horizontal = 2.dp),
                            ) {
                                IconButton(
                                    onClick = {
                                        if (undoStack.isNotEmpty()) {
                                            val prev = undoStack.removeAt(undoStack.lastIndex)
                                            redoStack.add(workingLayout)
                                            workingLayout = prev
                                        }
                                    },
                                    enabled = undoStack.isNotEmpty(),
                                    modifier = Modifier.size(34.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.AutoMirrored.Rounded.Undo,
                                        contentDescription = "Undo",
                                        tint = if (undoStack.isNotEmpty()) MonoWhite else MonoDimText,
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                                IconButton(
                                    onClick = {
                                        if (redoStack.isNotEmpty()) {
                                            val next = redoStack.removeAt(redoStack.lastIndex)
                                            undoStack.add(workingLayout)
                                            workingLayout = next
                                        }
                                    },
                                    enabled = redoStack.isNotEmpty(),
                                    modifier = Modifier.size(34.dp),
                                ) {
                                    Icon(
                                        imageVector = Icons.AutoMirrored.Rounded.Redo,
                                        contentDescription = "Redo",
                                        tint = if (redoStack.isNotEmpty()) MonoWhite else MonoDimText,
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                            }
                        }

                        FilledTonalButton(
                            onClick = { showAddElementDialog = true },
                            modifier = Modifier.height(38.dp),
                            shape = RoundedCornerShape(50),
                            colors = ButtonDefaults.filledTonalButtonColors(
                                containerColor = MonoCharcoalElevated,
                                contentColor = MonoWhite,
                            ),
                            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
                        ) {
                            Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(17.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("Add", style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold))
                        }

                        if (selectedButton != null) {
                            FilledTonalIconButton(
                                onClick = {
                                    pushUndoState(workingLayout)
                                    val clone = selectedButton.copy(
                                        id = UUID.randomUUID().toString(),
                                        normX = (selectedButton.normX + 0.04f).coerceIn(0.04f, 0.94f),
                                        normY = (selectedButton.normY + 0.04f).coerceIn(0.04f, 0.94f),
                                    )
                                    workingLayout = workingLayout.copy(buttons = workingLayout.buttons + clone)
                                    selectedButtonId = clone.id
                                    statusBanner = "Copied '${selectedButton.text}' as an independent button."
                                },
                                modifier = Modifier.size(38.dp),
                                shape = CircleShape,
                                colors = IconButtonDefaults.filledTonalIconButtonColors(
                                    containerColor = MonoCharcoalElevated,
                                    contentColor = MonoWhite,
                                ),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.ContentCopy,
                                    contentDescription = "Copy Element",
                                    modifier = Modifier.size(17.dp),
                                )
                            }

                            FilledTonalIconButton(
                                onClick = {
                                    pushUndoState(workingLayout)
                                    workingLayout = workingLayout.copy(
                                        buttons = workingLayout.buttons.filterNot { it.id == selectedButton.id },
                                    )
                                    selectedButtonId = workingLayout.buttons.firstOrNull()?.id
                                    showPropertyDrawer = false
                                },
                                modifier = Modifier.size(38.dp),
                                shape = CircleShape,
                                colors = IconButtonDefaults.filledTonalIconButtonColors(
                                    containerColor = MonoCharcoalElevated,
                                    contentColor = MonoWhite,
                                ),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.DeleteOutline,
                                    contentDescription = "Delete Element",
                                    modifier = Modifier.size(18.dp),
                                )
                            }

                            Button(
                                onClick = { showPropertyDrawer = !showPropertyDrawer },
                                modifier = Modifier.height(38.dp),
                                shape = RoundedCornerShape(50),
                                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = if (showPropertyDrawer) MonoCharcoalElevated else MonoWhite,
                                    contentColor = if (showPropertyDrawer) MonoWhite else MonoPitchBlack,
                                ),
                            ) {
                                Icon(Icons.Rounded.Tune, contentDescription = null, modifier = Modifier.size(17.dp))
                                Spacer(Modifier.width(5.dp))
                                Text(
                                    text = "Property • ${selectedButton.text}",
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                )
                            }
                        } else if (selectedJoystick != null) {
                            FilledTonalIconButton(
                                onClick = {
                                    pushUndoState(workingLayout)
                                    workingLayout = workingLayout.copy(
                                        joysticks = workingLayout.joysticks.filterNot { it.id == selectedJoystick.id },
                                    )
                                    selectedJoystickId = workingLayout.joysticks.firstOrNull()?.id
                                    showPropertyDrawer = false
                                },
                                modifier = Modifier.size(38.dp),
                                shape = CircleShape,
                                colors = IconButtonDefaults.filledTonalIconButtonColors(
                                    containerColor = MonoCharcoalElevated,
                                    contentColor = MonoWhite,
                                ),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.DeleteOutline,
                                    contentDescription = "Delete Joystick",
                                    modifier = Modifier.size(18.dp),
                                )
                            }

                            Button(
                                onClick = { showPropertyDrawer = !showPropertyDrawer },
                                modifier = Modifier.height(38.dp),
                                shape = RoundedCornerShape(50),
                                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 0.dp),
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = if (showPropertyDrawer) MonoCharcoalElevated else MonoWhite,
                                    contentColor = if (showPropertyDrawer) MonoWhite else MonoPitchBlack,
                                ),
                            ) {
                                Icon(Icons.Rounded.Tune, contentDescription = null, modifier = Modifier.size(17.dp))
                                Spacer(Modifier.width(5.dp))
                                Text(
                                    text = "Property • Joystick",
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                )
                            }
                        }

                        FilledTonalIconButton(
                            onClick = {
                                if (!workingLayout.isDefault) { TouchControlsManager.saveCustomLayout(context, workingLayout, allowOverwriteExistingCustom = true) }
                                onSavedLayout(workingLayout)
                                if (!isInGameMode) {
                                    val act = context.findHostActivity()
                                    val win = act?.window
                                    if (win != null) {
                                        WindowCompat.getInsetsController(win, win.decorView).show(WindowInsetsCompat.Type.systemBars())
                                    }
                                    act?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
                                }
                                onExitEditor()
                            },
                            modifier = Modifier.size(38.dp),
                            shape = CircleShape,
                            colors = IconButtonDefaults.filledTonalIconButtonColors(
                                containerColor = MonoCharcoalElevated,
                                contentColor = MonoWhite,
                            ),
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Close,
                                contentDescription = "Close Editor",
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }
                }
            }
        }

        statusBanner?.let { msg ->
            Surface(
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .padding(bottom = 10.dp),
                shape = RoundedCornerShape(50),
                color = MonoCharcoalElevated,
                border = BorderStroke(1.dp, MonoBorderHighlight),
                shadowElevation = 8.dp,
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text(msg, color = MonoWhite, fontSize = 12.sp)
                    TextButton(
                        onClick = { statusBanner = null },
                        colors = ButtonDefaults.textButtonColors(contentColor = MonoWhite),
                    ) {
                        Text("OK", fontSize = 11.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }

        val autoDockLeft = (selectedButton?.normX ?: selectedJoystick?.normX ?: 0.5f) > 0.50f
        val dockOnLeft = manualSideOverride ?: autoDockLeft
        val panelAlignment = if (dockOnLeft) Alignment.CenterStart else Alignment.CenterEnd

        AnimatedVisibility(
            visible = showPropertyDrawer && (selectedButton != null || selectedJoystick != null),
            enter = slideInHorizontally(
                animationSpec = tween(220),
                initialOffsetX = { fullWidth -> if (dockOnLeft) -fullWidth else fullWidth },
            ) + fadeIn(tween(180)),
            exit = slideOutHorizontally(
                animationSpec = tween(180),
                targetOffsetX = { fullWidth -> if (dockOnLeft) -fullWidth else fullWidth },
            ) + fadeOut(tween(150)),
            modifier = Modifier.align(panelAlignment),
        ) {
            if (selectedButton != null) {
                Surface(
                    modifier = Modifier
                        .padding(
                            start = if (dockOnLeft) 10.dp else 0.dp,
                            end = if (dockOnLeft) 0.dp else 10.dp,
                            top = 10.dp,
                            bottom = 10.dp,
                        )
                        .fillMaxHeight()
                        .width(348.dp),
                    shape = RoundedCornerShape(20.dp),
                    color = MonoObsidian.copy(alpha = 0.96f),
                    border = BorderStroke(1.dp, MonoBorderHighlight),
                    tonalElevation = 12.dp,
                    shadowElevation = 20.dp,
                ) {
                    Column(modifier = Modifier.fillMaxSize()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(start = 14.dp, end = 8.dp, top = 10.dp, bottom = 6.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                modifier = Modifier.weight(1f),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(14.dp),
                                    color = MonoWhite,
                                ) {
                                    Text(
                                        text = selectedButton.text,
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.ExtraBold),
                                        color = MonoPitchBlack,
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                                    )
                                }
                                Column {
                                    Text(
                                        text = "Element Properties",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = MonoWhite,
                                    )
                                    Text(
                                        text = "X ${(selectedButton.normX * 100).roundToInt()}% • Y ${(selectedButton.normY * 100).roundToInt()}% • ${if (dockOnLeft) "Left Dock" else "Right Dock"}",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MonoMutedText,
                                    )
                                }
                            }

                            Row(verticalAlignment = Alignment.CenterVertically) {
                                FilledTonalIconButton(
                                    onClick = { manualSideOverride = !dockOnLeft },
                                    modifier = Modifier.size(32.dp),
                                    shape = CircleShape,
                                    colors = IconButtonDefaults.filledTonalIconButtonColors(
                                        containerColor = MonoCharcoalElevated,
                                        contentColor = MonoWhite,
                                    ),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.SwapHoriz,
                                        contentDescription = "Flip Panel Side",
                                        modifier = Modifier.size(17.dp),
                                    )
                                }
                                IconButton(
                                    onClick = { showPropertyDrawer = false },
                                    modifier = Modifier.size(32.dp),
                                ) {
                                    Icon(
                                        Icons.Default.Close,
                                        contentDescription = "Close",
                                        tint = MonoWhite,
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                            }
                        }

                        Surface(
                            shape = RoundedCornerShape(50),
                            color = MonoCharcoal,
                            border = BorderStroke(1.dp, MonoBorder),
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 4.dp),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(3.dp),
                                horizontalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                listOf("Size & Text", "Events (1–4)", "Appearance").forEachIndexed { idx, title ->
                                    val selected = activePropertyTab == idx
                                    Surface(
                                        shape = RoundedCornerShape(50),
                                        color = if (selected) MonoWhite else Color.Transparent,
                                        modifier = Modifier
                                            .weight(1f)
                                            .clickable { activePropertyTab = idx },
                                    ) {
                                        Text(
                                            text = title,
                                            fontSize = 11.sp,
                                            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                            color = if (selected) MonoPitchBlack else MonoMutedText,
                                            textAlign = TextAlign.Center,
                                            modifier = Modifier.padding(vertical = 7.dp, horizontal = 4.dp),
                                        )
                                    }
                                }
                            }
                        }

                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .verticalScroll(rememberScrollState())
                                .padding(horizontal = 12.dp, vertical = 8.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            when (activePropertyTab) {
                                0 -> {
                                    PropertySectionCard {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            Text(
                                                text = "Dimensions (${selectedButton.widthDp.roundToInt()} × ${selectedButton.heightDp.roundToInt()} dp)",
                                                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                                color = MonoWhite,
                                            )
                                            FilterChip(
                                                selected = selectedButton.linkDimensions,
                                                onClick = {
                                                    pushUndoState(workingLayout)
                                                    val nextLink = !selectedButton.linkDimensions
                                                    updateSelectedButton {
                                                        if (nextLink) {
                                                            it.copy(linkDimensions = true, heightDp = it.widthDp)
                                                        } else {
                                                            it.copy(linkDimensions = false)
                                                        }
                                                    }
                                                },
                                                shape = RoundedCornerShape(50),
                                                colors = editorFilterChipColors(),
                                                border = FilterChipDefaults.filterChipBorder(
                                                    enabled = true,
                                                    selected = selectedButton.linkDimensions,
                                                    borderColor = MonoBorder,
                                                    selectedBorderColor = MonoWhite,
                                                ),
                                                label = { Text(if (selectedButton.linkDimensions) "Linked" else "Unlinked", fontSize = 11.sp) },
                                                leadingIcon = {
                                                    Icon(
                                                        imageVector = if (selectedButton.linkDimensions) Icons.Default.Link else Icons.Default.LinkOff,
                                                        contentDescription = null,
                                                        modifier = Modifier.size(14.dp),
                                                    )
                                                },
                                            )
                                        }

                                        Text("Width: ${selectedButton.widthDp.roundToInt()} dp", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.widthDp,
                                            onValueChange = { w ->
                                                updateSelectedButton {
                                                    if (it.linkDimensions) it.copy(widthDp = w, heightDp = w) else it.copy(widthDp = w)
                                                }
                                            },
                                            valueRange = 24f..180f,
                                            colors = editorSliderColors(),
                                        )

                                        Text("Height: ${selectedButton.heightDp.roundToInt()} dp", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.heightDp,
                                            onValueChange = { h ->
                                                updateSelectedButton {
                                                    if (it.linkDimensions) it.copy(widthDp = h, heightDp = h) else it.copy(heightDp = h)
                                                }
                                            },
                                            valueRange = 24f..180f,
                                            colors = editorSliderColors(),
                                        )
                                    }

                                    PropertySectionCard {
                                        Text(
                                            text = "Master Opacity (${selectedButton.opacityPercent}%)",
                                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                            color = MonoWhite,
                                        )
                                        Slider(
                                            value = selectedButton.opacityPercent.toFloat(),
                                            onValueChange = { op ->
                                                updateSelectedButton { it.copy(opacityPercent = op.roundToInt().coerceIn(1, 100)) }
                                            },
                                            valueRange = 1f..100f,
                                            colors = editorSliderColors(),
                                        )
                                    }

                                    PropertySectionCard {
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.SpaceBetween,
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            Column {
                                                Text(
                                                    text = "Button Label",
                                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                                    color = MonoWhite,
                                                )
                                                Text(
                                                    text = "\"${selectedButton.text}\"",
                                                    color = MonoMutedText,
                                                    fontSize = 12.sp,
                                                    fontWeight = FontWeight.SemiBold,
                                                )
                                            }
                                            FilledTonalButton(
                                                onClick = { showButtonTextDialog = true },
                                                shape = RoundedCornerShape(50),
                                                colors = ButtonDefaults.filledTonalButtonColors(
                                                    containerColor = MonoCharcoalElevated,
                                                    contentColor = MonoWhite,
                                                ),
                                            ) {
                                                Text("Rename")
                                            }
                                        }
                                        Spacer(modifier = Modifier.height(6.dp))
                                        Text(
                                            text = "Text Size (${selectedButton.textSizeSp.roundToInt()} sp)",
                                            color = MonoMutedText,
                                            fontSize = 11.sp,
                                        )
                                        Slider(
                                            value = selectedButton.textSizeSp,
                                            onValueChange = { sz ->
                                                updateSelectedButton { it.copy(textSizeSp = sz.coerceIn(7f, 22f)) }
                                            },
                                            valueRange = 7f..22f,
                                            colors = editorSliderColors(),
                                        )
                                    }

                                    PropertySectionCard {
                                        Text(
                                            text = "Visibility Condition",
                                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                            color = MonoWhite,
                                        )
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                                        ) {
                                            ButtonVisibilityMode.entries.forEach { mode ->
                                                val isModeSelected = selectedButton.visibilityMode == mode
                                                FilterChip(
                                                    selected = isModeSelected,
                                                    onClick = {
                                                        pushUndoState(workingLayout)
                                                        updateSelectedButton { it.copy(visibilityMode = mode) }
                                                    },
                                                    shape = RoundedCornerShape(50),
                                                    colors = editorFilterChipColors(),
                                                    border = FilterChipDefaults.filterChipBorder(
                                                        enabled = true,
                                                        selected = isModeSelected,
                                                        borderColor = MonoBorder,
                                                        selectedBorderColor = MonoWhite,
                                                    ),
                                                    label = { Text(mode.displayName, fontSize = 11.sp, maxLines = 1) },
                                                )
                                            }
                                        }
                                    }

                                    PropertySectionCard {
                                        Text(
                                            text = "Align & Duplicate",
                                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                            color = MonoWhite,
                                        )
                                        Row(
                                            modifier = Modifier.fillMaxWidth(),
                                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                                        ) {
                                            FilledTonalButton(
                                                onClick = {
                                                    pushUndoState(workingLayout)
                                                    updateSelectedButton { it.copy(normX = 0.5f) }
                                                },
                                                modifier = Modifier.weight(1f),
                                                contentPadding = PaddingValues(horizontal = 6.dp, vertical = 4.dp),
                                                shape = RoundedCornerShape(50),
                                                colors = ButtonDefaults.filledTonalButtonColors(
                                                    containerColor = MonoCharcoalElevated,
                                                    contentColor = MonoWhite,
                                                ),
                                            ) {
                                                Text("Center X", fontSize = 11.sp, maxLines = 1)
                                            }
                                            FilledTonalButton(
                                                onClick = {
                                                    pushUndoState(workingLayout)
                                                    updateSelectedButton { it.copy(normY = 0.5f) }
                                                },
                                                modifier = Modifier.weight(1f),
                                                contentPadding = PaddingValues(horizontal = 6.dp, vertical = 4.dp),
                                                shape = RoundedCornerShape(50),
                                                colors = ButtonDefaults.filledTonalButtonColors(
                                                    containerColor = MonoCharcoalElevated,
                                                    contentColor = MonoWhite,
                                                ),
                                            ) {
                                                Text("Center Y", fontSize = 11.sp, maxLines = 1)
                                            }
                                            Button(
                                                onClick = {
                                                    pushUndoState(workingLayout)
                                                    val clone = selectedButton.copy(
                                                        id = java.util.UUID.randomUUID().toString(),
                                                        normX = (selectedButton.normX + 0.04f).coerceIn(0.05f, 0.95f),
                                                        normY = (selectedButton.normY + 0.04f).coerceIn(0.05f, 0.95f),
                                                    )
                                                    workingLayout = workingLayout.copy(buttons = workingLayout.buttons + clone)
                                                    selectedButtonId = clone.id
                                                },
                                                modifier = Modifier.weight(1f),
                                                contentPadding = PaddingValues(horizontal = 6.dp, vertical = 4.dp),
                                                shape = RoundedCornerShape(50),
                                                colors = ButtonDefaults.buttonColors(
                                                    containerColor = MonoWhite,
                                                    contentColor = MonoPitchBlack,
                                                ),
                                            ) {
                                                Text("Clone", fontSize = 11.sp, maxLines = 1, fontWeight = FontWeight.Bold)
                                            }
                                        }
                                    }
                                }

                                1 -> {
                                    val slots = selectedButton.normalizedSlots()
                                    PropertySectionCard {
                                        Text(
                                            text = "Event Chain (1 → 4)",
                                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                            color = MonoWhite,
                                        )
                                        Surface(
                                            shape = RoundedCornerShape(14.dp),
                                            color = MonoCharcoalElevated,
                                            border = BorderStroke(1.dp, MonoBorder),
                                            modifier = Modifier.fillMaxWidth(),
                                        ) {
                                            Text(
                                                text = slots.mapIndexed { idx, s ->
                                                    if (s.isAssigned) s.label else "SLOT ${idx + 1}"
                                                }.joinToString(" → "),
                                                modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp),
                                                color = MonoWhite,
                                                fontSize = 11.sp,
                                                fontWeight = FontWeight.Bold,
                                            )
                                        }

                                        slots.forEachIndexed { idx, slot ->
                                            Surface(
                                                shape = RoundedCornerShape(14.dp),
                                                color = MonoObsidian,
                                                border = BorderStroke(1.dp, MonoBorder),
                                                modifier = Modifier.fillMaxWidth(),
                                            ) {
                                                Row(
                                                    modifier = Modifier
                                                        .fillMaxWidth()
                                                        .padding(horizontal = 10.dp, vertical = 7.dp),
                                                    horizontalArrangement = Arrangement.SpaceBetween,
                                                    verticalAlignment = Alignment.CenterVertically,
                                                ) {
                                                    Column(modifier = Modifier.weight(1f)) {
                                                        Text(
                                                            text = "Slot ${idx + 1}: ${if (slot.isAssigned) slot.label else "Empty"}",
                                                            color = MonoWhite,
                                                            fontSize = 12.sp,
                                                            fontWeight = FontWeight.SemiBold,
                                                        )
                                                        Text(
                                                            text = if (slot.isAssigned) "${slot.type.name} (${slot.value})" else "Unbound slot",
                                                            color = MonoMutedText,
                                                            fontSize = 10.sp,
                                                        )
                                                    }
                                                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                                        if (slot.isAssigned) {
                                                            TextButton(
                                                                onClick = {
                                                                    pushUndoState(workingLayout)
                                                                    val nextSlots = selectedButton.normalizedSlots().toMutableList()
                                                                    nextSlots[idx] = ControlEventSlot()
                                                                    updateSelectedButton { it.copy(slots = nextSlots) }
                                                                },
                                                                contentPadding = PaddingValues(horizontal = 6.dp),
                                                                colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                                                            ) {
                                                                Text("Clear", fontSize = 11.sp)
                                                            }
                                                        }
                                                        FilledTonalButton(
                                                            onClick = {
                                                                activeSlotIndexForPicker = idx
                                                                showEventTypeDialog = true
                                                            },
                                                            shape = RoundedCornerShape(50),
                                                            colors = ButtonDefaults.filledTonalButtonColors(
                                                                containerColor = MonoCharcoalElevated,
                                                                contentColor = MonoWhite,
                                                            ),
                                                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 0.dp),
                                                            modifier = Modifier.height(32.dp),
                                                        ) {
                                                            Text(if (slot.isAssigned) "Change" else "Bind", fontSize = 11.sp)
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    PropertySectionCard {
                                        EditorSwitchRow(
                                            title = "Toggleable",
                                            subtitle = "Latches ON/OFF when tapped (Sneak / Mouse / HUD)",
                                            checked = selectedButton.toggleable,
                                            onCheckedChange = { v ->
                                                pushUndoState(workingLayout)
                                                updateSelectedButton { it.copy(toggleable = v) }
                                            },
                                        )
                                        HorizontalDivider(color = MonoBorder)
                                        EditorSwitchRow(
                                            title = "Swipe",
                                            subtitle = "Slide finger across swipe buttons smoothly",
                                            checked = selectedButton.swipe,
                                            onCheckedChange = { v ->
                                                pushUndoState(workingLayout)
                                                updateSelectedButton { it.copy(swipe = v) }
                                            },
                                        )
                                        HorizontalDivider(color = MonoBorder)
                                        EditorSwitchRow(
                                            title = "Pass-Through Camera",
                                            subtitle = "Passes drag movement to 3D camera (Jump / PRI / SEC)",
                                            checked = selectedButton.passThrough,
                                            onCheckedChange = { v ->
                                                pushUndoState(workingLayout)
                                                updateSelectedButton { it.copy(passThrough = v) }
                                            },
                                        )
                                    }
                                }

                                2 -> {
                                    PropertySectionCard {
                                        ColorPickerRow(
                                            title = "Background Fill",
                                            hex = selectedButton.bgColorHex,
                                            onOpenWheel = { activeColorTarget = "bg" },
                                        )
                                        Text(
                                            text = "Background Transparency: ${selectedButton.bgTransparencyPercent}%",
                                            color = MonoMutedText,
                                            fontSize = 11.sp,
                                        )
                                        Slider(
                                            value = selectedButton.bgTransparencyPercent.toFloat(),
                                            onValueChange = { t ->
                                                updateSelectedButton { it.copy(bgTransparencyPercent = t.roundToInt().coerceIn(0, 100)) }
                                            },
                                            valueRange = 0f..100f,
                                            colors = editorSliderColors(),
                                        )
                                    }

                                    PropertySectionCard {
                                        EditorSwitchRow(
                                            title = "Border Stroke",
                                            subtitle = "Draw customizable outline around button",
                                            checked = selectedButton.strokeEnabled,
                                            onCheckedChange = { v ->
                                                pushUndoState(workingLayout)
                                                updateSelectedButton { it.copy(strokeEnabled = v) }
                                            },
                                        )
                                        if (selectedButton.strokeEnabled) {
                                            ColorPickerRow(
                                                title = "Stroke Color",
                                                hex = selectedButton.strokeColorHex,
                                                onOpenWheel = { activeColorTarget = "stroke" },
                                            )
                                            Text("Thickness: ${selectedButton.strokeThicknessPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                            Slider(
                                                value = selectedButton.strokeThicknessPercent.toFloat(),
                                                onValueChange = { v ->
                                                    updateSelectedButton { it.copy(strokeThicknessPercent = v.roundToInt().coerceIn(1, 100)) }
                                                },
                                                valueRange = 1f..100f,
                                                colors = editorSliderColors(),
                                            )
                                            Text("Stroke Transparency: ${selectedButton.strokeTransparencyPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                            Slider(
                                                value = selectedButton.strokeTransparencyPercent.toFloat(),
                                                onValueChange = { v ->
                                                    updateSelectedButton { it.copy(strokeTransparencyPercent = v.roundToInt().coerceIn(1, 100)) }
                                                },
                                                valueRange = 1f..100f,
                                                colors = editorSliderColors(),
                                            )
                                        }
                                    }

                                    PropertySectionCard {
                                        Text(
                                            text = "Shape Preset & Corners",
                                            style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                            color = MonoWhite,
                                        )
                                        Row(
                                            modifier = Modifier
                                                .fillMaxWidth()
                                                .horizontalScroll(rememberScrollState()),
                                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                                        ) {
                                            ButtonShapePreset.entries.forEach { preset ->
                                                val isPresetSelected = selectedButton.shapePreset == preset
                                                FilterChip(
                                                    selected = isPresetSelected,
                                                    onClick = {
                                                        pushUndoState(workingLayout)
                                                        val defaultCorner = when (preset) {
                                                            ButtonShapePreset.SHARP -> 0
                                                            ButtonShapePreset.PILL -> 100
                                                            ButtonShapePreset.ROUNDED -> 28
                                                            ButtonShapePreset.SQUIRCLE -> 38
                                                            ButtonShapePreset.CUT_CORNER -> selectedButton.cornerTopLeftPercent
                                                        }
                                                        updateSelectedButton {
                                                            it.copy(
                                                                shapePreset = preset,
                                                                cornerTopLeftPercent = defaultCorner,
                                                                cornerTopRightPercent = defaultCorner,
                                                                cornerBottomRightPercent = defaultCorner,
                                                                cornerBottomLeftPercent = defaultCorner,
                                                            )
                                                        }
                                                    },
                                                    shape = RoundedCornerShape(50),
                                                    colors = editorFilterChipColors(),
                                                    border = FilterChipDefaults.filterChipBorder(
                                                        enabled = true,
                                                        selected = isPresetSelected,
                                                        borderColor = MonoBorder,
                                                        selectedBorderColor = MonoWhite,
                                                    ),
                                                    label = { Text(preset.displayName, fontSize = 11.sp) },
                                                )
                                            }
                                        }

                                        Text("Top-Left: ${selectedButton.cornerTopLeftPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.cornerTopLeftPercent.toFloat(),
                                            onValueChange = { v ->
                                                updateSelectedButton {
                                                    it.copy(shapePreset = ButtonShapePreset.CUT_CORNER, cornerTopLeftPercent = v.roundToInt().coerceIn(0, 100))
                                                }
                                            },
                                            valueRange = 0f..100f,
                                            colors = editorSliderColors(),
                                        )
                                        Text("Top-Right: ${selectedButton.cornerTopRightPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.cornerTopRightPercent.toFloat(),
                                            onValueChange = { v ->
                                                updateSelectedButton {
                                                    it.copy(shapePreset = ButtonShapePreset.CUT_CORNER, cornerTopRightPercent = v.roundToInt().coerceIn(0, 100))
                                                }
                                            },
                                            valueRange = 0f..100f,
                                            colors = editorSliderColors(),
                                        )
                                        Text("Bottom-Right: ${selectedButton.cornerBottomRightPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.cornerBottomRightPercent.toFloat(),
                                            onValueChange = { v ->
                                                updateSelectedButton {
                                                    it.copy(shapePreset = ButtonShapePreset.CUT_CORNER, cornerBottomRightPercent = v.roundToInt().coerceIn(0, 100))
                                                }
                                            },
                                            valueRange = 0f..100f,
                                            colors = editorSliderColors(),
                                        )
                                        Text("Bottom-Left: ${selectedButton.cornerBottomLeftPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.cornerBottomLeftPercent.toFloat(),
                                            onValueChange = { v ->
                                                updateSelectedButton {
                                                    it.copy(shapePreset = ButtonShapePreset.CUT_CORNER, cornerBottomLeftPercent = v.roundToInt().coerceIn(0, 100))
                                                }
                                            },
                                            valueRange = 0f..100f,
                                            colors = editorSliderColors(),
                                        )
                                    }

                                    PropertySectionCard {
                                        ColorPickerRow(
                                            title = "Label Text Color",
                                            hex = selectedButton.textColorHex,
                                            onOpenWheel = { activeColorTarget = "text" },
                                        )
                                        Text("Text Opacity: ${selectedButton.textOpacityPercent}%", color = MonoMutedText, fontSize = 11.sp)
                                        Slider(
                                            value = selectedButton.textOpacityPercent.toFloat(),
                                            onValueChange = { v ->
                                                updateSelectedButton { it.copy(textOpacityPercent = v.roundToInt().coerceIn(1, 100)) }
                                            },
                                            valueRange = 1f..100f,
                                            colors = editorSliderColors(),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            } else if (selectedJoystick != null) {
                Surface(
                    modifier = Modifier
                        .padding(
                            start = if (dockOnLeft) 10.dp else 0.dp,
                            end = if (dockOnLeft) 0.dp else 10.dp,
                            top = 10.dp,
                            bottom = 10.dp,
                        )
                        .fillMaxHeight()
                        .width(348.dp),
                    shape = RoundedCornerShape(20.dp),
                    color = MonoObsidian.copy(alpha = 0.96f),
                    border = BorderStroke(1.dp, MonoBorderHighlight),
                    tonalElevation = 12.dp,
                    shadowElevation = 20.dp,
                ) {
                    Column(modifier = Modifier.fillMaxSize()) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(start = 14.dp, end = 8.dp, top = 10.dp, bottom = 6.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                modifier = Modifier.weight(1f),
                            ) {
                                Surface(
                                    shape = RoundedCornerShape(14.dp),
                                    color = MonoWhite,
                                ) {
                                    Text(
                                        text = "JOY",
                                        style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.ExtraBold),
                                        color = MonoPitchBlack,
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
                                    )
                                }
                                Column {
                                    Text(
                                        text = "Joystick Properties",
                                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold),
                                        color = MonoWhite,
                                    )
                                    Text(
                                        text = "X ${(selectedJoystick.normX * 100).roundToInt()}% • Y ${(selectedJoystick.normY * 100).roundToInt()}% • ${if (dockOnLeft) "Left Dock" else "Right Dock"}",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = MonoMutedText,
                                    )
                                }
                            }

                            Row(verticalAlignment = Alignment.CenterVertically) {
                                FilledTonalIconButton(
                                    onClick = { manualSideOverride = !dockOnLeft },
                                    modifier = Modifier.size(32.dp),
                                    shape = CircleShape,
                                    colors = IconButtonDefaults.filledTonalIconButtonColors(
                                        containerColor = MonoCharcoalElevated,
                                        contentColor = MonoWhite,
                                    ),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.SwapHoriz,
                                        contentDescription = "Flip Panel Side",
                                        modifier = Modifier.size(17.dp),
                                    )
                                }
                                IconButton(
                                    onClick = { showPropertyDrawer = false },
                                    modifier = Modifier.size(32.dp),
                                ) {
                                    Icon(
                                        Icons.Default.Close,
                                        contentDescription = "Close",
                                        tint = MonoWhite,
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                            }
                        }

                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .verticalScroll(rememberScrollState())
                                .padding(horizontal = 12.dp, vertical = 8.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            PropertySectionCard {
                                Text(
                                    text = "Joystick Size (${selectedJoystick.sizeDp.roundToInt()} dp)",
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                    color = MonoWhite,
                                )
                                Slider(
                                    value = selectedJoystick.sizeDp.coerceIn(80f, 200f),
                                    onValueChange = { sz ->
                                        updateSelectedJoystick { it.copy(sizeDp = sz.coerceIn(80f, 200f)) }
                                    },
                                    valueRange = 80f..200f,
                                    colors = editorSliderColors(),
                                )
                            }

                            PropertySectionCard {
                                Text(
                                    text = "Deadzone (${(selectedJoystick.deadzoneFraction * 100f).roundToInt()}%)",
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                    color = MonoWhite,
                                )
                                Slider(
                                    value = selectedJoystick.deadzoneFraction.coerceIn(0.05f, 0.45f),
                                    onValueChange = { dz ->
                                        updateSelectedJoystick { it.copy(deadzoneFraction = dz.coerceIn(0.05f, 0.45f)) }
                                    },
                                    valueRange = 0.05f..0.45f,
                                    colors = editorSliderColors(),
                                )
                            }

                            PropertySectionCard {
                                Text(
                                    text = "Opacity (${selectedJoystick.opacityPercent}%)",
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                    color = MonoWhite,
                                )
                                Slider(
                                    value = selectedJoystick.opacityPercent.toFloat().coerceIn(10f, 100f),
                                    onValueChange = { op ->
                                        updateSelectedJoystick { it.copy(opacityPercent = op.roundToInt().coerceIn(10, 100)) }
                                    },
                                    valueRange = 10f..100f,
                                    colors = editorSliderColors(),
                                )
                            }

                            PropertySectionCard {
                                EditorSwitchRow(
                                    title = "Forward Sprint Lock",
                                    subtitle = "Locks W + Sprint when dragged straight up past threshold",
                                    checked = selectedJoystick.forwardSprintLock,
                                    onCheckedChange = { enabled ->
                                        pushUndoState(workingLayout)
                                        updateSelectedJoystick { it.copy(forwardSprintLock = enabled) }
                                    },
                                )
                            }

                            PropertySectionCard {
                                Text(
                                    text = "Visibility Condition",
                                    style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold),
                                    color = MonoWhite,
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    ButtonVisibilityMode.entries.forEach { mode ->
                                        val isModeSelected = selectedJoystick.visibilityMode == mode
                                        FilterChip(
                                            selected = isModeSelected,
                                            onClick = {
                                                pushUndoState(workingLayout)
                                                updateSelectedJoystick { it.copy(visibilityMode = mode) }
                                            },
                                            shape = RoundedCornerShape(50),
                                            colors = editorFilterChipColors(),
                                            border = FilterChipDefaults.filterChipBorder(
                                                enabled = true,
                                                selected = isModeSelected,
                                                borderColor = MonoBorder,
                                                selectedBorderColor = MonoWhite,
                                            ),
                                            label = { Text(mode.displayName, fontSize = 11.sp, maxLines = 1) },
                                        )
                                    }
                                }
                            }

                            OutlinedButton(
                                onClick = {
                                    pushUndoState(workingLayout)
                                    workingLayout = workingLayout.copy(
                                        joysticks = workingLayout.joysticks.filterNot { it.id == selectedJoystick.id },
                                    )
                                    selectedJoystickId = workingLayout.joysticks.firstOrNull()?.id
                                    showPropertyDrawer = false
                                },
                                colors = ButtonDefaults.outlinedButtonColors(
                                    containerColor = MonoCharcoalElevated,
                                    contentColor = MonoWhite,
                                ),
                                border = BorderStroke(1.dp, MonoBorderHighlight),
                                shape = RoundedCornerShape(50),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Icon(Icons.Rounded.DeleteOutline, contentDescription = null, modifier = Modifier.size(18.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("Delete Joystick", fontWeight = FontWeight.Bold)
                            }
                        }
                    }
                }
            }
        }
    }

    if (showMenuDialog) {
        var editableName by remember(workingLayout.name) { mutableStateOf(workingLayout.name) }
        var editableAuthor by remember(workingLayout.author) { mutableStateOf(workingLayout.author) }
        val isDefault = workingLayout.isDefault || workingLayout.name.equals(TouchControlsManager.DEFAULT_LAYOUT_NAME, ignoreCase = true)

        EditorLandscapeDialog(
            title = "Control Editor Menu",
            subtitle = if (isDefault) "Default Control is read-only — use Save as New Control to customize" else "Edit layout metadata or save changes",
            widthFraction = 0.68f,
            onDismiss = { showMenuDialog = false },
            actions = {
                TextButton(
                    onClick = { showMenuDialog = false },
                    colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                ) {
                    Text("Close")
                }
            },
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedTextField(
                    value = editableName,
                    onValueChange = { editableName = it },
                    enabled = !isDefault,
                    label = { Text("Control Name") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    colors = editorOutlinedTextFieldColors(),
                    modifier = Modifier.weight(1f),
                )
                OutlinedTextField(
                    value = if (isDefault) TouchControlsManager.DEFAULT_AUTHOR else editableAuthor,
                    onValueChange = { editableAuthor = it },
                    enabled = !isDefault,
                    label = { Text("Author") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    colors = editorOutlinedTextFieldColors(),
                    modifier = Modifier.weight(1f),
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Button(
                    onClick = {
                        val updated = workingLayout.copy(
                            name = editableName.trim(),
                            author = editableAuthor.trim().ifBlank { TouchControlsManager.DEFAULT_AUTHOR },
                            isDefault = false,
                        )
                        val res = TouchControlsManager.saveCustomLayout(
                            context = context,
                            layout = updated,
                            allowOverwriteExistingCustom = true,
                        )
                        res.onSuccess { saved ->
                            workingLayout = saved
                            onSavedLayout(saved)
                            statusBanner = "Saved control '${saved.name}' to Touch_Controls/"
                            showMenuDialog = false
                        }.onFailure { err ->
                            statusBanner = err.message ?: "Failed to save control."
                        }
                    },
                    enabled = !isDefault,
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MonoWhite,
                        contentColor = MonoPitchBlack,
                        disabledContainerColor = MonoCharcoal,
                        disabledContentColor = MonoDimText,
                    ),
                    modifier = Modifier.weight(1f),
                ) {
                    Text(
                        text = if (isDefault) "Save (Locked for Default)" else "Save Control",
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        fontWeight = FontWeight.Bold,
                    )
                }
                FilledTonalButton(
                    onClick = {
                        showMenuDialog = false
                        showSaveAsNewDialog = true
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = MonoCharcoalElevated,
                        contentColor = MonoWhite,
                    ),
                    modifier = Modifier.weight(1f),
                ) {
                    Text("Save as New Control", maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
            OutlinedButton(
                onClick = {
                    showMenuDialog = false
                    showResetConfirmDialog = true
                },
                shape = RoundedCornerShape(50),
                border = BorderStroke(1.dp, MonoBorderHighlight),
                colors = ButtonDefaults.outlinedButtonColors(
                    containerColor = MonoCharcoalElevated,
                    contentColor = MonoWhite,
                ),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text("Reset All Buttons to Default Layout", color = MonoWhite)
            }
        }
    }

    if (showSaveAsNewDialog) {
        var newName by remember { mutableStateOf("") }
        var newAuthor by remember { mutableStateOf(TouchControlsManager.DEFAULT_AUTHOR) }
        var errorMsg by remember { mutableStateOf<String?>(null) }

        EditorLandscapeDialog(
            title = "Save as a New Control",
            subtitle = "Saves a new JSON control profile inside Touch_Controls/",
            widthFraction = 0.66f,
            onDismiss = { showSaveAsNewDialog = false },
            actions = {
                TextButton(
                    onClick = { showSaveAsNewDialog = false },
                    colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                ) {
                    Text("Cancel")
                }
                Button(
                    onClick = {
                        val candidate = workingLayout.copy(
                            name = newName.trim(),
                            author = newAuthor.trim().ifBlank { TouchControlsManager.DEFAULT_AUTHOR },
                            isDefault = false,
                        )
                        TouchControlsManager.saveCustomLayout(
                            context = context,
                            layout = candidate,
                            allowOverwriteExistingCustom = false,
                        ).onSuccess { saved ->
                            workingLayout = saved
                            onSavedLayout(saved)
                            statusBanner = "Saved new layout '${saved.name}.json' in Touch_Controls/"
                            showSaveAsNewDialog = false
                        }.onFailure { err ->
                            errorMsg = err.message
                        }
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MonoWhite,
                        contentColor = MonoPitchBlack,
                    ),
                ) {
                    Text("Save Layout", fontWeight = FontWeight.Bold)
                }
            },
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedTextField(
                    value = newName,
                    onValueChange = {
                        newName = it
                        errorMsg = null
                    },
                    label = { Text("New Control Name") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    colors = editorOutlinedTextFieldColors(),
                    modifier = Modifier.weight(1f),
                )
                OutlinedTextField(
                    value = newAuthor,
                    onValueChange = { newAuthor = it },
                    label = { Text("Author") },
                    singleLine = true,
                    shape = RoundedCornerShape(14.dp),
                    colors = editorOutlinedTextFieldColors(),
                    modifier = Modifier.weight(1f),
                )
            }
            errorMsg?.let {
                Text(it, color = MonoWhite, style = MaterialTheme.typography.bodySmall)
            }
        }
    }

    if (showResetConfirmDialog) {
        EditorLandscapeDialog(
            title = "Reset All Elements?",
            subtitle = "Restores the default WASD + PRI/SEC/Sneak/Jump/Mouse/HUD layout",
            widthFraction = 0.56f,
            onDismiss = { showResetConfirmDialog = false },
            actions = {
                TextButton(
                    onClick = { showResetConfirmDialog = false },
                    colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                ) {
                    Text("Cancel")
                }
                Button(
                    onClick = {
                        pushUndoState(workingLayout)
                        val def = TouchControlsManager.buildDefaultLayout()
                        workingLayout = workingLayout.copy(buttons = def.buttons, joysticks = def.joysticks)
                        selectedButtonId = workingLayout.buttons.firstOrNull()?.id
                        selectedJoystickId = null
                        showResetConfirmDialog = false
                        statusBanner = "Reset all buttons to Default layout."
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MonoWhite,
                        contentColor = MonoPitchBlack,
                    ),
                ) {
                    Text("Yes, Reset All", fontWeight = FontWeight.Bold)
                }
            },
        ) {
            Text(
                text = "Your current unsaved button placements will be replaced with the default control set (you can still Undo).",
                style = MaterialTheme.typography.bodyMedium,
                color = MonoMutedText,
            )
        }
    }

    if (showAddElementDialog) {
        EditorLandscapeDialog(
            title = "Add Control Element",
            subtitle = "Choose an element template to drop onto the canvas",
            widthFraction = 0.72f,
            onDismiss = { showAddElementDialog = false },
            actions = {
                TextButton(
                    onClick = { showAddElementDialog = false },
                    colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                ) {
                    Text("Close")
                }
            },
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Button(
                    onClick = {
                        pushUndoState(workingLayout)
                        val created = TouchButtonElement(
                            id = UUID.randomUUID().toString(),
                            text = "BTN",
                            normX = 0.5f,
                            normY = 0.5f,
                        )
                        workingLayout = workingLayout.copy(buttons = workingLayout.buttons + created)
                        selectedJoystickId = null
                        selectedButtonId = created.id
                        activePropertyTab = 1
                        showAddElementDialog = false
                        showPropertyDrawer = true
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MonoWhite,
                        contentColor = MonoPitchBlack,
                    ),
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Custom Button (4-Slot)", fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Bold)
                }

                FilledTonalButton(
                    onClick = {
                        pushUndoState(workingLayout)
                        val created = TouchButtonElement(
                            id = UUID.randomUUID().toString(),
                            text = "MOUSE",
                            normX = 0.69f,
                            normY = 0.14f,
                            widthDp = 56f,
                            heightDp = 36f,
                            linkDimensions = false,
                            slots = listOf(
                                ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "Virtual Mouse"),
                                ControlEventSlot(),
                                ControlEventSlot(),
                                ControlEventSlot(),
                            ),
                            toggleable = true,
                            swipe = false,
                            passThrough = false,
                            bgColorHex = "#0B0B0B",
                            strokeColorHex = "#C8C8C8",
                        )
                        workingLayout = workingLayout.copy(buttons = workingLayout.buttons + created)
                        selectedJoystickId = null
                        selectedButtonId = created.id
                        showAddElementDialog = false
                        showPropertyDrawer = true
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = MonoCharcoalElevated,
                        contentColor = MonoWhite,
                    ),
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(Icons.Default.Mouse, contentDescription = null, modifier = Modifier.size(17.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Virtual Mouse Toggle", fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                FilledTonalButton(
                    onClick = {
                        pushUndoState(workingLayout)
                        val created = TouchControlsManager.buildDefaultHudButton().copy(
                            id = UUID.randomUUID().toString(),
                            normX = 0.78f,
                            normY = 0.14f,
                        )
                        workingLayout = workingLayout.copy(buttons = workingLayout.buttons + created)
                        selectedJoystickId = null
                        selectedButtonId = created.id
                        showAddElementDialog = false
                        showPropertyDrawer = true
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = MonoCharcoalElevated,
                        contentColor = MonoWhite,
                    ),
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(Icons.Rounded.VisibilityOff, contentDescription = null, modifier = Modifier.size(17.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Hide / Show HUD Button", fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }

                FilledTonalButton(
                    onClick = {
                        pushUndoState(workingLayout)
                        val created = TouchButtonElement(
                            id = UUID.randomUUID().toString(),
                            text = "CMD /",
                            normX = 0.5f,
                            normY = 0.2f,
                            widthDp = 54f,
                            heightDp = 36f,
                            linkDimensions = false,
                            slots = listOf(
                                ControlEventSlot(ControlEventType.SPECIAL, "chat_slash", "Quick Command (/)"),
                                ControlEventSlot(),
                                ControlEventSlot(),
                                ControlEventSlot(),
                            ),
                            swipe = false,
                        )
                        workingLayout = workingLayout.copy(buttons = workingLayout.buttons + created)
                        selectedJoystickId = null
                        selectedButtonId = created.id
                        showAddElementDialog = false
                        showPropertyDrawer = true
                        activePropertyTab = 1
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = MonoCharcoalElevated,
                        contentColor = MonoWhite,
                    ),
                    modifier = Modifier.weight(1f).height(48.dp),
                ) {
                    Icon(Icons.Default.Tune, contentDescription = null, modifier = Modifier.size(17.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Special / Macro Button", fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                FilledTonalButton(
                    onClick = {
                        pushUndoState(workingLayout)
                        val created = TouchJoystickElement(
                            id = UUID.randomUUID().toString(),
                            normX = 0.16f,
                            normY = 0.72f,
                            sizeDp = 124f,
                            knobScale = 0.42f,
                            deadzoneFraction = 0.18f,
                            forwardSprintLock = true,
                            sprintLockThreshold = 0.85f,
                            opacityPercent = 85,
                            bgColorHex = "#0B0B0B",
                            strokeColorHex = "#C8C8C8",
                            knobColorHex = "#EAEAEA",
                            visibilityMode = ButtonVisibilityMode.IN_GAME,
                        )
                        workingLayout = workingLayout.copy(joysticks = workingLayout.joysticks + created)
                        selectedButtonId = null
                        selectedJoystickId = created.id
                        showAddElementDialog = false
                        showPropertyDrawer = true
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.filledTonalButtonColors(
                        containerColor = MonoCharcoalElevated,
                        contentColor = MonoWhite,
                    ),
                    modifier = Modifier.fillMaxWidth().height(48.dp),
                ) {
                    Icon(Icons.Rounded.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Virtual Joystick (MJ Style)", fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }

    if (showButtonTextDialog && selectedButton != null) {
        var draftText by remember(selectedButton.text) { mutableStateOf(selectedButton.text) }
        EditorLandscapeDialog(
            title = "Rename Button Label",
            subtitle = "Set the text displayed inside this button",
            widthFraction = 0.52f,
            onDismiss = { showButtonTextDialog = false },
            actions = {
                TextButton(
                    onClick = { showButtonTextDialog = false },
                    colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                ) {
                    Text("Cancel")
                }
                Button(
                    onClick = {
                        pushUndoState(workingLayout)
                        updateSelectedButton { it.copy(text = draftText.ifBlank { "BTN" }) }
                        showButtonTextDialog = false
                    },
                    shape = RoundedCornerShape(50),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MonoWhite,
                        contentColor = MonoPitchBlack,
                    ),
                ) {
                    Text("Apply", fontWeight = FontWeight.Bold)
                }
            },
        ) {
            OutlinedTextField(
                value = draftText,
                onValueChange = { draftText = it },
                label = { Text("Button Text") },
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
                colors = editorOutlinedTextFieldColors(),
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }

    if (showEventTypeDialog && activeSlotIndexForPicker != null) {
        EditorLandscapeDialog(
            title = "Bind Slot ${(activeSlotIndexForPicker ?: 0) + 1}",
            subtitle = "Choose the input category to assign to this slot",
            widthFraction = 0.64f,
            onDismiss = { showEventTypeDialog = false },
            actions = {
                TextButton(
                    onClick = { showEventTypeDialog = false },
                    colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
                ) {
                    Text("Cancel")
                }
            },
        ) {
            Button(
                onClick = {
                    showEventTypeDialog = false
                    showKeyboardPickerDialog = true
                },
                shape = RoundedCornerShape(50),
                colors = ButtonDefaults.buttonColors(
                    containerColor = MonoWhite,
                    contentColor = MonoPitchBlack,
                ),
                modifier = Modifier.fillMaxWidth().height(44.dp),
            ) {
                Text("Keyboard Key (Full PC Keyboard Layout)", fontWeight = FontWeight.Bold)
            }
            FilledTonalButton(
                onClick = {
                    showEventTypeDialog = false
                    showMousePickerDialog = true
                },
                shape = RoundedCornerShape(50),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = MonoCharcoalElevated,
                    contentColor = MonoWhite,
                ),
                modifier = Modifier.fillMaxWidth().height(44.dp),
            ) {
                Icon(Icons.Default.Mouse, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text("Mouse Click / Scroll / Virtual Mouse")
            }
            FilledTonalButton(
                onClick = {
                    showEventTypeDialog = false
                    showSpecialPickerDialog = true
                },
                shape = RoundedCornerShape(50),
                colors = ButtonDefaults.filledTonalButtonColors(
                    containerColor = MonoCharcoalElevated,
                    contentColor = MonoWhite,
                ),
                modifier = Modifier.fillMaxWidth().height(44.dp),
            ) {
                Icon(Icons.Default.Tune, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text("Special Action (HUD Toggle, Quick /, Drop Stack)")
            }
        }
    }

    if (showKeyboardPickerDialog && activeSlotIndexForPicker != null && selectedButton != null) {
        KeyboardUiPickerDialog(
            onSelectKey = { keyId, keyLabel ->
                val idx = activeSlotIndexForPicker ?: return@KeyboardUiPickerDialog
                pushUndoState(workingLayout)
                val nextSlots = selectedButton.normalizedSlots().toMutableList()
                nextSlots[idx] = ControlEventSlot(ControlEventType.KEYBOARD, keyId, keyLabel)
                updateSelectedButton { it.copy(slots = nextSlots) }
                showKeyboardPickerDialog = false
            },
            onDismiss = { showKeyboardPickerDialog = false },
        )
    }

    if (showMousePickerDialog && activeSlotIndexForPicker != null && selectedButton != null) {
        MouseUiPickerDialog(
            onSelectMouse = { mouseId, mouseLabel ->
                val idx = activeSlotIndexForPicker ?: return@MouseUiPickerDialog
                pushUndoState(workingLayout)
                val nextSlots = selectedButton.normalizedSlots().toMutableList()
                val evType = if (mouseId == "toggle_mouse") ControlEventType.SPECIAL else ControlEventType.MOUSE
                nextSlots[idx] = ControlEventSlot(evType, mouseId, mouseLabel)
                updateSelectedButton {
                    if (mouseId == "toggle_mouse") it.copy(slots = nextSlots, toggleable = true) else it.copy(slots = nextSlots)
                }
                showMousePickerDialog = false
            },
            onDismiss = { showMousePickerDialog = false },
        )
    }

    if (showSpecialPickerDialog && activeSlotIndexForPicker != null && selectedButton != null) {
        SpecialUiPickerDialog(
            onSelectSpecial = { specialId, specialLabel ->
                val idx = activeSlotIndexForPicker ?: return@SpecialUiPickerDialog
                pushUndoState(workingLayout)
                val nextSlots = selectedButton.normalizedSlots().toMutableList()
                nextSlots[idx] = ControlEventSlot(ControlEventType.SPECIAL, specialId, specialLabel)
                val shouldToggle = specialId == "toggle_mouse" || specialId == "toggle_hud_controls"
                updateSelectedButton {
                    if (shouldToggle) it.copy(slots = nextSlots, toggleable = true) else it.copy(slots = nextSlots)
                }
                showSpecialPickerDialog = false
            },
            onDismiss = { showSpecialPickerDialog = false },
        )
    }

    activeColorTarget?.let { target ->
        if (selectedButton != null) {
            val currentHex = when (target) {
                "bg" -> selectedButton.bgColorHex
                "stroke" -> selectedButton.strokeColorHex
                else -> selectedButton.textColorHex
            }
            HsvColorWheelDialog(
                title = when (target) {
                    "bg" -> "Button Background Color"
                    "stroke" -> "Button Stroke Color"
                    else -> "Button Text Color"
                },
                initialHex = currentHex,
                onColorSelected = { hex ->
                    pushUndoState(workingLayout)
                    updateSelectedButton {
                        when (target) {
                            "bg" -> it.copy(bgColorHex = hex)
                            "stroke" -> it.copy(strokeColorHex = hex)
                            else -> it.copy(textColorHex = hex)
                        }
                    }
                    activeColorTarget = null
                },
                onDismiss = { activeColorTarget = null },
            )
        }
    }
}

@Composable
private fun PropertySectionCard(
    content: @Composable ColumnScope.() -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(16.dp),
        color = MonoCharcoal,
        border = BorderStroke(1.dp, MonoBorder),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
            content = content,
        )
    }
}

@Composable
private fun ColorPickerRow(
    title: String,
    hex: String,
    onOpenWheel: () -> Unit,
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
            Box(
                modifier = Modifier
                    .size(28.dp)
                    .clip(CircleShape)
                    .background(parseComposeHexColor(hex, MonoWhite))
                    .border(1.dp, MonoBorderHighlight, CircleShape),
            )
            Column {
                Text(title, color = MonoWhite, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                Text(hex, color = MonoMutedText, fontSize = 11.sp, fontFamily = FontFamily.Monospace)
            }
        }
        FilledTonalButton(
            onClick = onOpenWheel,
            shape = RoundedCornerShape(50),
            colors = ButtonDefaults.filledTonalButtonColors(
                containerColor = MonoCharcoalElevated,
                contentColor = MonoWhite,
            ),
            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 0.dp),
            modifier = Modifier.height(34.dp),
        ) {
            Text("Color Wheel", fontSize = 11.sp)
        }
    }
}

@Composable
private fun EditorLandscapeDialog(
    title: String,
    subtitle: String? = null,
    widthFraction: Float = 0.72f,
    onDismiss: () -> Unit,
    actions: @Composable RowScope.() -> Unit,
    content: @Composable ColumnScope.() -> Unit,
) {
    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(
            usePlatformDefaultWidth = false,
            decorFitsSystemWindows = false,
        ),
    ) {
        val dialogWindow = (LocalView.current.parent as? DialogWindowProvider)?.window
        SideEffect {
            applyImmersiveSystemBars(dialogWindow, hideBars = true)
        }
        Surface(
            modifier = Modifier
                .fillMaxWidth(widthFraction.coerceIn(0.45f, 0.96f))
                .heightIn(max = 332.dp)
                .padding(horizontal = 12.dp, vertical = 6.dp),
            shape = RoundedCornerShape(20.dp),
            color = MonoObsidian,
            border = BorderStroke(1.dp, MonoBorderHighlight),
            tonalElevation = 0.dp,
            shadowElevation = 24.dp,
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp, vertical = 12.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = title,
                            style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                            color = MonoWhite,
                        )
                        if (!subtitle.isNullOrBlank()) {
                            Text(
                                text = subtitle,
                                style = MaterialTheme.typography.labelSmall,
                                color = MonoMutedText,
                            )
                        }
                    }
                    IconButton(
                        onClick = onDismiss,
                        modifier = Modifier.size(30.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Close",
                            tint = MonoWhite,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }

                Spacer(Modifier.height(8.dp))

                Column(
                    modifier = Modifier
                        .weight(1f, fill = false)
                        .fillMaxWidth()
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    content = content,
                )

                Spacer(Modifier.height(8.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                    verticalAlignment = Alignment.CenterVertically,
                    content = actions,
                )
            }
        }
    }
}

@Composable
private fun EditorSwitchRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
            Text(title, color = MonoWhite, fontWeight = FontWeight.SemiBold, fontSize = 12.sp)
            Text(subtitle, color = MonoMutedText, fontSize = 10.sp)
        }
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = MonoPitchBlack,
                checkedTrackColor = MonoWhite,
                uncheckedThumbColor = MonoMutedText,
                uncheckedTrackColor = MonoCharcoalElevated,
                uncheckedBorderColor = MonoBorderHighlight,
            ),
        )
    }
}

@Composable
private fun KeyboardUiPickerDialog(
    onSelectKey: (String, String) -> Unit,
    onDismiss: () -> Unit,
) {
    val rows = listOf(
        listOf("escape" to "ESC", "f1" to "F1", "f2" to "F2", "f3" to "F3", "f4" to "F4", "f5" to "F5", "f6" to "F6", "f7" to "F7", "f8" to "F8", "f9" to "F9", "f10" to "F10", "f11" to "F11", "f12" to "F12"),
        listOf("backquote" to "`", "1" to "1", "2" to "2", "3" to "3", "4" to "4", "5" to "5", "6" to "6", "7" to "7", "8" to "8", "9" to "9", "0" to "0", "minus" to "-", "equal" to "=", "backspace" to "BKSP"),
        listOf("tab" to "TAB", "q" to "Q", "w" to "W", "e" to "E", "r" to "R", "t" to "T", "y" to "Y", "u" to "U", "i" to "I", "o" to "O", "p" to "P", "bracketleft" to "[", "bracketright" to "]", "backslash" to "\\"),
        listOf("capslock" to "CAPS", "a" to "A", "s" to "S", "d" to "D", "f" to "F", "g" to "G", "h" to "H", "j" to "J", "k" to "K", "l" to "L", "semicolon" to ";", "quote" to "'", "enter" to "ENTER"),
        listOf("lshift" to "L-SHF", "z" to "Z", "x" to "X", "c" to "C", "v" to "V", "b" to "B", "n" to "N", "m" to "M", "comma" to ",", "period" to ".", "slash" to "/", "rshift" to "R-SHF"),
        listOf("lctrl" to "L-CTL", "lalt" to "L-ALT", "space" to "SPACE", "ralt" to "R-ALT", "rctrl" to "R-CTL", "left" to "LEFT", "up" to "UP", "down" to "DOWN", "right" to "RGHT"),
        listOf("insert" to "INS", "delete" to "DEL", "home" to "HOME", "end" to "END", "pageup" to "PGUP", "pagedown" to "PGDN"),
    )

    EditorLandscapeDialog(
        title = "Select Keyboard Event",
        subtitle = "Tap any key on the full PC keyboard below to bind it",
        widthFraction = 0.94f,
        onDismiss = onDismiss,
        actions = {
            TextButton(
                onClick = onDismiss,
                colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
            ) {
                Text("Cancel")
            }
        },
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            rows.forEach { row ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    row.forEach { (id, label) ->
                        val keyWeight = when (id) {
                            "space" -> 2.4f
                            "enter", "lshift", "rshift", "backspace", "tab", "capslock" -> 1.35f
                            else -> 1f
                        }
                        Surface(
                            shape = RoundedCornerShape(10.dp),
                            color = MonoCharcoalElevated,
                            border = BorderStroke(1.dp, MonoBorderHighlight),
                            modifier = Modifier
                                .weight(keyWeight)
                                .height(31.dp)
                                .clickable { onSelectKey(id, label) },
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Text(
                                    text = label,
                                    color = MonoWhite,
                                    fontSize = 10.sp,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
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
private fun MouseUiPickerDialog(
    onSelectMouse: (String, String) -> Unit,
    onDismiss: () -> Unit,
) {
    val options = listOf(
        Triple("toggle_mouse", "Virtual Mouse Cursor (ON / OFF)", "Toggles on-screen PC mouse arrow cursor & trackpad mode"),
        Triple("mouse_left", "PRI • Left Click (LMB)", "Primary attack / break block / click at cursor"),
        Triple("mouse_right", "SEC • Right Click (RMB)", "Secondary use item / place block / interact"),
        Triple("mouse_middle", "MID • Middle Click (MMB)", "Pick block in creative / survival"),
        Triple("scroll_up", "Wheel Scroll Up", "Cycle hotbar slot left / scroll up"),
        Triple("scroll_down", "Wheel Scroll Down", "Cycle hotbar slot right / scroll down"),
    )
    EditorLandscapeDialog(
        title = "Select Mouse Event",
        subtitle = "Bind a mouse button, scroll wheel, or virtual mouse toggle",
        widthFraction = 0.74f,
        onDismiss = onDismiss,
        actions = {
            TextButton(
                onClick = onDismiss,
                colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
            ) {
                Text("Cancel")
            }
        },
    ) {
        options.chunked(2).forEach { pair ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                pair.forEach { (id, label, desc) ->
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MonoCharcoal),
                        border = BorderStroke(1.dp, MonoBorder),
                        shape = RoundedCornerShape(16.dp),
                        modifier = Modifier
                            .weight(1f)
                            .clickable { onSelectMouse(id, label) },
                    ) {
                        Column(modifier = Modifier.padding(10.dp)) {
                            Text(label, color = MonoWhite, fontWeight = FontWeight.Bold, fontSize = 12.sp)
                            Text(desc, color = MonoMutedText, fontSize = 10.sp, maxLines = 2)
                        }
                    }
                }
                if (pair.size == 1) {
                    Spacer(Modifier.weight(1f))
                }
            }
        }
    }
}

@Composable
private fun SpecialUiPickerDialog(
    onSelectSpecial: (String, String) -> Unit,
    onDismiss: () -> Unit,
) {
    val specials = listOf(
        Triple("toggle_hud_controls", "Hide / Show Touch Controls (HUD)", "Toggles visibility of all other touch buttons on screen"),
        Triple("toggle_ime", "Soft Keyboard (IME)", "Opens or closes the Android keyboard on demand"),
        Triple("toggle_mouse", "Virtual Mouse Cursor (ON / OFF)", "Turns the on-screen PC arrow cursor on or off"),
        Triple("chat_slash", "Quick Command (/)", "Opens chat with slash (/) ready for commands"),
        Triple("drop_stack", "Drop Full Stack (Ctrl + Q)", "Drops the entire held stack at once"),
        Triple("swap_offhand", "Swap Offhand (F)", "Swaps main hand and offhand items"),
        Triple("hotbar_prev", "Previous Hotbar Slot", "Scrolls hotbar selection one slot left"),
        Triple("hotbar_next", "Next Hotbar Slot", "Scrolls hotbar selection one slot right"),
        Triple("toggle_perspective", "Switch Camera Perspective (F5)", "Cycles First-Person / Third-Person view"),
        Triple("toggle_debug", "Toggle Debug Overlay (F3)", "Shows or hides the F3 debug screen"),
        Triple("screenshot", "Take Screenshot (F2)", "Captures an in-game screenshot"),
    )
    EditorLandscapeDialog(
        title = "Select Special Action",
        subtitle = "Bind a built-in macro or HUD / Mouse visibility toggle",
        widthFraction = 0.78f,
        onDismiss = onDismiss,
        actions = {
            TextButton(
                onClick = onDismiss,
                colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
            ) {
                Text("Cancel")
            }
        },
    ) {
        specials.chunked(2).forEach { pair ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                pair.forEach { (id, label, desc) ->
                    Card(
                        colors = CardDefaults.cardColors(containerColor = MonoCharcoal),
                        border = BorderStroke(1.dp, MonoBorder),
                        shape = RoundedCornerShape(16.dp),
                        modifier = Modifier
                            .weight(1f)
                            .clickable { onSelectSpecial(id, label) },
                    ) {
                        Column(modifier = Modifier.padding(10.dp)) {
                            Text(label, color = MonoWhite, fontWeight = FontWeight.Bold, fontSize = 12.sp)
                            Text(desc, color = MonoMutedText, fontSize = 10.sp, maxLines = 2)
                        }
                    }
                }
                if (pair.size == 1) {
                    Spacer(Modifier.weight(1f))
                }
            }
        }
    }
}

@Composable
private fun HsvColorWheelDialog(
    title: String,
    initialHex: String,
    onColorSelected: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val initialColor = parseComposeHexColor(initialHex, MonoWhite)
    val hsv = remember(initialHex) {
        val arr = FloatArray(3)
        android.graphics.Color.RGBToHSV(
            (initialColor.red * 255).roundToInt(),
            (initialColor.green * 255).roundToInt(),
            (initialColor.blue * 255).roundToInt(),
            arr,
        )
        arr
    }
    var hue by remember { mutableStateOf(hsv[0]) }
    var saturation by remember { mutableStateOf(hsv[1]) }
    var valueBrightness by remember { mutableStateOf(hsv[2]) }
    var hexInput by remember { mutableStateOf(initialHex.uppercase()) }

    fun recomputeHex(h: Float, s: Float, v: Float): String {
        val c = android.graphics.Color.HSVToColor(floatArrayOf(h, s, v))
        return String.format("#%02X%02X%02X", android.graphics.Color.red(c), android.graphics.Color.green(c), android.graphics.Color.blue(c))
    }

    val presetSwatches = remember {
        listOf(
            "#FFFFFF", "#D4D4D4", "#A8A8A8", "#7A7A7A",
            "#4A4A4A", "#2B2B2B", "#141414", "#050505",
        )
    }

    EditorLandscapeDialog(
        title = title,
        subtitle = "Pick hue/saturation on the wheel, adjust brightness, or enter HEX",
        widthFraction = 0.80f,
        onDismiss = onDismiss,
        actions = {
            TextButton(
                onClick = onDismiss,
                colors = ButtonDefaults.textButtonColors(contentColor = MonoMutedText),
            ) {
                Text("Cancel")
            }
            Button(
                onClick = {
                    val raw = if (hexInput.startsWith("#")) hexInput.trim() else "#${hexInput.trim()}"
                    val valid = if (Regex("^#[0-9A-Fa-f]{6}$").matches(raw)) raw.uppercase() else recomputeHex(hue, saturation, valueBrightness)
                    onColorSelected(valid)
                },
                shape = RoundedCornerShape(50),
                colors = ButtonDefaults.buttonColors(
                    containerColor = MonoWhite,
                    contentColor = MonoPitchBlack,
                ),
            ) {
                Text("Apply Color", fontWeight = FontWeight.Bold)
            }
        },
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(18.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(144.dp)
                    .pointerInput(Unit) {
                        fun updateFromOffset(pos: Offset, sizePx: Float) {
                            val r = sizePx / 2f
                            val dx = pos.x - r
                            val dy = pos.y - r
                            val dist = min(hypot(dx, dy), r)
                            val angle = (Math.toDegrees(atan2(dy.toDouble(), dx.toDouble())).toFloat() + 360f) % 360f
                            hue = angle
                            saturation = (dist / r).coerceIn(0f, 1f)
                            hexInput = recomputeHex(hue, saturation, valueBrightness)
                        }
                        detectDragGestures(
                            onDragStart = { offset -> updateFromOffset(offset, size.width.toFloat()) },
                            onDrag = { change, _ ->
                                change.consume()
                                updateFromOffset(change.position, size.width.toFloat())
                            },
                        )
                    }
                    .pointerInput(Unit) {
                        detectTapGestures { offset ->
                            val r = size.width / 2f
                            val dx = offset.x - r
                            val dy = offset.y - r
                            val dist = min(hypot(dx, dy), r)
                            val angle = (Math.toDegrees(atan2(dy.toDouble(), dx.toDouble())).toFloat() + 360f) % 360f
                            hue = angle
                            saturation = (dist / r).coerceIn(0f, 1f)
                            hexInput = recomputeHex(hue, saturation, valueBrightness)
                        }
                    },
            ) {
                Canvas(modifier = Modifier.fillMaxSize()) {
                    val radius = size.minDimension / 2f
                    val sweepColors = listOf(
                        Color.Red,
                        Color.Yellow,
                        Color.Green,
                        Color.Cyan,
                        Color.Blue,
                        Color.Magenta,
                        Color.Red,
                    )
                    drawCircle(
                        brush = Brush.sweepGradient(sweepColors, center = center),
                        radius = radius,
                    )
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(Color.White, Color.Transparent),
                            center = center,
                            radius = radius,
                        ),
                        radius = radius,
                    )
                    val rad = Math.toRadians(hue.toDouble())
                    val selX = center.x + (cos(rad) * saturation * radius).toFloat()
                    val selY = center.y + (sin(rad) * saturation * radius).toFloat()
                    drawCircle(
                        color = Color.Black,
                        radius = 7.dp.toPx(),
                        center = Offset(selX, selY),
                        style = Stroke(width = 3.dp.toPx()),
                    )
                    drawCircle(
                        color = Color.White,
                        radius = 5.dp.toPx(),
                        center = Offset(selX, selY),
                        style = Stroke(width = 2.dp.toPx()),
                    )
                }
            }

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(parseComposeHexColor(hexInput, Color.White))
                            .border(1.dp, MonoBorderHighlight, RoundedCornerShape(14.dp)),
                    )
                    OutlinedTextField(
                        value = hexInput,
                        onValueChange = { text ->
                            hexInput = text.uppercase()
                            runCatching {
                                val clean = if (text.startsWith("#")) text else "#$text"
                                val parsed = android.graphics.Color.parseColor(clean)
                                val out = FloatArray(3)
                                android.graphics.Color.colorToHSV(parsed, out)
                                hue = out[0]
                                saturation = out[1]
                                valueBrightness = out[2]
                            }
                        },
                        label = { Text("HEX (#RRGGBB)") },
                        singleLine = true,
                        shape = RoundedCornerShape(14.dp),
                        colors = editorOutlinedTextFieldColors(),
                        modifier = Modifier.weight(1f),
                    )
                }

                Column {
                    Text(
                        text = "Brightness: ${(valueBrightness * 100).roundToInt()}%",
                        fontSize = 11.sp,
                        color = MonoMutedText,
                    )
                    Slider(
                        value = valueBrightness,
                        onValueChange = { v ->
                            valueBrightness = v
                            hexInput = recomputeHex(hue, saturation, valueBrightness)
                        },
                        valueRange = 0.05f..1f,
                        colors = editorSliderColors(),
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    presetSwatches.forEach { swatchHex ->
                        Box(
                            modifier = Modifier
                                .size(24.dp)
                                .clip(CircleShape)
                                .background(parseComposeHexColor(swatchHex, Color.White))
                                .border(
                                    width = if (hexInput.equals(swatchHex, ignoreCase = true)) 2.dp else 1.dp,
                                    color = if (hexInput.equals(swatchHex, ignoreCase = true)) Color.White else Color.White.copy(alpha = 0.35f),
                                    shape = CircleShape,
                                )
                                .clickable {
                                    hexInput = swatchHex
                                    runCatching {
                                        val parsed = android.graphics.Color.parseColor(swatchHex)
                                        val out = FloatArray(3)
                                        android.graphics.Color.colorToHSV(parsed, out)
                                        hue = out[0]
                                        saturation = out[1]
                                        valueBrightness = out[2]
                                    }
                                },
                        )
                    }
                }
            }
        }
    }
}

fun parseComposeHexColor(hex: String, fallback: Color): Color {
    return runCatching {
        val clean = if (hex.startsWith("#")) hex else "#$hex"
        Color(android.graphics.Color.parseColor(clean))
    }.getOrDefault(fallback)
}
