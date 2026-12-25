package com.logosforgestudios.diamond.ui

import android.graphics.Paint
import android.graphics.Rect
import android.graphics.Typeface
import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.changedToUp
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import com.logosforgestudios.diamond.ui.theme.GothicAmethyst
import com.logosforgestudios.diamond.ui.theme.GothicAmethystGlow
import com.logosforgestudios.diamond.ui.theme.GothicMutedSilver
import com.logosforgestudios.diamond.ui.theme.GothicObsidian
import com.logosforgestudios.diamond.ui.theme.GothicPitchBlack
import com.logosforgestudios.diamond.ui.theme.GothicSilver
import kotlinx.coroutines.launch
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sin

private const val INTRO_DURATION_MS = 3400f
private const val SKIP_UNLOCK_MS = 900f
private const val EXIT_START_MS = 2950f
private const val TITLE_TEXT = "LOGOS FORGE"
private const val SUBTITLE_TEXT = "STUDIOS"
private const val TITLE_TEXT_SCALE_X = 1.24f
private const val TITLE_SETTLED_LETTER_SPACING = 0.08f
private const val TITLE_START_LETTER_SPACING = 0.18f
private const val SUBTITLE_LETTER_SPACING = 0.48f

private data class StarSpec(
    val nx: Float,
    val ny: Float,
    val radiusScale: Float,
    val phase: Float,
    val speed: Float,
    val baseAlpha: Float,
    val tintSlot: Int,
    val crossSparkle: Boolean,
)

private data class ImpactSparkSpec(
    val vx: Float,
    val vy: Float,
    val gravity: Float,
    val radiusScale: Float,
    val lifeMs: Float,
    val colorSlot: Int,
)

private data class RadialRaySpec(
    val angleRad: Float,
    val lengthScale: Float,
    val widthScale: Float,
)

private class IntroGeometryCache {
    var lastWidth: Float = -1f
    var lastHeight: Float = -1f
    var lastSafeLeft: Float = -1f
    var lastSafeTop: Float = -1f
    var lastSafeW: Float = -1f
    var lastSafeH: Float = -1f
    var lastDensity: Float = -1f
    val lPath: Path = Path()
    val fTopPath: Path = Path()
    val fSpikePath: Path = Path()
    val monogramClipPath: Path = Path()
    val glintPath: Path = Path()
    private val textBounds: Rect = Rect()
    var cachedBgBrush: Brush? = null
    var cachedBgColorArgb: Int = 0
    var cachedVignetteArgb: Int = 0
    var cachedPrimaryArgb: Int = 0
    var lGlowOuterStroke: Stroke = Stroke(width = 1f, join = StrokeJoin.Miter)
    var lGlowInnerStroke: Stroke = Stroke(width = 1f, join = StrokeJoin.Miter)
    var fTopGlowStroke: Stroke = Stroke(width = 1f, join = StrokeJoin.Miter)
    var fSpikeGlowStroke: Stroke = Stroke(width = 1f, join = StrokeJoin.Miter)
    var cachedLogoBoxSize: Float = 1f
    var cachedSafeCenterX: Float = 0f
    var cachedSafeCenterY: Float = 0f
    var cachedTitleSize: Float = 0f
    var cachedTitleCenterOffsetY: Float = 0f
    var cachedSubSize: Float = 0f
    var cachedSubCenterOffsetY: Float = 0f
    var cachedSubVisualW: Float = 0f
    var cachedRuleStroke: Float = 1.5f

    fun px(nx: Float): Float = cachedSafeCenterX + (nx - 0.50f) * cachedLogoBoxSize

    fun py(ny: Float): Float = cachedSafeCenterY + (ny - 0.475f) * cachedLogoBoxSize

