package com.logosforgestudios.diamond.ui.theme

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.os.Build
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat

private val GothicShapes = Shapes(
    extraSmall = RoundedCornerShape(10.dp),
    small = RoundedCornerShape(14.dp),
    medium = RoundedCornerShape(18.dp),
    large = RoundedCornerShape(24.dp),
    extraLarge = RoundedCornerShape(28.dp),
)

fun parseHexColorOrDefault(hex: String, fallback: Color = ControlEditorWhite): Color {
    val clean = hex.trim().removePrefix("#").removePrefix("0x").removePrefix("0X")
    val parsed = when (clean.length) {
        6 -> clean.toLongOrNull(16)?.let { Color(0xFF000000L or it) }
        8 -> clean.toLongOrNull(16)?.let { Color(it) }
        else -> null
    }
    return parsed ?: fallback
}

fun colorToHex(color: Color): String {
    val r = (color.red * 255f).toInt().coerceIn(0, 255)
    val g = (color.green * 255f).toInt().coerceIn(0, 255)
    val b = (color.blue * 255f).toInt().coerceIn(0, 255)
    return String.format("#%02X%02X%02X", r, g, b)
}

val AccentSeedChoices = listOf(
    "Monochrome" to ControlEditorWhite,
    "Silver" to Color(0xFFD8D8D8),
    "Ash" to ControlEditorMutedText,
    "Charcoal" to ControlEditorCharcoalElevated,
    "Obsidian" to ControlEditorObsidian,
    "Pitch" to ControlEditorPitchBlack,
)

