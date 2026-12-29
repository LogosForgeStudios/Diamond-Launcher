package com.logosforgestudios.diamond.input

import android.animation.Animator
import android.animation.AnimatorListenerAdapter
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Typeface
import android.util.TypedValue
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.animation.DecelerateInterpolator
import android.view.animation.OvershootInterpolator

enum class InputToastIcon {
    KEYBOARD_MOUSE,
    KEYBOARD,
    MOUSE,
    GAMEPAD,
    DISCONNECTED,
}

class TopRightInputToastView(context: Context) : View(context) {
    private var titleText = ""
    private var subtitleText = ""
    private var iconKind = InputToastIcon.KEYBOARD_MOUSE
    private var hideRunnable: Runnable? = null

    private fun dp(v: Float): Float = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_DIP,
        v,
        resources.displayMetrics,
    )

    private val bgPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.argb(236, 16, 17, 22)
    }
    private val borderPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1.25f)
        color = Color.argb(200, 196, 212, 232)
    }
    private val badgeBgPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.argb(56, 160, 200, 255)
    }
    private val iconPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1.7f)
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
        color = Color.WHITE
    }
    private val iconFillPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.WHITE
    }
    private val titlePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textSize = dp(13f)
        typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
    }
    private val subPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(195, 204, 214, 228)
        textSize = dp(10.5f)
        typeface = Typeface.create(Typeface.MONOSPACE, Typeface.NORMAL)
    }
    private val cardRect = RectF()
    private val iconBadgeRect = RectF()

    init {
        visibility = GONE
        alpha = 0f
        isClickable = false
        isFocusable = false
    }

    fun showToast(title: String, subtitle: String, kind: InputToastIcon, durationMs: Long = 3200L) {
        titleText = title
        subtitleText = subtitle
        iconKind = kind
        hideRunnable?.let { removeCallbacks(it) }
        animate().cancel()

        visibility = VISIBLE
        requestLayout()
        invalidate()

        val slideX = dp(260f)
        translationX = slideX
        alpha = 0f
        animate()
            .translationX(0f)
            .alpha(1f)
            .setDuration(320L)
            .setInterpolator(OvershootInterpolator(0.85f))
            .setListener(null)
            .start()

        val r = Runnable {
            animate()
                .translationX(slideX * 0.7f)
                .alpha(0f)
                .setDuration(260L)
                .setInterpolator(DecelerateInterpolator())
                .setListener(object : AnimatorListenerAdapter() {
                    override fun onAnimationEnd(animation: Animator) {
                        visibility = GONE
                    }
                })
                .start()
        }
        hideRunnable = r
        postDelayed(r, durationMs)
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val textW = maxOf(
            titlePaint.measureText(titleText),
            if (subtitleText.isNotBlank()) subPaint.measureText(subtitleText) else 0f,
        )
        val w = (dp(62f) + textW + dp(18f)).coerceIn(dp(190f), dp(330f)).toInt()
        val h = if (subtitleText.isNotBlank()) dp(54f).toInt() else dp(44f).toInt()
        setMeasuredDimension(w, h)
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val pad = dp(2f)
        cardRect.set(pad, pad, width - pad, height - pad)
        val radius = dp(12f)
        canvas.drawRoundRect(cardRect, radius, radius, bgPaint)
        canvas.drawRoundRect(cardRect, radius, radius, borderPaint)

        val badgeSize = dp(34f)
        val bx = dp(10f)
        val by = (height - badgeSize) * 0.5f
        iconBadgeRect.set(bx, by, bx + badgeSize, by + badgeSize)
        canvas.drawRoundRect(iconBadgeRect, dp(9f), dp(9f), badgeBgPaint)
        drawIcon(canvas, bx + badgeSize * 0.5f, by + badgeSize * 0.5f)

        val textX = bx + badgeSize + dp(10f)
        if (subtitleText.isNotBlank()) {
            canvas.drawText(titleText, textX, height * 0.44f, titlePaint)
            val maxSubW = width - textX - dp(12f)
            val ellipsized = ellipsize(subtitleText, subPaint, maxSubW)
            canvas.drawText(ellipsized, textX, height * 0.76f, subPaint)
        } else {
            val fm = titlePaint.fontMetrics
            val ty = height * 0.5f - (fm.ascent + fm.descent) * 0.5f
            canvas.drawText(titleText, textX, ty, titlePaint)
        }
    }

    private fun ellipsize(text: String, paint: Paint, maxW: Float): String {
        if (paint.measureText(text) <= maxW) return text
        var end = text.length
        while (end > 1 && paint.measureText(text.substring(0, end) + "…") > maxW) {
            end--
        }
        return text.substring(0, end) + "…"
    }

    private fun drawIcon(canvas: Canvas, cx: Float, cy: Float) {
        when (iconKind) {
            InputToastIcon.KEYBOARD, InputToastIcon.KEYBOARD_MOUSE -> {
                val kw = dp(18f)
                val kh = dp(11f)
                canvas.drawRoundRect(cx - kw * 0.5f, cy - kh * 0.5f, cx + kw * 0.5f, cy + kh * 0.5f, dp(2f), dp(2f), iconPaint)
                for (i in -2..2) {
                    canvas.drawCircle(cx + i * dp(3f), cy - dp(2f), dp(0.9f), iconFillPaint)
                }
                canvas.drawLine(cx - dp(4f), cy + dp(2.2f), cx + dp(4f), cy + dp(2.2f), iconPaint)
            }
            InputToastIcon.MOUSE -> {
                val mw = dp(11f)
                val mh = dp(16f)
                canvas.drawRoundRect(cx - mw * 0.5f, cy - mh * 0.5f, cx + mw * 0.5f, cy + mh * 0.5f, dp(5.5f), dp(5.5f), iconPaint)
                canvas.drawLine(cx, cy - dp(4.5f), cx, cy - dp(1f), iconPaint)
            }
            InputToastIcon.GAMEPAD -> {
                val gw = dp(20f)
                val gh = dp(12f)
                canvas.drawRoundRect(cx - gw * 0.5f, cy - gh * 0.5f, cx + gw * 0.5f, cy + gh * 0.5f, dp(5f), dp(5f), iconPaint)
                canvas.drawLine(cx - dp(5f), cy, cx - dp(2f), cy, iconPaint)
                canvas.drawLine(cx - dp(3.5f), cy - dp(1.5f), cx - dp(3.5f), cy + dp(1.5f), iconPaint)
                canvas.drawCircle(cx + dp(3.2f), cy - dp(1.4f), dp(1.1f), iconFillPaint)
                canvas.drawCircle(cx + dp(5.4f), cy + dp(1.2f), dp(1.1f), iconFillPaint)
            }
            InputToastIcon.DISCONNECTED -> {
                val r = dp(6f)
                canvas.drawLine(cx - r, cy - r, cx + r, cy + r, iconPaint)
                canvas.drawLine(cx + r, cy - r, cx - r, cy + r, iconPaint)
            }
        }
    }
}