    fun ensureBuilt(
        width: Float,
        height: Float,
        safeLeft: Float,
        safeTop: Float,
        safeW: Float,
        safeH: Float,
        density: Float,
        bgBase: Color,
        bgVignette: Color,
        primaryGlow: Color,
        titlePaint: Paint,
        subtitlePaint: Paint,
    ) {
        val bgArgb = bgBase.toArgb()
        val vigArgb = bgVignette.toArgb()
        val pArgb = primaryGlow.toArgb()
        if (
            width == lastWidth &&
            height == lastHeight &&
            safeLeft == lastSafeLeft &&
            safeTop == lastSafeTop &&
            safeW == lastSafeW &&
            safeH == lastSafeH &&
            density == lastDensity &&
            bgArgb == cachedBgColorArgb &&
            vigArgb == cachedVignetteArgb &&
            pArgb == cachedPrimaryArgb
        ) {
            return
        }
        lastWidth = width
        lastHeight = height
        lastSafeLeft = safeLeft
        lastSafeTop = safeTop
        lastSafeW = safeW
        lastSafeH = safeH
        lastDensity = density
        cachedBgColorArgb = bgArgb
        cachedVignetteArgb = vigArgb
        cachedPrimaryArgb = pArgb

        cachedSafeCenterX = safeLeft + safeW * 0.5f
        cachedSafeCenterY = safeTop + safeH * 0.5f
        cachedLogoBoxSize = minOf(safeW, safeH) * if (safeW > safeH) 0.92f else 0.88f
        val u = cachedLogoBoxSize

        cachedBgBrush = Brush.radialGradient(
            colors = listOf(
                primaryGlow,
                bgBase,
                bgVignette,
            ),
            center = Offset(px(0.50f), py(0.42f)),
            radius = maxOf(width, height) * 0.78f,
        )

        lPath.rewind()
        lPath.moveTo(px(0.5670f), py(0.1515f))
        lPath.lineTo(px(0.3652f), py(0.3349f))
        lPath.lineTo(px(0.4250f), py(0.3030f))
        lPath.lineTo(px(0.3094f), py(0.5542f))
        lPath.lineTo(px(0.4825f), py(0.5534f))
        lPath.lineTo(px(0.5080f), py(0.4960f))
        lPath.lineTo(px(0.4083f), py(0.4960f))
        lPath.lineTo(px(0.3126f), py(0.5518f))
        lPath.lineTo(px(0.4083f), py(0.4833f))
        lPath.close()

        fTopPath.rewind()
        fTopPath.moveTo(px(0.4625f), py(0.4665f))
        fTopPath.lineTo(px(0.5431f), py(0.4019f))
        fTopPath.lineTo(px(0.7321f), py(0.4019f))
        fTopPath.lineTo(px(0.7959f), py(0.3581f))
        fTopPath.lineTo(px(0.5263f), py(0.3581f))
        fTopPath.close()

        fSpikePath.rewind()
        fSpikePath.moveTo(px(0.7161f), py(0.4434f))
        fSpikePath.lineTo(px(0.5423f), py(0.4434f))
        fSpikePath.lineTo(px(0.4442f), py(0.6699f))
        fSpikePath.lineTo(px(0.5518f), py(0.5686f))
        fSpikePath.lineTo(px(0.5877f), py(0.4928f))
        fSpikePath.lineTo(px(0.6475f), py(0.4928f))
        fSpikePath.close()

        monogramClipPath.rewind()
        monogramClipPath.addPath(lPath)
        monogramClipPath.addPath(fTopPath)
        monogramClipPath.addPath(fSpikePath)

        lGlowOuterStroke = Stroke(width = 0.022f * u, join = StrokeJoin.Miter)
        lGlowInnerStroke = Stroke(width = 0.009f * u, join = StrokeJoin.Miter)
        fTopGlowStroke = Stroke(width = 0.020f * u, join = StrokeJoin.Miter)
        fSpikeGlowStroke = Stroke(width = 0.020f * u, join = StrokeJoin.Miter)

        val targetTitleW = minOf(0.701f * u, safeW * 0.92f)
        var titleSize = (0.068f * u).coerceAtLeast(10f * density)
        titlePaint.textScaleX = TITLE_TEXT_SCALE_X
        titlePaint.textSize = titleSize
        titlePaint.letterSpacing = TITLE_SETTLED_LETTER_SPACING
        val rawTitleW = titlePaint.measureText(TITLE_TEXT)
        val visualTitleW = (rawTitleW - TITLE_SETTLED_LETTER_SPACING * titleSize * TITLE_TEXT_SCALE_X).coerceAtLeast(1f)
        titleSize = (titleSize * (targetTitleW / visualTitleW)).coerceIn(10f * density, 72f * density)
        titlePaint.textSize = titleSize
        titlePaint.getTextBounds(TITLE_TEXT, 0, TITLE_TEXT.length, textBounds)
        cachedTitleSize = titleSize
        cachedTitleCenterOffsetY = -textBounds.exactCenterY()

        var subSize = (0.0285f * u).coerceIn(8f * density, 26f * density)
        subtitlePaint.textSize = subSize
        subtitlePaint.letterSpacing = SUBTITLE_LETTER_SPACING
        val rawSubW = subtitlePaint.measureText(SUBTITLE_TEXT)
        var visualSubW = (rawSubW - SUBTITLE_LETTER_SPACING * subSize).coerceAtLeast(1f)
        val maxSubW = 0.42f * u
        if (visualSubW > maxSubW) {
            subSize *= (maxSubW / visualSubW)
            subtitlePaint.textSize = subSize
            val adjustedRawSubW = subtitlePaint.measureText(SUBTITLE_TEXT)
            visualSubW = (adjustedRawSubW - SUBTITLE_LETTER_SPACING * subSize).coerceAtLeast(1f)
        }
        subtitlePaint.getTextBounds(SUBTITLE_TEXT, 0, SUBTITLE_TEXT.length, textBounds)
        cachedSubSize = subSize
        cachedSubCenterOffsetY = -textBounds.exactCenterY()
        cachedSubVisualW = visualSubW
        cachedRuleStroke = (0.0028f * u).coerceIn(1f * density, 2.5f * density)
    }
}

