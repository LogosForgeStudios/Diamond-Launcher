package com.logosforgestudios.diamond.ui

import android.content.Intent
import android.graphics.BitmapFactory
import android.net.Uri
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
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
import androidx.compose.material.icons.rounded.AutoFixHigh
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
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
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.logosforgestudios.diamond.engine.DmodValidator
import com.logosforgestudios.diamond.ui.theme.DiamondSansFontFamily
import com.logosforgestudios.diamond.ui.theme.GothicAmethyst
import com.logosforgestudios.diamond.ui.theme.GothicBorder
import com.logosforgestudios.diamond.ui.theme.GothicBorderHighlight
import com.logosforgestudios.diamond.ui.theme.GothicCursiveBrandTitle
import com.logosforgestudios.diamond.ui.theme.GothicDimSilver
import com.logosforgestudios.diamond.ui.theme.GothicMutedSilver
import com.logosforgestudios.diamond.ui.theme.GothicObsidian
import com.logosforgestudios.diamond.ui.theme.GothicPitchBlack
import com.logosforgestudios.diamond.ui.theme.GothicSilver
import com.logosforgestudios.diamond.ui.theme.GothicSurface
import com.logosforgestudios.diamond.ui.theme.GothicSurfaceElevated
import com.logosforgestudios.diamond.ui.theme.colorToHex
import com.logosforgestudios.diamond.ui.theme.parseHexColorOrDefault
import com.logosforgestudios.diamond.update.UpdateCheckResult
import com.logosforgestudios.diamond.update.UpdateManager
import com.logosforgestudios.diamond.update.UpdateReleaseInfo
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import kotlin.math.PI
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.min
import kotlin.math.sin