private tailrec fun Context.findActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.findActivity()
    else -> null
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun DiamondLauncherTheme(
    darkTheme: Boolean = true,
    dynamicColor: Boolean = false,
    amoledDark: Boolean = true,
    accentColorName: String = "Pure White",
    themeMode: String = "control_editor",
    customAccentHex: String = "#FFFFFF",
    expressiveMotion: Boolean = true,
    highContrastBorders: Boolean = false,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = view.context.findActivity()?.window ?: return@SideEffect
            val insetsController = WindowCompat.getInsetsController(window, view)
            insetsController.isAppearanceLightStatusBars = false
            insetsController.isAppearanceLightNavigationBars = false
        }
    }

    val resolvedMode = when {
        themeMode.equals("material_you", ignoreCase = true) -> "material_you"
        themeMode.equals("custom", ignoreCase = true) -> "custom"
        else -> "control_editor"
    }

    val effectiveScheme: ColorScheme = when (resolvedMode) {
        "material_you" -> {
            val dyn = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                dynamicDarkColorScheme(context)
            } else {
                darkColorScheme(
                    primary = Color(0xFFABC7FF),
                    onPrimary = Color(0xFF002F65),
                    primaryContainer = Color(0xFF1F3A60),
                    onPrimaryContainer = Color(0xFFD7E3FF),
                    secondary = Color(0xFFBEC6DC),
                    background = Color(0xFF0E1116),
                    surface = Color(0xFF141820),
                    surfaceContainerLowest = Color(0xFF0B0E13),
                    surfaceContainerLow = Color(0xFF141820),
                    surfaceContainer = Color(0xFF1A1F29),
                    surfaceContainerHigh = Color(0xFF232936),
                    surfaceContainerHighest = Color(0xFF2E3545),
                    outline = Color(0xFF566076),
                    outlineVariant = Color(0xFF333B4D),
                )
            }
            val bg = if (amoledDark) lerp(ControlEditorPitchBlack, dyn.background, 0.35f) else dyn.background
            val surf = if (amoledDark) lerp(ControlEditorObsidian, dyn.surfaceContainerLow, 0.55f) else dyn.surface
            val surfCard = lerp(ControlEditorCharcoal, dyn.surfaceContainer, 0.65f)
            val surfElev = lerp(ControlEditorCharcoalElevated, dyn.surfaceContainerHigh, 0.72f)
            val borderCol = if (highContrastBorders) lerp(dyn.outline, Color.White, 0.2f) else dyn.outlineVariant
            val borderHi = if (highContrastBorders) lerp(dyn.primary, Color.White, 0.25f) else dyn.outline

            GothicPitchBlack = bg
            GothicObsidian = surf
            GothicSurface = surfCard
            GothicSurfaceElevated = surfElev
            GothicBorder = borderCol
            GothicBorderHighlight = borderHi
            GothicAmethyst = dyn.primary
            GothicAmethystGlow = lerp(dyn.primary, Color.White, 0.35f)
            GothicCrimson = dyn.tertiary
            GothicSilver = dyn.onSurface
            GothicMutedSilver = dyn.onSurfaceVariant
            GothicDimSilver = lerp(dyn.onSurfaceVariant, bg, 0.35f)
            GothicSuccess = dyn.primary
            GothicWarning = dyn.tertiary
            GothicAmethystContainer = dyn.primaryContainer
            GothicOnAmethystContainer = dyn.onPrimaryContainer
            GothicCrimsonContainer = dyn.tertiaryContainer
            GothicOnCrimsonContainer = dyn.onTertiaryContainer

            dyn.copy(
                background = bg,
                surface = surf,
                surfaceContainerLowest = bg,
                surfaceContainerLow = surf,
                surfaceContainer = surfCard,
                surfaceContainerHigh = surfElev,
                outline = borderHi,
                outlineVariant = borderCol,
            )
        }
        "custom" -> {
            val seed = parseHexColorOrDefault(customAccentHex, ControlEditorWhite)
            val onSeed = if (seed.luminance() > 0.45f) ControlEditorPitchBlack else ControlEditorWhite
            val bg = if (amoledDark) ControlEditorPitchBlack else lerp(ControlEditorPitchBlack, seed, 0.06f)
            val obs = lerp(ControlEditorObsidian, seed, 0.05f)
            val surf = lerp(ControlEditorCharcoal, seed, 0.09f)
            val elev = lerp(ControlEditorCharcoalElevated, seed, 0.14f)
            val borderCol = lerp(ControlEditorBorder, seed, if (highContrastBorders) 0.32f else 0.18f)
            val borderHi = lerp(ControlEditorBorderHighlight, seed, if (highContrastBorders) 0.52f else 0.36f)
            val container = lerp(ControlEditorCharcoalElevated, seed, 0.24f)
            val onContainer = if (container.luminance() > 0.48f) ControlEditorPitchBlack else ControlEditorWhite
            val glow = lerp(seed, Color.White, 0.35f)
            val muted = lerp(ControlEditorMutedText, seed, 0.16f)
            val dim = lerp(ControlEditorDimText, seed, 0.12f)

            GothicPitchBlack = bg
            GothicObsidian = obs
            GothicSurface = surf
            GothicSurfaceElevated = elev
            GothicBorder = borderCol
            GothicBorderHighlight = borderHi
            GothicAmethyst = seed
            GothicAmethystGlow = glow
            GothicCrimson = glow
            GothicSilver = ControlEditorWhite
            GothicMutedSilver = muted
            GothicDimSilver = dim
            GothicSuccess = seed
            GothicWarning = glow
            GothicAmethystContainer = container
            GothicOnAmethystContainer = onContainer
            GothicCrimsonContainer = container
            GothicOnCrimsonContainer = onContainer

            darkColorScheme(
                primary = seed,
                onPrimary = onSeed,
                primaryContainer = container,
                onPrimaryContainer = onContainer,
                secondary = elev,
                onSecondary = ControlEditorWhite,
                secondaryContainer = elev,
                onSecondaryContainer = ControlEditorWhite,
                tertiary = glow,
                onTertiary = onSeed,
                tertiaryContainer = surf,
                onTertiaryContainer = ControlEditorWhite,
                background = bg,
                onBackground = ControlEditorWhite,
                surface = obs,
                onSurface = ControlEditorWhite,
                surfaceVariant = elev,
                onSurfaceVariant = muted,
                surfaceContainerLowest = bg,
                surfaceContainerLow = obs,
                surfaceContainer = surf,
                surfaceContainerHigh = elev,
                surfaceContainerHighest = borderCol,
                outline = borderHi,
                outlineVariant = borderCol,
                error = glow,
                onError = onSeed,
                errorContainer = container,
                onErrorContainer = onContainer,
                inverseSurface = ControlEditorWhite,
                inverseOnSurface = bg,
                inversePrimary = elev,
                scrim = bg,
            )
        }
        else -> {
            // Control Editor default pure neutral monochrome palette
            val primaryAccent = when (accentColorName) {
                "Silver Mist" -> Color(0xFFD8D8D8)
                "Ash" -> ControlEditorMutedText
                "Moonlight" -> Color(0xFFE2E2E2)
                else -> ControlEditorWhite
            }
            val bg = ControlEditorPitchBlack
            val obs = ControlEditorObsidian
            val surf = ControlEditorCharcoal
            val elev = ControlEditorCharcoalElevated
            val borderCol = if (highContrastBorders) Color(0xFF3E3E3E) else ControlEditorBorder
            val borderHi = if (highContrastBorders) Color(0xFF606060) else ControlEditorBorderHighlight

            GothicPitchBlack = bg
            GothicObsidian = obs
            GothicSurface = surf
            GothicSurfaceElevated = elev
            GothicBorder = borderCol
            GothicBorderHighlight = borderHi
            GothicAmethyst = primaryAccent
            GothicAmethystGlow = Color(0xFFD8D8D8)
            GothicCrimson = Color(0xFFE4E4E4)
            GothicSilver = ControlEditorWhite
            GothicMutedSilver = ControlEditorMutedText
            GothicDimSilver = ControlEditorDimText
            GothicSuccess = Color(0xFFE4E4E4)
            GothicWarning = Color(0xFFD8D8D8)
            GothicAmethystContainer = elev
            GothicOnAmethystContainer = ControlEditorWhite
            GothicCrimsonContainer = elev
            GothicOnCrimsonContainer = ControlEditorWhite

            darkColorScheme(
                primary = primaryAccent,
                onPrimary = ControlEditorPitchBlack,
                primaryContainer = elev,
                onPrimaryContainer = ControlEditorWhite,
                secondary = elev,
                onSecondary = ControlEditorWhite,
                secondaryContainer = elev,
                onSecondaryContainer = ControlEditorWhite,
                tertiary = Color(0xFFD8D8D8),
                onTertiary = ControlEditorPitchBlack,
                tertiaryContainer = surf,
                onTertiaryContainer = ControlEditorWhite,
                background = bg,
                onBackground = ControlEditorWhite,
                surface = obs,
                onSurface = ControlEditorWhite,
                surfaceVariant = elev,
                onSurfaceVariant = ControlEditorMutedText,
                surfaceContainerLowest = bg,
                surfaceContainerLow = obs,
                surfaceContainer = surf,
                surfaceContainerHigh = elev,
                surfaceContainerHighest = borderCol,
                outline = borderHi,
                outlineVariant = borderCol,
                error = Color(0xFFE4E4E4),
                onError = ControlEditorPitchBlack,
                errorContainer = elev,
                onErrorContainer = ControlEditorWhite,
                inverseSurface = ControlEditorWhite,
                inverseOnSurface = bg,
                inversePrimary = elev,
                scrim = bg,
            )
        }
    }

    MaterialExpressiveTheme(
        colorScheme = effectiveScheme,
        typography = DiamondTypography,
        shapes = GothicShapes,
        motionScheme = if (expressiveMotion) MotionScheme.expressive() else MotionScheme.standard(),
        content = content,
    )
}