private fun clamp01(v: Float): Float = v.coerceIn(0f, 1f)

private fun easeOutCubic(t: Float): Float {
    val c = clamp01(t)
    val inv = 1f - c
    return 1f - inv * inv * inv
}

private fun easeInOutCubic(t: Float): Float {
    val c = clamp01(t)
    return if (c < 0.5f) {
        4f * c * c * c
    } else {
        1f - (-2f * c + 2f).pow(3) * 0.5f
    }
}

private fun easeOutBack(t: Float): Float {
    val c = clamp01(t)
    val c1 = 1.45f
    val c3 = c1 + 1f
    val d = c - 1f
    return 1f + c3 * d * d * d + c1 * d * d
}

private fun lerpFloat(start: Float, end: Float, t: Float): Float {
    return start + (end - start) * t
}

private fun buildDeterministicStars(count: Int): List<StarSpec> {
    val list = ArrayList<StarSpec>(count)
    var seed = 0x517CC1B7L
    fun nextUnit(): Float {
        seed = (seed * 6364136223846793005L + 1442695040888963407L) and 0x7FFFFFFFFFFFFFFFL
        return ((seed ushr 33).toFloat() / 0x3FFFFFFF.toFloat()).coerceIn(0f, 1f)
    }
    for (i in 0 until count) {
        val nx = 0.04f + nextUnit() * 0.92f
        val ny = 0.04f + nextUnit() * 0.92f
        val radiusScale = 0.0014f + nextUnit() * 0.0026f
        val phase = nextUnit() * (2f * PI.toFloat())
        val speed = 0.0024f + nextUnit() * 0.0038f
        val baseAlpha = 0.14f + nextUnit() * 0.42f
        val tintSlot = i % 3
        val crossSparkle = i % 6 == 0
        list.add(StarSpec(nx, ny, radiusScale, phase, speed, baseAlpha, tintSlot, crossSparkle))
    }
    return list
}

private fun buildLImpactSparks(): List<ImpactSparkSpec> {
    return listOf(
        ImpactSparkSpec(vx = -0.32f, vy = -0.24f, gravity = 0.68f, radiusScale = 0.0044f, lifeMs = 450f, colorSlot = 0),
        ImpactSparkSpec(vx = -0.18f, vy = -0.38f, gravity = 0.72f, radiusScale = 0.0036f, lifeMs = 490f, colorSlot = 1),
        ImpactSparkSpec(vx = 0.24f, vy = -0.30f, gravity = 0.66f, radiusScale = 0.0040f, lifeMs = 460f, colorSlot = 2),
        ImpactSparkSpec(vx = -0.38f, vy = 0.08f, gravity = 0.58f, radiusScale = 0.0034f, lifeMs = 410f, colorSlot = 0),
        ImpactSparkSpec(vx = 0.16f, vy = -0.16f, gravity = 0.62f, radiusScale = 0.0038f, lifeMs = 430f, colorSlot = 1),
        ImpactSparkSpec(vx = -0.26f, vy = 0.22f, gravity = 0.55f, radiusScale = 0.0032f, lifeMs = 390f, colorSlot = 2),
    )
}

private fun buildFImpactSparks(): List<ImpactSparkSpec> {
    return listOf(
        ImpactSparkSpec(vx = -0.34f, vy = -0.28f, gravity = 0.72f, radiusScale = 0.0046f, lifeMs = 460f, colorSlot = 0),
        ImpactSparkSpec(vx = -0.22f, vy = -0.36f, gravity = 0.68f, radiusScale = 0.0038f, lifeMs = 520f, colorSlot = 1),
        ImpactSparkSpec(vx = -0.42f, vy = -0.14f, gravity = 0.65f, radiusScale = 0.0042f, lifeMs = 430f, colorSlot = 2),
        ImpactSparkSpec(vx = -0.16f, vy = -0.44f, gravity = 0.78f, radiusScale = 0.0032f, lifeMs = 490f, colorSlot = 0),
        ImpactSparkSpec(vx = 0.14f, vy = -0.38f, gravity = 0.74f, radiusScale = 0.0036f, lifeMs = 470f, colorSlot = 1),
        ImpactSparkSpec(vx = 0.28f, vy = -0.26f, gravity = 0.70f, radiusScale = 0.0044f, lifeMs = 510f, colorSlot = 0),
        ImpactSparkSpec(vx = -0.30f, vy = 0.06f, gravity = 0.58f, radiusScale = 0.0034f, lifeMs = 410f, colorSlot = 2),
        ImpactSparkSpec(vx = 0.22f, vy = -0.12f, gravity = 0.64f, radiusScale = 0.0038f, lifeMs = 450f, colorSlot = 1),
    )
}