@Composable
fun DiamondColorWheelPicker(
    initialHex: String,
    onSaveColor: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val initialColor = remember(initialHex) { parseHexColorOrDefault(initialHex, Color.White) }
    val initialHsv = remember(initialColor) {
        val hsv = FloatArray(3)
        android.graphics.Color.colorToHSV(initialColor.toArgb(), hsv)
        hsv
    }
    var hue by remember(initialHex) { mutableFloatStateOf(initialHsv[0]) }
    var sat by remember(initialHex) { mutableFloatStateOf(initialHsv[1]) }
    var value by remember(initialHex) { mutableFloatStateOf(initialHsv[2].coerceAtLeast(0.25f)) }
    var savedBanner by remember { mutableStateOf(false) }

    val pickedColor = remember(hue, sat, value) {
        Color(android.graphics.Color.HSVToColor(floatArrayOf(hue, sat, value)))
    }
    val pickedHex = remember(pickedColor) { colorToHex(pickedColor) }
    val onPickedColor = if (pickedColor.luminance() > 0.48f) GothicPitchBlack else Color.White

    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(18.dp),
        color = GothicObsidian,
        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column {
                    Text(
                        text = "Custom Color Wheel",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                        color = GothicSilver,
                    )
                    Text(
                        text = "Drag on the wheel to craft your accent & surface tint",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.bodySmall,
                        color = GothicMutedSilver,
                    )
                }
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .background(pickedColor)
                            .border(1.5.dp, GothicBorderHighlight, CircleShape),
                    )
                    Text(
                        text = pickedHex,
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.Bold),
                        color = GothicSilver,
                    )
                }
            }

            val updateFromOffset: (Offset, Float) -> Unit = { pos, sizePx ->
                val radius = sizePx / 2f
                val dx = pos.x - radius
                val dy = pos.y - radius
                val dist = hypot(dx.toDouble(), dy.toDouble()).toFloat()
                val newSat = (dist / radius).coerceIn(0f, 1f)
                var angleDeg = (atan2(dy.toDouble(), dx.toDouble()) * 180.0 / PI).toFloat()
                if (angleDeg < 0f) angleDeg += 360f
                hue = angleDeg
                sat = newSat
                savedBanner = false
            }

            val hueColors = remember {
                listOf(
                    Color.Red,
                    Color.Yellow,
                    Color.Green,
                    Color.Cyan,
                    Color.Blue,
                    Color.Magenta,
                    Color.Red,
                )
            }

            Box(
                modifier = Modifier
                    .size(204.dp)
                    .padding(6.dp),
                contentAlignment = Alignment.Center,
            ) {
                Canvas(
                    modifier = Modifier
                        .size(192.dp)
                        .pointerInput(Unit) {
                            detectTapGestures { offset ->
                                updateFromOffset(offset, size.width.toFloat())
                            }
                        }
                        .pointerInput(Unit) {
                            detectDragGestures { change, _ ->
                                change.consume()
                                updateFromOffset(change.position, size.width.toFloat())
                            }
                        },
                ) {
                    val radius = min(size.width, size.height) / 2f
                    val center = Offset(size.width / 2f, size.height / 2f)

                    drawCircle(
                        brush = Brush.sweepGradient(hueColors, center = center),
                        radius = radius,
                        center = center,
                    )
                    drawCircle(
                        brush = Brush.radialGradient(
                            colors = listOf(Color.White, Color.Transparent),
                            center = center,
                            radius = radius,
                        ),
                        radius = radius,
                        center = center,
                    )
                    if (value < 1f) {
                        drawCircle(
                            color = Color.Black.copy(alpha = (1f - value).coerceIn(0f, 0.85f)),
                            radius = radius,
                            center = center,
                        )
                    }
                    drawCircle(
                        color = GothicBorderHighlight,
                        radius = radius,
                        center = center,
                        style = Stroke(width = 2.dp.toPx()),
                    )

                    val angleRad = hue * (PI / 180.0)
                    val indicatorOffset = Offset(
                        x = center.x + (cos(angleRad) * sat * radius).toFloat(),
                        y = center.y + (sin(angleRad) * sat * radius).toFloat(),
                    )
                    drawCircle(
                        color = Color.Black.copy(alpha = 0.65f),
                        radius = 11.dp.toPx(),
                        center = indicatorOffset,
                    )
                    drawCircle(
                        color = pickedColor,
                        radius = 8.dp.toPx(),
                        center = indicatorOffset,
                    )
                    drawCircle(
                        color = Color.White,
                        radius = 9.5.dp.toPx(),
                        center = indicatorOffset,
                        style = Stroke(width = 2.dp.toPx()),
                    )
                }
            }

            Column(modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "Brightness",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelMedium,
                        color = GothicMutedSilver,
                    )
                    Text(
                        text = "${(value * 100f).toInt()}%",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelMedium,
                        color = GothicSilver,
                    )
                }
                Slider(
                    value = value,
                    onValueChange = {
                        value = it
                        savedBanner = false
                    },
                    valueRange = 0.25f..1f,
                    colors = SliderDefaults.colors(
                        thumbColor = pickedColor,
                        activeTrackColor = pickedColor,
                        inactiveTrackColor = GothicBorder,
                    ),
                )
            }

            // Quick curated swatches
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                listOf(
                    "#FFFFFF",
                    "#60A5FA",
                    "#A78BFA",
                    "#34D399",
                    "#F59E0B",
                    "#F43F5E",
                ).forEach { hex ->
                    val swatch = parseHexColorOrDefault(hex)
                    val isPicked = pickedHex.equals(hex, ignoreCase = true)
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(28.dp)
                            .clip(RoundedCornerShape(8.dp))
                            .background(swatch)
                            .border(
                                width = if (isPicked) 2.dp else 1.dp,
                                color = if (isPicked) Color.White else GothicBorder,
                                shape = RoundedCornerShape(8.dp),
                            )
                            .pointerInput(hex) {
                                detectTapGestures {
                                    val arr = FloatArray(3)
                                    android.graphics.Color.colorToHSV(swatch.toArgb(), arr)
                                    hue = arr[0]
                                    sat = arr[1]
                                    value = arr[2].coerceAtLeast(0.25f)
                                    savedBanner = false
                                }
                            },
                    )
                }
            }

            Button(
                onClick = {
                    onSaveColor(pickedHex)
                    savedBanner = true
                },
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(14.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = pickedColor,
                    contentColor = onPickedColor,
                ),
            ) {
                Icon(
                    imageVector = Icons.Rounded.Check,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(modifier = Modifier.width(8.dp))
                Text(
                    text = if (savedBanner) "Saved ($pickedHex)" else "Save & Apply Custom Color",
                    fontFamily = DiamondSansFontFamily,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
}

@Composable
fun LogosForgeEmblemBadge(
    modifier: Modifier = Modifier,
) {
    val accent = GothicAmethyst
    val silver = GothicSilver
    val muted = GothicMutedSilver
    Surface(
        modifier = modifier.size(64.dp),
        shape = RoundedCornerShape(16.dp),
        color = GothicPitchBlack,
        border = BorderStroke(1.2.dp, GothicBorderHighlight),
    ) {
        Box(contentAlignment = Alignment.Center) {
            // Exact LogosForge Studios interlocking L+F monogram from LogosForgeIntroOverlay
            Canvas(modifier = Modifier.size(56.dp)) {
                val s = min(size.width, size.height)
                val ox = (size.width - s) * 0.5f
                val oy = (size.height - s) * 0.5f + s * 0.08f
                fun px(nx: Float): Float = ox + nx * s
                fun py(ny: Float): Float = oy + ny * s

                val lPath = Path().apply {
                    moveTo(px(0.5670f), py(0.1515f))
                    lineTo(px(0.3652f), py(0.3349f))
                    lineTo(px(0.4250f), py(0.3030f))
                    lineTo(px(0.3094f), py(0.5542f))
                    lineTo(px(0.4825f), py(0.5534f))
                    lineTo(px(0.5080f), py(0.4960f))
                    lineTo(px(0.4083f), py(0.4960f))
                    lineTo(px(0.3126f), py(0.5518f))
                    lineTo(px(0.4083f), py(0.4833f))
                    close()
                }
                val fTopPath = Path().apply {
                    moveTo(px(0.4625f), py(0.4665f))
                    lineTo(px(0.5431f), py(0.4019f))
                    lineTo(px(0.7321f), py(0.4019f))
                    lineTo(px(0.7959f), py(0.3581f))
                    lineTo(px(0.5263f), py(0.3581f))
                    close()
                }
                val fSpikePath = Path().apply {
                    moveTo(px(0.7161f), py(0.4434f))
                    lineTo(px(0.5423f), py(0.4434f))
                    lineTo(px(0.4442f), py(0.6699f))
                    lineTo(px(0.5518f), py(0.5686f))
                    lineTo(px(0.5877f), py(0.4928f))
                    lineTo(px(0.6475f), py(0.4928f))
                    close()
                }

                val metalBrush = Brush.verticalGradient(
                    colors = listOf(Color.White, silver, muted),
                    startY = py(0.14f),
                    endY = py(0.68f),
                )
                val edgeStroke = Stroke(
                    width = 1.dp.toPx(),
                    cap = StrokeCap.Round,
                    join = StrokeJoin.Miter,
                )
                drawPath(lPath, brush = metalBrush)
                drawPath(fTopPath, brush = metalBrush)
                drawPath(fSpikePath, brush = metalBrush)
                drawPath(lPath, color = accent.copy(alpha = 0.55f), style = edgeStroke)
                drawPath(fTopPath, color = accent.copy(alpha = 0.55f), style = edgeStroke)
                drawPath(fSpikePath, color = accent.copy(alpha = 0.55f), style = edgeStroke)
            }
        }
    }
}

@Composable
fun DiamondAboutSection(
    onUpdateFound: (UpdateReleaseInfo) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val currentVersion = remember { UpdateManager.getCurrentVersionName(context) }

    var avatarBitmap by remember { mutableStateOf<ImageBitmap?>(null) }
    var checkingUpdate by remember { mutableStateOf(false) }
    var updateStatusText by remember { mutableStateOf("Tap Check for Updates to verify against GitHub Releases") }
    var isUpToDate by remember { mutableStateOf<Boolean?>(null) }

    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) {
            runCatching {
                val conn = (URL("https://github.com/GoyDevv.png?size=200").openConnection() as HttpURLConnection).apply {
                    connectTimeout = 5000
                    readTimeout = 5000
                    instanceFollowRedirects = true
                    setRequestProperty("User-Agent", "Diamond-Launcher")
                }
                conn.inputStream.use { stream ->
                    BitmapFactory.decodeStream(stream)?.asImageBitmap()
                }
            }.getOrNull()?.let { bmp ->
                avatarBitmap = bmp
            }
        }
    }

    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        // Top Hero: GoyDevv GitHub PFP + LFS Logo + Diamond Launcher
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(22.dp),
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorderHighlight),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(18.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    // GitHub Profile Picture (GoyDevv)
                    Box(
                        modifier = Modifier
                            .size(64.dp)
                            .clip(CircleShape)
                            .background(GothicSurfaceElevated)
                            .border(1.5.dp, GothicAmethyst, CircleShape),
                        contentAlignment = Alignment.Center,
                    ) {
                        val bmp = avatarBitmap
                        if (bmp != null) {
                            Image(
                                bitmap = bmp,
                                contentDescription = "GoyDevv GitHub Avatar",
                                contentScale = ContentScale.Crop,
                                modifier = Modifier
                                    .size(64.dp)
                                    .clip(CircleShape),
                            )
                        } else {
                            Text(
                                text = "GD",
                                fontFamily = DiamondSansFontFamily,
                                style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold),
                                color = GothicSilver,
                            )
                        }
                    }

                    // LogosForge Studios Logo beside it
                    LogosForgeEmblemBadge()
                }

                GothicCursiveBrandTitle(
                    text = "Diamond Launcher",
                    fontSize = 28.sp,
                )

                Text(
                    text = "GoyDevv • LogosForge Studios",
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                    color = GothicSilver,
                )

                Surface(
                    shape = RoundedCornerShape(999.dp),
                    color = GothicSurfaceElevated,
                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Text(
                        text = "v$currentVersion • API ${DmodValidator.CURRENT_API_VERSION_STR}",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelMedium,
                        color = GothicMutedSilver,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 5.dp),
                    )
                }
            }
        }

        // Software Updates Card
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(18.dp),
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorder),
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Icon(
                        imageVector = if (isUpToDate == true) Icons.Rounded.CheckCircle else Icons.Rounded.SystemUpdate,
                        contentDescription = null,
                        tint = GothicAmethyst,
                        modifier = Modifier.size(20.dp),
                    )
                    Text(
                        text = "Software Updates",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                        color = GothicSilver,
                    )
                }
                Text(
                    text = updateStatusText,
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                )
                Button(
                    onClick = {
                        if (checkingUpdate) return@Button
                        checkingUpdate = true
                        updateStatusText = "Checking GitHub Releases..."
                        scope.launch {
                            when (val res = UpdateManager.checkForUpdates(context)) {
                                is UpdateCheckResult.UpdateAvailable -> {
                                    isUpToDate = false
                                    updateStatusText = "Update available: ${res.release.tagName} (installed: v$currentVersion)"
                                    onUpdateFound(res.release)
                                }
                                is UpdateCheckResult.UpToDate -> {
                                    isUpToDate = true
                                    updateStatusText = "You are up to date (v$currentVersion)."
                                }
                                is UpdateCheckResult.Error -> {
                                    isUpToDate = null
                                    updateStatusText = "Update check failed: ${res.message}"
                                }
                            }
                            checkingUpdate = false
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(14.dp),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothicAmethyst,
                        contentColor = if (GothicAmethyst.luminance() > 0.48f) GothicPitchBlack else Color.White,
                    ),
                ) {
                    if (checkingUpdate) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(16.dp),
                            strokeWidth = 2.dp,
                            color = if (GothicAmethyst.luminance() > 0.48f) GothicPitchBlack else Color.White,
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Text("Checking...", fontFamily = DiamondSansFontFamily)
                    } else {
                        Icon(Icons.Rounded.Refresh, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(modifier = Modifier.width(8.dp))
                        Text("Check for Updates", fontFamily = DiamondSansFontFamily, fontWeight = FontWeight.SemiBold)
                    }
                }
            }
        }

        // Repository Card
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(18.dp),
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorder),
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Code,
                        contentDescription = null,
                        tint = GothicAmethyst,
                        modifier = Modifier.size(20.dp),
                    )
                    Text(
                        text = "Official Repository",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                        color = GothicSilver,
                    )
                }
                Text(
                    text = "github.com/LogosForgeStudios/Diamond-Launcher",
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                OutlinedButton(
                    onClick = {
                        runCatching {
                            context.startActivity(
                                Intent(
                                    Intent.ACTION_VIEW,
                                    Uri.parse("https://github.com/LogosForgeStudios/Diamond-Launcher"),
                                ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                            )
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(14.dp),
                    border = BorderStroke(1.dp, GothicBorderHighlight),
                ) {
                    Text(
                        text = "Open on GitHub",
                        fontFamily = DiamondSansFontFamily,
                        color = GothicSilver,
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Icon(
                        imageVector = Icons.Rounded.OpenInNew,
                        contentDescription = null,
                        tint = GothicSilver,
                        modifier = Modifier.size(16.dp),
                    )
                }
            }
        }

        // Credits & Open Source Card
        Surface(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(18.dp),
            color = GothicObsidian,
            border = BorderStroke(1.dp, GothicBorder),
        ) {
            Column(
                modifier = Modifier.padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text(
                    text = "Credits & Open Source",
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.SemiBold),
                    color = GothicSilver,
                )
                AboutCreditRow(
                    title = "GoyDevv (LogosForge Studios)",
                    subtitle = "Creator, Lead Developer & Diamond Launcher Architecture",
                )
                AboutCreditRow(
                    title = "Horizon Engine",
                    subtitle = "Native Rust + Vulkan Minecraft client & rendering backend",
                )
                AboutCreditRow(
                    title = "DL Testers (Discord)",
                    subtitle = "Special thanks to our dedicated beta testers: ! PRICKX | *Has Unlocked Games*, NAHIM G, Atlast, ISG®TRX IRAQ, PHANTOM [BUSY], R3han, Sion, and Tempy.",
                )
                AboutCreditRow(
                    title = "Proprietary Launcher + Open-Source Components",
                    subtitle = "Diamond Launcher UI & DiamondAPI are proprietary (LogosForge Studios). Includes MIT/Apache-2.0/MPL-2.0 open-source components (Horizon Engine, Wasmi, Material 3).",
                )
                var showNoticesDialog by remember { mutableStateOf(false) }
                var noticesText by remember { mutableStateOf<String?>(null) }
                LaunchedEffect(showNoticesDialog) {
                    if (showNoticesDialog && noticesText == null) {
                        noticesText = withContext(Dispatchers.IO) {
                            runCatching {
                                context.assets.open("THIRD_PARTY_NOTICES.txt").bufferedReader().use { it.readText() }
                            }.getOrElse { "Unable to load THIRD_PARTY_NOTICES.txt." }
                        }
                    }
                }
                OutlinedButton(
                    onClick = { showNoticesDialog = true },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(12.dp),
                    border = BorderStroke(1.dp, GothicBorder),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Code,
                        contentDescription = null,
                        tint = GothicSilver,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = "View Third-Party Licenses & Notices",
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelLarge,
                        color = GothicSilver,
                    )
                }
                if (showNoticesDialog) {
                    AlertDialog(
                        onDismissRequest = { showNoticesDialog = false },
                        containerColor = GothicObsidian,
                        title = {
                            Text(
                                text = "Third-Party Notices",
                                fontFamily = DiamondSansFontFamily,
                                style = MaterialTheme.typography.titleMedium,
                                color = GothicSilver,
                            )
                        },
                        text = {
                            val scrollState = rememberScrollState()
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(320.dp)
                                    .verticalScroll(scrollState),
                            ) {
                                Text(
                                    text = noticesText ?: "Loading notices...",
                                    fontFamily = DiamondSansFontFamily,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = GothicMutedSilver,
                                )
                            }
                        },
                        confirmButton = {
                            TextButton(onClick = { showNoticesDialog = false }) {
                                Text("Close", color = GothicSilver)
                            }
                        },
                    )
                }
                AboutCreditRow(
                    title = "Legal Disclaimer",
                    subtitle = "NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.",
                )
            }
        }
    }
}