@Composable
fun GothicCursiveBrandTitle(
    text: String,
    modifier: Modifier = Modifier,
    fontSize: TextUnit = 34.sp,
    color: Color = GothicSilver,
) {
    var measuredWidthPx by remember { mutableFloatStateOf(0f) }
    val revealProgress = remember(text) { Animatable(0f) }
    LaunchedEffect(text) {
        revealProgress.snapTo(0f)
        revealProgress.animateTo(
            targetValue = 1f,
            animationSpec = tween(
                durationMillis = 1150,
                easing = FastOutSlowInEasing,
            ),
        )
    }

    val shimmerTransition = rememberInfiniteTransition(label = "gothic_cursive_shimmer")
    val shimmerPhase by shimmerTransition.animateFloat(
        initialValue = -0.45f,
        targetValue = 1.45f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 4200, easing = LinearEasing),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "gothic_cursive_shimmer_phase",
    )

    val muted = GothicMutedSilver
    val glow = GothicAmethystGlow
    val shimmerBrush = remember(color, muted, glow, shimmerPhase, measuredWidthPx) {
        val width = if (measuredWidthPx > 1f) measuredWidthPx else 600f
        val bandWidth = (width * 0.55f).coerceAtLeast(180f)
        val startX = shimmerPhase * width - bandWidth * 0.5f
        val endX = startX + bandWidth
        Brush.linearGradient(
            colorStops = arrayOf(
                0.0f to muted,
                0.26f to color,
                0.44f to glow,
                0.50f to Color.White,
                0.56f to glow,
                0.74f to color,
                1.0f to muted,
            ),
            start = Offset(startX, 0f),
            end = Offset(endX, 64f),
        )
    }

    Text(
        text = text,
        maxLines = 1,
        softWrap = false,
        overflow = TextOverflow.Visible,
        style = TextStyle(
            fontFamily = GothicCursiveFontFamily,
            fontWeight = FontWeight.Normal,
            fontSize = fontSize,
            lineHeight = fontSize * 1.28f,
            letterSpacing = 0.6.sp,
            brush = shimmerBrush,
            shadow = Shadow(
                color = Color.White.copy(alpha = 0.28f),
                offset = Offset(0f, 2f),
                blurRadius = 12f,
            ),
        ),
        modifier = modifier
            .onSizeChanged { measuredWidthPx = it.width.toFloat() }
            .drawWithContent {
                val padLeft = size.height * 0.30f
                val padRight = size.height * 0.35f
                val totalW = size.width + padLeft + padRight
                val clipRight = (-padLeft + totalW * revealProgress.value).coerceIn(
                    -padLeft,
                    size.width + padRight,
                )
                clipRect(
                    left = -padLeft,
                    top = -size.height * 0.22f,
                    right = clipRight,
                    bottom = size.height * 1.25f,
                ) {
                    this@drawWithContent.drawContent()
                }
            },
    )
}