private fun buildRadialRays(count: Int): List<RadialRaySpec> {
    val list = ArrayList<RadialRaySpec>(count)
    for (i in 0 until count) {
        val angle = (i.toFloat() / count.toFloat()) * (2f * PI.toFloat()) + 0.18f
        val lengthScale = if (i % 2 == 0) 0.175f else 0.115f
        val widthScale = if (i % 2 == 0) 0.0055f else 0.0032f
        list.add(RadialRaySpec(angle, lengthScale, widthScale))
    }
    return list
}

@Composable
fun LogosForgeIntroOverlay(onFinished: () -> Unit) {
    // Strictly Monochrome Dark Goth palette (pitch-black/obsidian + pure white & silver/ash-gray)
    val bgBase = GothicObsidian
    val bgVignette = GothicPitchBlack
    val bgAmbientGlow = remember {
        GothicAmethystGlow.copy(alpha = 0.08f).compositeOver(GothicPitchBlack)
    }

    val coreColor = GothicSilver
    val primaryColor = GothicAmethyst
    val secondaryColor = GothicAmethystGlow
    val tertiaryColor = GothicMutedSilver
    val subtitleColor = GothicMutedSilver
    val effectCoreColor = Color.White
    val glintCoreColor = Color.White

    val densityObj = LocalDensity.current
    val layoutDirection = LocalLayoutDirection.current
    val safeInsets = WindowInsets.safeDrawing
    val safeLeftPx = safeInsets.getLeft(densityObj, layoutDirection).toFloat()
    val safeTopPx = safeInsets.getTop(densityObj).toFloat()
    val safeRightPx = safeInsets.getRight(densityObj, layoutDirection).toFloat()
    val safeBottomPx = safeInsets.getBottom(densityObj).toFloat()

    val stars = remember { buildDeterministicStars(42) }
    val lImpactSparks = remember { buildLImpactSparks() }
    val fImpactSparks = remember { buildFImpactSparks() }
    val radialRays = remember { buildRadialRays(14) }
    val geometryCache = remember { IntroGeometryCache() }

    val titlePaint = remember {
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
            textAlign = Paint.Align.CENTER
            textScaleX = TITLE_TEXT_SCALE_X
            isSubpixelText = true
        }
    }
    val subtitlePaint = remember {
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            typeface = Typeface.create(Typeface.SANS_SERIF, Typeface.NORMAL)
            textAlign = Paint.Align.CENTER
            isSubpixelText = true
        }
    }

    val currentOnFinished by rememberUpdatedState(onFinished)
    val tMsAnim = remember { Animatable(0f) }
    val exitAlpha = remember { Animatable(1f) }
    val finishedFlag = remember { booleanArrayOf(false) }
    val skippingFlag = remember { booleanArrayOf(false) }
    val scope = rememberCoroutineScope()

    fun notifyFinishedOnce() {
        if (!finishedFlag[0]) {
            finishedFlag[0] = true
            currentOnFinished()
        }
    }

    fun triggerSkip() {
        if (tMsAnim.value >= SKIP_UNLOCK_MS && !skippingFlag[0] && !finishedFlag[0]) {
            skippingFlag[0] = true
            scope.launch {
                exitAlpha.animateTo(
                    targetValue = 0f,
                    animationSpec = tween(durationMillis = 220),
                )
                notifyFinishedOnce()
            }
        }
    }

    BackHandler(enabled = true) {
        triggerSkip()
    }

    LaunchedEffect(Unit) {
        tMsAnim.animateTo(
            targetValue = INTRO_DURATION_MS,
            animationSpec = tween(durationMillis = INTRO_DURATION_MS.toInt(), easing = LinearEasing),
        )
        if (!skippingFlag[0]) {
            notifyFinishedOnce()
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(GothicPitchBlack)
            .graphicsLayer {
                val t = tMsAnim.value
                val naturalExit = easeInOutCubic((t - EXIT_START_MS) / (INTRO_DURATION_MS - EXIT_START_MS))
                val visibleAlpha = (1f - naturalExit) * exitAlpha.value
                val combinedExit = 1f - visibleAlpha
                alpha = visibleAlpha
                val sc = lerpFloat(1f, 1.03f, combinedExit)
                scaleX = sc
                scaleY = sc
            }
            .pointerInput(Unit) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    down.consume()
                    var movedTooFar = false
                    val touchSlopSq = viewConfiguration.touchSlop * viewConfiguration.touchSlop
                    var upDetected = false
                    while (true) {
                        val event = awaitPointerEvent()
                        var anyPressed = false
                        for (i in event.changes.indices) {
                            val change = event.changes[i]
                            change.consume()
                            if (change.id == down.id) {
                                val dx = change.position.x - down.position.x
                                val dy = change.position.y - down.position.y
                                if (dx * dx + dy * dy > touchSlopSq) {
                                    movedTooFar = true
                                }
                                if (change.changedToUp()) {
                                    upDetected = true
                                }
                            }
                            if (change.pressed) {
                                anyPressed = true
                            }
                        }
                        if (!anyPressed) {
                            break
                        }
                    }
                    if (upDetected && !movedTooFar) {
                        triggerSkip()
                    }
                }
            },
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val tMs = tMsAnim.value
            val w = size.width
            val h = size.height
            val safeW = (w - safeLeftPx - safeRightPx).coerceAtLeast(1f)
            val safeH = (h - safeTopPx - safeBottomPx).coerceAtLeast(1f)

            geometryCache.ensureBuilt(
                width = w,
                height = h,
                safeLeft = safeLeftPx,
                safeTop = safeTopPx,
                safeW = safeW,
                safeH = safeH,
                density = density,
                bgBase = bgBase,
                bgVignette = bgVignette,
                primaryGlow = bgAmbientGlow,
                titlePaint = titlePaint,
                subtitlePaint = subtitlePaint,
            )

            val u = geometryCache.cachedLogoBoxSize
            val safeCenterX = geometryCache.cachedSafeCenterX

            val bgBrush = geometryCache.cachedBgBrush
            if (bgBrush != null) {
                drawRect(brush = bgBrush)
            } else {
                drawRect(color = GothicPitchBlack)
            }

            val starFadeIn = easeOutCubic(tMs / 520f)
            if (starFadeIn > 0.001f) {
                for (i in stars.indices) {
                    val s = stars[i]
                    val sx = s.nx * w
                    val sy = s.ny * h
                    val twinkle = 0.55f + 0.45f * sin(tMs * s.speed + s.phase)
                    val a = (s.baseAlpha * twinkle * starFadeIn).coerceIn(0f, 0.72f)
                    val starColor = when (s.tintSlot) {
                        0 -> coreColor
                        1 -> secondaryColor
                        else -> tertiaryColor
                    }
                    val r = s.radiusScale * u
                    drawCircle(
                        color = starColor.copy(alpha = a),
                        radius = r,
                        center = Offset(sx, sy),
                    )
                    if (s.crossSparkle && a > 0.14f) {
                        val arm = r * 3.1f
                        val crossAlpha = a * 0.55f
                        drawLine(
                            color = starColor.copy(alpha = crossAlpha),
                            start = Offset(sx - arm, sy),
                            end = Offset(sx + arm, sy),
                            strokeWidth = r * 0.7f,
                            cap = StrokeCap.Round,
                        )
                        drawLine(
                            color = starColor.copy(alpha = crossAlpha),
                            start = Offset(sx, sy - arm),
                            end = Offset(sx, sy + arm),
                            strokeWidth = r * 0.7f,
                            cap = StrokeCap.Round,
                        )
                    }
                }
            }

            if (tMs >= 80f) {
                val lRaw = clamp01((tMs - 80f) / 220f)
                val lProg = easeOutCubic(lRaw)
                val lCool = clamp01((tMs - 220f) / 240f)
                val lScale = lerpFloat(0.84f, 1f, easeOutBack(lRaw))
                val lSlideX = lerpFloat(-0.045f * u, 0f, lProg)
                val lSlideY = lerpFloat(0.032f * u, 0f, lProg)
                val lCornerPivot = Offset(geometryCache.px(0.3094f), geometryCache.py(0.5542f))
                val lPeakPoint = Offset(geometryCache.px(0.5670f), geometryCache.py(0.1515f))

                withTransform({
                    translate(left = lSlideX, top = lSlideY)
                    scale(scaleX = lScale, scaleY = lScale, pivot = lCornerPivot)
                }) {
                    if (lCool < 0.99f) {
                        val forgeGlowAlpha = (1f - lCool) * lProg
                        drawPath(
                            path = geometryCache.lPath,
                            color = secondaryColor.copy(alpha = 0.28f * forgeGlowAlpha),
                            style = geometryCache.lGlowOuterStroke,
                        )
                        drawPath(
                            path = geometryCache.lPath,
                            color = primaryColor.copy(alpha = 0.45f * forgeGlowAlpha),
                            style = geometryCache.lGlowInnerStroke,
                        )
                    }
                    drawPath(
                        path = geometryCache.lPath,
                        color = coreColor.copy(alpha = lProg),
                    )
                }

                val pulse1 = clamp01((tMs - 170f) / 210f)
                if (pulse1 > 0f && pulse1 < 1f) {
                    val pEase = easeOutCubic(pulse1)
                    val pAlpha = (1f - pEase) * 0.48f
                    val pRadius = lerpFloat(0.024f * u, 0.155f * u, pEase)
                    drawCircle(
                        color = secondaryColor.copy(alpha = pAlpha * 0.26f),
                        radius = pRadius * 1.15f,
                        center = lCornerPivot,
                    )
                    drawCircle(
                        color = primaryColor.copy(alpha = pAlpha),
                        radius = pRadius,
                        center = lCornerPivot,
                        style = Stroke(width = lerpFloat(0.010f * u, 0.002f * u, pEase)),
                    )
                }

                if (tMs >= 210f) {
                    val sparkElapsed = tMs - 210f
                    if (sparkElapsed in 0f..520f) {
                        for (i in lImpactSparks.indices) {
                            val sp = lImpactSparks[i]
                            if (sparkElapsed <= sp.lifeMs) {
                                val origin = if (i % 2 == 0) lCornerPivot else lPeakPoint
                                val sec = sparkElapsed / 1000f
                                val lifeFrac = sparkElapsed / sp.lifeMs
                                val decay = (1f - lifeFrac) * (1f - lifeFrac)
                                val sx = origin.x + sp.vx * u * sec
                                val sy = origin.y + (sp.vy * sec + 0.5f * sp.gravity * sec * sec) * u
                                val prevSec = (sec - 0.022f).coerceAtLeast(0f)
                                val tx = origin.x + sp.vx * u * prevSec
                                val ty = origin.y + (sp.vy * prevSec + 0.5f * sp.gravity * prevSec * prevSec) * u
                                val spColor = when (sp.colorSlot) {
                                    0 -> primaryColor
                                    1 -> secondaryColor
                                    else -> tertiaryColor
                                }
                                val spRadius = sp.radiusScale * u * lerpFloat(1.1f, 0.45f, lifeFrac)
                                drawLine(
                                    color = spColor.copy(alpha = 0.70f * decay),
                                    start = Offset(tx, ty),
                                    end = Offset(sx, sy),
                                    strokeWidth = spRadius * 1.45f,
                                    cap = StrokeCap.Round,
                                )
                                drawCircle(
                                    color = effectCoreColor.copy(alpha = 0.90f * decay),
                                    radius = spRadius * 0.75f,
                                    center = Offset(sx, sy),
                                )
                            }
                        }
                    }
                }
            }

            if (tMs >= 290f) {
                val fTopRaw = clamp01((tMs - 290f) / 140f)
                val fTopEase = easeOutBack(fTopRaw)
                val fTopCool = clamp01((tMs - 390f) / 210f)
                val fTopSlideX = lerpFloat(0.062f * u, 0f, easeOutCubic(fTopRaw))
                val fTopSlideY = lerpFloat(-0.024f * u, 0f, easeOutCubic(fTopRaw))
                val fWingPivot = Offset(geometryCache.px(0.5431f), geometryCache.py(0.4019f))
                val fWingTip = Offset(geometryCache.px(0.7959f), geometryCache.py(0.3581f))

                withTransform({
                    translate(left = fTopSlideX, top = fTopSlideY)
                    scale(scaleX = lerpFloat(0.88f, 1f, fTopEase), scaleY = lerpFloat(0.88f, 1f, fTopEase), pivot = fWingPivot)
                }) {
                    if (fTopCool < 0.99f) {
                        val glowA = (1f - fTopCool) * fTopRaw
                        drawPath(
                            path = geometryCache.fTopPath,
                            color = secondaryColor.copy(alpha = 0.34f * glowA),
                            style = geometryCache.fTopGlowStroke,
                        )
                    }
                    drawPath(
                        path = geometryCache.fTopPath,
                        color = coreColor.copy(alpha = fTopRaw),
                    )
                }

                if (tMs >= 390f) {
                    val sparkElapsed = tMs - 390f
                    if (sparkElapsed in 0f..560f) {
                        for (i in fImpactSparks.indices) {
                            val sp = fImpactSparks[i]
                            if (sparkElapsed <= sp.lifeMs) {
                                val origin = if (i % 3 == 0) fWingTip else fWingPivot
                                val sec = sparkElapsed / 1000f
                                val lifeFrac = sparkElapsed / sp.lifeMs
                                val decay = (1f - lifeFrac) * (1f - lifeFrac)
                                val sx = origin.x + sp.vx * u * sec
                                val sy = origin.y + (sp.vy * sec + 0.5f * sp.gravity * sec * sec) * u
                                val prevSec = (sec - 0.022f).coerceAtLeast(0f)
                                val tx = origin.x + sp.vx * u * prevSec
                                val ty = origin.y + (sp.vy * prevSec + 0.5f * sp.gravity * prevSec * prevSec) * u
                                val spColor = when (sp.colorSlot) {
                                    0 -> primaryColor
                                    1 -> secondaryColor
                                    else -> tertiaryColor
                                }
                                val spRadius = sp.radiusScale * u * lerpFloat(1.1f, 0.45f, lifeFrac)
                                drawLine(
                                    color = spColor.copy(alpha = 0.70f * decay),
                                    start = Offset(tx, ty),
                                    end = Offset(sx, sy),
                                    strokeWidth = spRadius * 1.45f,
                                    cap = StrokeCap.Round,
                                )
                                drawCircle(
                                    color = effectCoreColor.copy(alpha = 0.90f * decay),
                                    radius = spRadius * 0.75f,
                                    center = Offset(sx, sy),
                                )
                            }
                        }
                    }
                }
            }

            if (tMs >= 430f) {
                val spikeRaw = clamp01((tMs - 430f) / 150f)
                val spikeEase = easeOutBack(spikeRaw)
                val spikeCool = clamp01((tMs - 530f) / 220f)
                val spikePivot = Offset(geometryCache.px(0.5423f), geometryCache.py(0.4434f))
                val spikeBurstCenter = Offset(geometryCache.px(0.5877f), geometryCache.py(0.4928f))

                withTransform({
                    translate(
                        left = lerpFloat(0.055f * u, 0f, easeOutCubic(spikeRaw)),
                        top = lerpFloat(0.028f * u, 0f, easeOutCubic(spikeRaw)),
                    )
                    scale(scaleX = lerpFloat(0.84f, 1f, spikeEase), scaleY = lerpFloat(0.84f, 1f, spikeEase), pivot = spikePivot)
                }) {
                    if (spikeCool < 0.99f) {
                        val glowA = (1f - spikeCool) * spikeRaw
                        drawPath(
                            path = geometryCache.fSpikePath,
                            color = secondaryColor.copy(alpha = 0.38f * glowA),
                            style = geometryCache.fSpikeGlowStroke,
                        )
                    }
                    drawPath(
                        path = geometryCache.fSpikePath,
                        color = coreColor.copy(alpha = spikeRaw),
                    )
                }

                if (tMs >= 530f) {
                    val burstFrac = clamp01((tMs - 530f) / 240f)
                    if (burstFrac > 0f && burstFrac < 1f) {
                        val bEase = easeOutCubic(burstFrac)
                        val bAlpha = 1f - bEase
                        drawCircle(
                            color = secondaryColor.copy(alpha = 0.22f * bAlpha),
                            radius = lerpFloat(0.018f * u, 0.145f * u, bEase),
                            center = spikeBurstCenter,
                        )
                        drawCircle(
                            color = effectCoreColor.copy(alpha = 0.62f * bAlpha * bAlpha),
                            radius = lerpFloat(0.012f * u, 0.055f * u, bEase),
                            center = spikeBurstCenter,
                        )
                        for (i in radialRays.indices) {
                            val ray = radialRays[i]
                            val innerR = lerpFloat(0.014f * u, ray.lengthScale * 0.55f * u, bEase)
                            val outerR = lerpFloat(0.030f * u, ray.lengthScale * u, bEase)
                            val cosA = cos(ray.angleRad)
                            val sinA = sin(ray.angleRad)
                            val rayColor = if (i % 2 == 0) primaryColor else secondaryColor
                            drawLine(
                                color = rayColor.copy(alpha = 0.72f * bAlpha),
                                start = Offset(spikeBurstCenter.x + cosA * innerR, spikeBurstCenter.y + sinA * innerR),
                                end = Offset(spikeBurstCenter.x + cosA * outerR, spikeBurstCenter.y + sinA * outerR),
                                strokeWidth = ray.widthScale * u * (1f - bEase * 0.6f),
                                cap = StrokeCap.Round,
                            )
                        }
                    }
                }
            }

            if (tMs in 640f..900f) {
                val swFrac = clamp01((tMs - 640f) / 260f)
                val swEase = easeOutCubic(swFrac)
                val swAlpha = 1f - swEase
                val swRadius = lerpFloat(0.135f * u, 0.340f * u, swEase)
                val swCenter = Offset(geometryCache.px(0.53f), geometryCache.py(0.42f))
                val swStroke = lerpFloat(0.013f * u, 0.002f * u, swEase)

                drawCircle(
                    color = tertiaryColor.copy(alpha = 0.24f * swAlpha),
                    radius = swRadius,
                    center = swCenter,
                    style = Stroke(width = swStroke * 2.8f),
                )
                drawCircle(
                    color = secondaryColor.copy(alpha = 0.68f * swAlpha),
                    radius = swRadius,
                    center = swCenter,
                    style = Stroke(width = swStroke),
                )
            }

            if (tMs in 2120f..2500f) {
                val glintFrac = easeInOutCubic((tMs - 2120f) / 380f)
                val glintAlpha = sin(glintFrac * PI.toFloat()).coerceIn(0f, 1f)
                val sweepX = lerpFloat(geometryCache.px(0.24f), geometryCache.px(0.86f), glintFrac)
                val bandW = 0.058f * u
                val slant = 0.16f * u
                val topY = geometryCache.py(0.12f)
                val botY = geometryCache.py(0.70f)

                geometryCache.glintPath.rewind()
                geometryCache.glintPath.moveTo(sweepX - bandW * 0.5f + slant * 0.5f, topY)
                geometryCache.glintPath.lineTo(sweepX + bandW * 0.5f + slant * 0.5f, topY)
                geometryCache.glintPath.lineTo(sweepX + bandW * 0.5f - slant * 0.5f, botY)
                geometryCache.glintPath.lineTo(sweepX - bandW * 0.5f - slant * 0.5f, botY)
                geometryCache.glintPath.close()

                clipPath(geometryCache.monogramClipPath) {
                    drawPath(
                        path = geometryCache.glintPath,
                        color = secondaryColor.copy(alpha = 0.36f * glintAlpha),
                    )
                    drawLine(
                        color = glintCoreColor.copy(alpha = 0.94f * glintAlpha),
                        start = Offset(sweepX + slant * 0.5f, topY),
                        end = Offset(sweepX - slant * 0.5f, botY),
                        strokeWidth = 0.016f * u,
                    )
                }
            }

            if (tMs >= 760f) {
                val titleRaw = clamp01((tMs - 760f) / 260f)
                val titleEase = easeOutCubic(titleRaw)
                val titleSize = geometryCache.cachedTitleSize
                val titleCenterY = geometryCache.py(0.7193f)
                val titleBaselineY = titleCenterY + geometryCache.cachedTitleCenterOffsetY
                val titleLetterSpacing = lerpFloat(TITLE_START_LETTER_SPACING, TITLE_SETTLED_LETTER_SPACING, titleEase)

                titlePaint.textScaleX = TITLE_TEXT_SCALE_X
                titlePaint.textSize = titleSize
                titlePaint.letterSpacing = titleLetterSpacing
                titlePaint.color = coreColor.copy(alpha = titleEase).toArgb()

                val titleDrawX = safeCenterX + (titleLetterSpacing * titleSize * TITLE_TEXT_SCALE_X) * 0.5f
                val titleSlideY = lerpFloat(0.020f * u, 0f, titleEase)

                clipRect(
                    left = safeLeftPx,
                    top = titleCenterY - titleSize * 1.15f,
                    right = safeLeftPx + safeW,
                    bottom = titleCenterY + titleSize * 1.15f,
                ) {
                    drawContext.canvas.nativeCanvas.drawText(
                        TITLE_TEXT,
                        titleDrawX,
                        titleBaselineY + titleSlideY,
                        titlePaint,
                    )
                }
            }

            if (tMs >= 1040f) {
                val subRaw = clamp01((tMs - 1040f) / 320f)
                val subEase = easeOutCubic(subRaw)
                val subSize = geometryCache.cachedSubSize
                val subCenterY = geometryCache.py(0.7847f)
                val subBaselineY = subCenterY + geometryCache.cachedSubCenterOffsetY

                subtitlePaint.textSize = subSize
                subtitlePaint.letterSpacing = SUBTITLE_LETTER_SPACING
                subtitlePaint.color = subtitleColor.copy(alpha = 0.90f * subEase).toArgb()

                val subDrawX = safeCenterX + (subtitlePaint.letterSpacing * subtitlePaint.textSize) * 0.5f
                drawContext.canvas.nativeCanvas.drawText(
                    SUBTITLE_TEXT,
                    subDrawX,
                    subBaselineY,
                    subtitlePaint,
                )

                val visualTextW = geometryCache.cachedSubVisualW
                val ruleGap = 0.030f * u
                val ruleY = subCenterY
                val ruleStroke = geometryCache.cachedRuleStroke
                val ruleColor = secondaryColor.copy(alpha = 0.65f * subEase)

                val leftRuleInner = safeCenterX - visualTextW * 0.5f - ruleGap
                val leftRuleOuter = geometryCache.px(0.1802f)
                val rightRuleInner = safeCenterX + visualTextW * 0.5f + ruleGap
                val rightRuleOuter = geometryCache.px(0.8270f)

                if (leftRuleOuter < leftRuleInner) {
                    drawLine(
                        color = ruleColor,
                        start = Offset(leftRuleInner, ruleY),
                        end = Offset(lerpFloat(leftRuleInner, leftRuleOuter, subEase), ruleY),
                        strokeWidth = ruleStroke,
                        cap = StrokeCap.Round,
                    )
                }
                if (rightRuleOuter > rightRuleInner) {
                    drawLine(
                        color = ruleColor,
                        start = Offset(rightRuleInner, ruleY),
                        end = Offset(lerpFloat(rightRuleInner, rightRuleOuter, subEase), ruleY),
                        strokeWidth = ruleStroke,
                        cap = StrokeCap.Round,
                    )
                }
            }
        }
    }
}