@Composable
private fun AboutCreditRow(
    title: String,
    subtitle: String,
) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = GothicSurface,
        border = BorderStroke(1.dp, GothicBorder),
    ) {
        Column(
            modifier = Modifier.padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(3.dp),
        ) {
            Text(
                text = title,
                fontFamily = DiamondSansFontFamily,
                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.SemiBold),
                color = GothicSilver,
            )
            Text(
                text = subtitle,
                fontFamily = DiamondSansFontFamily,
                style = MaterialTheme.typography.bodySmall,
                color = GothicMutedSilver,
            )
        }
    }
}

@Composable
fun OutdatedModMigrationDialog(
    modFile: File,
    modDisplayName: String,
    detectedApiVersion: String,
    onMigrated: () -> Unit,
    onDismiss: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    var migrating by remember { mutableStateOf(false) }
    var statusMessage by remember { mutableStateOf<String?>(null) }

    AlertDialog(
        onDismissRequest = { if (!migrating) onDismiss() },
        containerColor = GothicObsidian,
        titleContentColor = GothicSilver,
        textContentColor = GothicMutedSilver,
        icon = {
            Icon(
                imageVector = Icons.Rounded.Warning,
                contentDescription = null,
                tint = GothicAmethyst,
            )
        },
        title = {
            Text(
                text = "Outdated Mod Version",
                fontFamily = DiamondSansFontFamily,
                fontWeight = FontWeight.Bold,
            )
        },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(
                    text = "\"$modDisplayName\" targets API version ${detectedApiVersion.ifBlank { "unknown" }}, while Diamond Launcher currently uses API ${DmodValidator.CURRENT_API_VERSION_STR}.",
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.bodyMedium,
                    color = GothicSilver,
                )
                Text(
                    text = "Do you want to migrate this mod's manifest to API ${DmodValidator.CURRENT_API_VERSION_STR}? A .bak backup is saved automatically before modifying the archive.",
                    fontFamily = DiamondSansFontFamily,
                    style = MaterialTheme.typography.bodySmall,
                    color = GothicMutedSilver,
                )
                statusMessage?.let { msg ->
                    Text(
                        text = msg,
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelMedium,
                        color = GothicAmethyst,
                    )
                }
            }
        },
        confirmButton = {
            Button(
                enabled = !migrating,
                onClick = {
                    migrating = true
                    statusMessage = "Migrating mod manifest..."
                    scope.launch {
                        val res = withContext(Dispatchers.IO) {
                            DmodValidator.migrateModArchive(modFile)
                        }
                        res.onSuccess {
                            migrating = false
                            onMigrated()
                        }.onFailure { err ->
                            migrating = false
                            statusMessage = "Migration failed: ${err.message ?: err.javaClass.simpleName}"
                        }
                    }
                },
                colors = ButtonDefaults.buttonColors(
                    containerColor = GothicAmethyst,
                    contentColor = if (GothicAmethyst.luminance() > 0.48f) GothicPitchBlack else Color.White,
                ),
            ) {
                Icon(Icons.Rounded.AutoFixHigh, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(modifier = Modifier.width(6.dp))
                Text(if (migrating) "Migrating..." else "Migrate Mod", fontFamily = DiamondSansFontFamily)
            }
        },
        dismissButton = {
            TextButton(
                enabled = !migrating,
                onClick = onDismiss,
            ) {
                Text("Cancel", fontFamily = DiamondSansFontFamily, color = GothicMutedSilver)
            }
        },
    )
}