class ControllerHudTipsOverlay(context: Context) : View(context) {
    private var settings: GamepadSettings = GamepadConfigStore.loadSettings(context)
    private var family: ControllerFamily = ControllerFamily.XBOX
    private var inGameplayMode: Boolean = true
    private var tipsVisible: Boolean = false

    private fun dp(v: Float): Float = TypedValue.applyDimension(
        TypedValue.COMPLEX_UNIT_DIP,
        v,
        resources.displayMetrics,
    )

    private val panelPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = Color.argb(138, 12, 13, 18)
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textSize = dp(11.5f)
        typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
        letterSpacing = 0.04f
    }
    private val shadowPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(215, 0, 0, 0)
        textSize = dp(11.5f)
        typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
        letterSpacing = 0.04f
    }
    private val glyphBgPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
    }
    private val glyphStrokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1.4f)
        color = Color.WHITE
    }
    private val glyphTextPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textSize = dp(9.5f)
        typeface = Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
        textAlign = Paint.Align.CENTER
    }
    private val symbolPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1.6f)
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }

    init {
        visibility = GONE
        alpha = 0f
        isClickable = false
        isFocusable = false
    }

    fun updateState(
        newSettings: GamepadSettings,
        detectedFamily: ControllerFamily?,
        cursorCaptured: Boolean,
        shouldShow: Boolean,
    ) {
        val nextFamily = newSettings.resolveFamily(detectedFamily)
        val targetVisible = shouldShow && newSettings.showHudTips
        val visualChanged = settings != newSettings ||
            family != nextFamily ||
            inGameplayMode != cursorCaptured ||
            tipsVisible != targetVisible
        if (!visualChanged) return

        settings = newSettings
        family = nextFamily
        inGameplayMode = cursorCaptured
        if (targetVisible != tipsVisible) {
            tipsVisible = targetVisible
            animate().cancel()
            if (targetVisible) {
                visibility = VISIBLE
                animate().alpha(1f).setDuration(220L).setListener(null).start()
            } else {
                animate()
                    .alpha(0f)
                    .setDuration(200L)
                    .setListener(object : AnimatorListenerAdapter() {
                        override fun onAnimationEnd(animation: Animator) {
                            if (!tipsVisible) visibility = GONE
                        }
                    })
                    .start()
            }
        }
        if (visibility == VISIBLE) invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (!tipsVisible || width <= 0 || height <= 0) return

        val leftItems = if (inGameplayMode) {
            listOf(
                GamepadAction.JUMP,
                GamepadAction.SNEAK,
                GamepadAction.INVENTORY,
                GamepadAction.DROP,
            )
        } else {
            listOf(
                GamepadAction.CURSOR_CLICK,
                GamepadAction.CURSOR_RIGHT_CLICK,
                GamepadAction.PAUSE,
            )
        }

        val rightItems = if (inGameplayMode) {
            listOf(
                GamepadAction.ATTACK,
                GamepadAction.USE,
                GamepadAction.HOTBAR_NEXT,
                GamepadAction.CHAT,
            )
        } else {
            listOf(
                GamepadAction.CURSOR_QUICK_MOVE,
                GamepadAction.INVENTORY,
            )
        }

        val marginX = dp(14f)
        val marginBottom = dp(14f)
        val rowH = dp(24f)
        val rowGap = dp(4f)

        drawColumn(canvas, leftItems, alignRight = false, anchorX = marginX, bottomY = height - marginBottom, rowH = rowH, rowGap = rowGap)
        drawColumn(canvas, rightItems, alignRight = true, anchorX = width - marginX, bottomY = height - marginBottom, rowH = rowH, rowGap = rowGap)
    }

    private fun drawColumn(
        canvas: Canvas,
        actions: List<GamepadAction>,
        alignRight: Boolean,
        anchorX: Float,
        bottomY: Float,
        rowH: Float,
        rowGap: Float,
    ) {
        val totalH = actions.size * rowH + (actions.size - 1).coerceAtLeast(0) * rowGap
        var y = bottomY - totalH
        val padH = dp(7f)
        val iconW = dp(22f)
        val gap = dp(6f)
        val fm = textPaint.fontMetrics
        val textOffsetY = (rowH - (fm.ascent + fm.descent)) * 0.5f

        for (action in actions) {
            val binding = settings.bindings[action] ?: continue
            val label = action.hudTipLabel
            val textW = textPaint.measureText(label)
            val pillW = padH + iconW + gap + textW + padH
            val left = if (alignRight) anchorX - pillW else anchorX
            val rect = RectF(left, y, left + pillW, y + rowH)
            canvas.drawRoundRect(rect, dp(5f), dp(5f), panelPaint)

            val iconCx = if (alignRight) left + pillW - padH - iconW * 0.5f else left + padH + iconW * 0.5f
            val iconCy = y + rowH * 0.5f
            drawBindingGlyph(canvas, binding, iconCx, iconCy, dp(9.5f))

            val tx = if (alignRight) left + padH else left + padH + iconW + gap
            val ty = y + textOffsetY
            canvas.drawText(label, tx + dp(1f), ty + dp(1f), shadowPaint)
            canvas.drawText(label, tx, ty, textPaint)

            y += rowH + rowGap
        }
    }

    private fun drawBindingGlyph(canvas: Canvas, binding: GamepadBinding, cx: Float, cy: Float, r: Float) {
        val label = binding.formatLabel(family)
        if (binding is GamepadBinding.Button) {
            when (binding.keyCode) {
                KeyEvent.KEYCODE_BUTTON_A,
                KeyEvent.KEYCODE_BUTTON_B,
                KeyEvent.KEYCODE_BUTTON_X,
                KeyEvent.KEYCODE_BUTTON_Y,
                -> {
                    val fill = faceButtonColor(binding.keyCode, family)
                    glyphBgPaint.color = fill
                    canvas.drawCircle(cx, cy, r, glyphBgPaint)
                    canvas.drawCircle(cx, cy, r, glyphStrokePaint)
                    if (family == ControllerFamily.PLAYSTATION) {
                        drawPlayStationSymbol(canvas, binding.keyCode, cx, cy, r * 0.52f)
                    } else {
                        val fm = glyphTextPaint.fontMetrics
                        val ty = cy - (fm.ascent + fm.descent) * 0.5f
                        canvas.drawText(label.take(2), cx, ty, glyphTextPaint)
                    }
                    return
                }
                KeyEvent.KEYCODE_BUTTON_L1,
                KeyEvent.KEYCODE_BUTTON_R1,
                KeyEvent.KEYCODE_BUTTON_L2,
                KeyEvent.KEYCODE_BUTTON_R2,
                -> {
                    drawPillGlyph(canvas, label, cx, cy, r)
                    return
                }
            }
        }
        if (binding is GamepadBinding.Axis && (
                binding.axis == MotionEvent.AXIS_LTRIGGER ||
                    binding.axis == MotionEvent.AXIS_RTRIGGER ||
                    binding.axis == MotionEvent.AXIS_BRAKE ||
                    binding.axis == MotionEvent.AXIS_GAS
                )
        ) {
            drawPillGlyph(canvas, label, cx, cy, r)
            return
        }
        drawPillGlyph(canvas, label.take(4), cx, cy, r)
    }

    private fun drawPillGlyph(canvas: Canvas, text: String, cx: Float, cy: Float, r: Float) {
        val halfW = r * 1.15f
        val halfH = r * 0.85f
        val rect = RectF(cx - halfW, cy - halfH, cx + halfW, cy + halfH)
        glyphBgPaint.color = Color.argb(230, 44, 50, 64)
        canvas.drawRoundRect(rect, dp(4f), dp(4f), glyphBgPaint)
        canvas.drawRoundRect(rect, dp(4f), dp(4f), glyphStrokePaint)
        val fm = glyphTextPaint.fontMetrics
        val ty = cy - (fm.ascent + fm.descent) * 0.5f
        canvas.drawText(text, cx, ty, glyphTextPaint)
    }

    private fun drawPlayStationSymbol(canvas: Canvas, keyCode: Int, cx: Float, cy: Float, s: Float) {
        symbolPaint.color = Color.WHITE
        when (keyCode) {
            KeyEvent.KEYCODE_BUTTON_A -> {
                canvas.drawLine(cx - s, cy - s, cx + s, cy + s, symbolPaint)
                canvas.drawLine(cx + s, cy - s, cx - s, cy + s, symbolPaint)
            }
            KeyEvent.KEYCODE_BUTTON_B -> {
                canvas.drawCircle(cx, cy, s, symbolPaint)
            }
            KeyEvent.KEYCODE_BUTTON_X -> {
                canvas.drawRect(cx - s, cy - s, cx + s, cy + s, symbolPaint)
            }
            KeyEvent.KEYCODE_BUTTON_Y -> {
                val p = Path().apply {
                    moveTo(cx, cy - s)
                    lineTo(cx + s, cy + s)
                    lineTo(cx - s, cy + s)
                    close()
                }
                canvas.drawPath(p, symbolPaint)
            }
        }
    }

    private fun faceButtonColor(keyCode: Int, fam: ControllerFamily): Int {
        if (fam == ControllerFamily.PLAYSTATION) {
            return when (keyCode) {
                KeyEvent.KEYCODE_BUTTON_A -> Color.rgb(66, 134, 244)
                KeyEvent.KEYCODE_BUTTON_B -> Color.rgb(229, 75, 90)
                KeyEvent.KEYCODE_BUTTON_X -> Color.rgb(219, 102, 179)
                KeyEvent.KEYCODE_BUTTON_Y -> Color.rgb(52, 184, 152)
                else -> Color.rgb(60, 66, 82)
            }
        }
        return when (keyCode) {
            KeyEvent.KEYCODE_BUTTON_A -> Color.rgb(56, 168, 72)
            KeyEvent.KEYCODE_BUTTON_B -> Color.rgb(214, 58, 58)
            KeyEvent.KEYCODE_BUTTON_X -> Color.rgb(54, 126, 224)
            KeyEvent.KEYCODE_BUTTON_Y -> Color.rgb(224, 176, 40)
            else -> Color.rgb(60, 66, 82)
        }
    }
}
