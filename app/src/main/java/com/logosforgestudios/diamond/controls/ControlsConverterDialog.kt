package com.logosforgestudios.diamond.controls

import android.content.Context
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoFixHigh
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.CloudDownload
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.Save
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import com.logosforgestudios.diamond.ui.theme.GothicAmethyst
import com.logosforgestudios.diamond.ui.theme.GothicAmethystGlow
import com.logosforgestudios.diamond.ui.theme.GothicBorder
import com.logosforgestudios.diamond.ui.theme.GothicBorderHighlight
import com.logosforgestudios.diamond.ui.theme.GothicCrimson
import com.logosforgestudios.diamond.ui.theme.GothicDimSilver
import com.logosforgestudios.diamond.ui.theme.GothicMutedSilver
import com.logosforgestudios.diamond.ui.theme.GothicObsidian
import com.logosforgestudios.diamond.ui.theme.GothicPitchBlack
import com.logosforgestudios.diamond.ui.theme.GothicSilver
import com.logosforgestudios.diamond.ui.theme.GothicSuccess
import com.logosforgestudios.diamond.ui.theme.GothicSurface
import com.logosforgestudios.diamond.ui.theme.GothicSurfaceElevated
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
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
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch
import java.nio.charset.StandardCharsets

private val GothPitchBlack = Color(0xFF050508)
private val GothObsidian = Color(0xFF0B0B0F)
private val GothCharcoal = Color(0xFF131318)
private val GothCharcoalElevated = Color(0xFF1B1B22)
private val GothBorder = Color(0xFF2A2A32)
private val GothBorderHighlight = Color(0xFF484854)
private val GothWhite = Color(0xFFFFFFFF)
private val GothSoftWhite = Color(0xFFE6E6EC)
private val GothMutedGray = Color(0xFFA0A0AC)
private val GothDimGray = Color(0xFF6E6E7A)
private val GothMutedError = Color(0xFFE0B4B4)

@Composable
fun OnlineConverterSetupDialog(
    context: Context,
    onDismiss: () -> Unit,
    onComplete: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    var isSyncing by remember { mutableStateOf(false) }
    var statusText by remember { mutableStateOf<String?>(null) }

    Dialog(
        onDismissRequest = { if (!isSyncing) onDismiss() },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.92f)
                .heightIn(max = 600.dp),
            shape = RoundedCornerShape(22.dp),
            color = GothObsidian,
            tonalElevation = 6.dp,
            border = BorderStroke(1.dp, GothBorderHighlight),
        ) {
            Column(
                modifier = Modifier
                    .padding(24.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Surface(
                        modifier = Modifier.size(48.dp),
                        shape = RoundedCornerShape(14.dp),
                        color = GothCharcoalElevated,
                        border = BorderStroke(1.dp, GothBorder),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                imageVector = Icons.Rounded.CloudDownload,
                                contentDescription = null,
                                tint = GothWhite,
                                modifier = Modifier.size(26.dp),
                            )
                        }
                    }
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Online Controls Converter Setup",
                            style = MaterialTheme.typography.titleLarge,
                            fontWeight = FontWeight.Bold,
                            color = GothWhite,
                        )
                        Text(
                            text = "Optional cloud sync for starter templates",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothMutedGray,
                        )
                    }
                    if (!isSyncing) {
                        IconButton(
                            onClick = onDismiss,
                            colors = IconButtonDefaults.iconButtonColors(
                                contentColor = GothWhite,
                            ),
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Close,
                                contentDescription = "Close",
                            )
                        }
                    }
                }

                Card(
                    shape = RoundedCornerShape(16.dp),
                    border = BorderStroke(1.dp, GothBorder),
                    colors = CardDefaults.cardColors(
                        containerColor = GothCharcoal,
                    ),
                ) {
                    Column(
                        modifier = Modifier.padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = "Download the latest converter schema & starter templates directly from:",
                            style = MaterialTheme.typography.bodyMedium,
                            color = GothSoftWhite,
                        )
                        Surface(
                            shape = RoundedCornerShape(14.dp),
                            color = GothCharcoalElevated,
                            border = BorderStroke(1.dp, GothBorder),
                        ) {
                            Text(
                                text = "isamasih-kryptonite.github.io/diamond-controls-converter",
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = FontWeight.SemiBold,
                                color = GothWhite,
                                modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp),
                            )
                        }
                        Text(
                            text = "This keeps external community templates out of the core APK while enabling instant conversion for Zalith 1, Zalith 2, MojoLauncher/MJ, and DroidBridge layouts — with native Virtual Joystick preservation, exact ARGB colors, stroke width, corner radii, and aspect-safe layout scaling.",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothMutedGray,
                        )
                    }
                }

                if (isSyncing || statusText != null) {
                    Surface(
                        shape = RoundedCornerShape(16.dp),
                        color = GothCharcoalElevated,
                        border = BorderStroke(1.dp, GothBorder),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier.padding(14.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            if (isSyncing) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(20.dp),
                                    color = GothWhite,
                                    strokeWidth = 2.5.dp,
                                )
                            } else {
                                Icon(
                                    imageVector = Icons.Rounded.CheckCircle,
                                    contentDescription = null,
                                    tint = GothWhite,
                                    modifier = Modifier.size(20.dp),
                                )
                            }
                            Text(
                                text = statusText ?: "Downloading manifest & starter templates...",
                                style = MaterialTheme.typography.bodySmall,
                                color = GothWhite,
                            )
                        }
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    OutlinedButton(
                        onClick = {
                            TouchControlsConverter.markOnlineSetupDone(context)
                            onComplete()
                        },
                        enabled = !isSyncing,
                        modifier = Modifier.weight(1f),
                        shape = CircleShape,
                        border = BorderStroke(1.dp, GothBorderHighlight),
                        colors = ButtonDefaults.outlinedButtonColors(
                            containerColor = GothCharcoal,
                            contentColor = GothWhite,
                            disabledContainerColor = GothCharcoal.copy(alpha = 0.5f),
                            disabledContentColor = GothDimGray,
                        ),
                    ) {
                        Text("Use Offline Engine")
                    }
                    Button(
                        onClick = {
                            isSyncing = true
                            statusText = "Connecting over HTTPS..."
                            scope.launch {
                                val manifest = TouchControlsConverter.syncOnlineManifest(context)
                                TouchControlsConverter.markOnlineSetupDone(context)
                                statusText = manifest.statusMessage
                                isSyncing = false
                                onComplete()
                            }
                        },
                        enabled = !isSyncing,
                        modifier = Modifier.weight(1.2f),
                        shape = CircleShape,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = GothWhite,
                            contentColor = GothPitchBlack,
                            disabledContainerColor = GothCharcoalElevated,
                            disabledContentColor = GothDimGray,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.CloudDownload,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Text("Download & Setup", fontWeight = FontWeight.Bold)
                    }
                }

                LegalNoticeFooter()
            }
        }
    }
}

@Composable
fun ControlsConverterDialog(
    context: Context,
    onDismiss: () -> Unit,
    onOpenOnlineSetup: () -> Unit,
    onConverted: (TouchControlLayout, Boolean) -> Unit,
) {
    val scope = rememberCoroutineScope()
    val localContext = LocalContext.current
    val displayMetrics = localContext.resources.displayMetrics
    val screenDensity = displayMetrics.density.takeIf { it > 0.1f } ?: 2.0f
    val landscapeScreenWidthDp = (maxOf(displayMetrics.widthPixels, displayMetrics.heightPixels) / screenDensity).coerceAtLeast(320f)
    val landscapeScreenHeightDp = (minOf(displayMetrics.widthPixels, displayMetrics.heightPixels) / screenDensity).coerceAtLeast(240f)
    var manifest by remember { mutableStateOf(TouchControlsConverter.loadCachedManifest(context)) }
    var usePasteMode by remember { mutableStateOf(false) }
    var pastedJson by remember { mutableStateOf("") }
    var sourceBytes by remember { mutableStateOf<ByteArray?>(null) }
    var sourceLabel by remember { mutableStateOf("") }
    var selectedFormat by remember { mutableStateOf(SourceLauncherFormat.AUTO) }
    var keepNativeJoystick by remember { mutableStateOf(true) }
    var includeSprintOnForwardLock by remember { mutableStateOf(true) }
    var customName by remember { mutableStateOf("") }
    var customAuthor by remember { mutableStateOf("") }
    var lastConvertedSignature by remember { mutableStateOf("") }
    var conversionReport by remember { mutableStateOf<ConversionReport?>(null) }
    var errorMessage by remember { mutableStateOf<String?>(null) }
    var isLoadingTemplate by remember { mutableStateOf(false) }

    val chipColors = FilterChipDefaults.filterChipColors(
        containerColor = GothCharcoal,
        labelColor = GothMutedGray,
        iconColor = GothMutedGray,
        selectedContainerColor = GothWhite,
        selectedLabelColor = GothPitchBlack,
        selectedLeadingIconColor = GothPitchBlack,
    )
    val unselectedChipBorder = FilterChipDefaults.filterChipBorder(
        enabled = true,
        selected = false,
        borderColor = GothBorder,
        selectedBorderColor = GothWhite,
        borderWidth = 1.dp,
        selectedBorderWidth = 1.dp,
    )
    val textFieldColors = OutlinedTextFieldDefaults.colors(
        focusedTextColor = GothWhite,
        unfocusedTextColor = GothWhite,
        focusedContainerColor = Color.Transparent,
        unfocusedContainerColor = Color.Transparent,
        disabledContainerColor = Color.Transparent,
        cursorColor = GothWhite,
        focusedBorderColor = GothWhite,
        unfocusedBorderColor = GothBorder,
        focusedLabelColor = GothWhite,
        unfocusedLabelColor = GothMutedGray,
        focusedPlaceholderColor = GothDimGray,
        unfocusedPlaceholderColor = GothDimGray,
    )
    val switchColors = SwitchDefaults.colors(
        checkedThumbColor = GothPitchBlack,
        checkedTrackColor = GothWhite,
        checkedBorderColor = GothWhite,
        uncheckedThumbColor = GothMutedGray,
        uncheckedTrackColor = GothPitchBlack,
        uncheckedBorderColor = GothBorderHighlight,
        disabledCheckedThumbColor = GothDimGray,
        disabledCheckedTrackColor = GothCharcoalElevated,
        disabledUncheckedThumbColor = GothDimGray,
        disabledUncheckedTrackColor = GothPitchBlack,
        disabledUncheckedBorderColor = GothBorder,
    )

    val filePicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            runCatching {
                val resolver = context.contentResolver
                val bytes = resolver.openInputStream(uri)?.use { it.readBytes() }
                    ?: throw IllegalArgumentException("Unable to read selected file.")
                var displayName: String? = null
                resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                    if (cursor.moveToFirst()) {
                        val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                        if (idx >= 0) displayName = cursor.getString(idx)
                    }
                }
                val cleanName = (displayName ?: "Imported Controls")
                    .substringAfterLast('/')
                    .removeSuffix(".json")
                    .removeSuffix(".JSON")
                    .removeSuffix(".zip")
                    .removeSuffix(".ZIP")
                    .trim()
                    .ifBlank { "Imported Controls" }
                sourceBytes = bytes
                sourceLabel = displayName ?: cleanName
                usePasteMode = false
                errorMessage = null
            }.onFailure { err ->
                errorMessage = err.message ?: "Failed to open selected file."
            }
        }
    }

    LaunchedEffect(
        sourceBytes,
        pastedJson,
        usePasteMode,
        selectedFormat,
        keepNativeJoystick,
        includeSprintOnForwardLock,
        landscapeScreenWidthDp,
        landscapeScreenHeightDp,
        screenDensity,
    ) {
        val activeBytes = if (usePasteMode) {
            if (pastedJson.isBlank()) null else pastedJson.toByteArray(StandardCharsets.UTF_8)
        } else {
            sourceBytes
        }
        if (activeBytes == null || activeBytes.isEmpty()) {
            conversionReport = null
            errorMessage = null
            return@LaunchedEffect
        }
        val fallbackName = if (usePasteMode) {
            "Pasted Controls"
        } else {
            sourceLabel
                .removeSuffix(".json")
                .removeSuffix(".JSON")
                .removeSuffix(".zip")
                .removeSuffix(".ZIP")
                .ifBlank { "Converted Controls" }
        }
        val options = ConverterOptions(
            format = selectedFormat,
            screenWidthDp = landscapeScreenWidthDp,
            screenHeightDp = landscapeScreenHeightDp,
            convertJoysticksToWasd = !keepNativeJoystick,
            includeSprintOnForwardLock = includeSprintOnForwardLock,
            density = screenDensity,
        )
        runCatching {
            TouchControlsConverter.convertBytes(activeBytes, fallbackName, options)
        }.onSuccess { report ->
            conversionReport = report
            errorMessage = null
            val sig = "${report.layout.name}|${report.layout.author}|${report.detectedFormat.name}|${activeBytes.size}"
            if (sig != lastConvertedSignature) {
                lastConvertedSignature = sig
                customName = report.layout.name
                customAuthor = report.layout.author
            }
        }.onFailure { err ->
            conversionReport = null
            errorMessage = err.message ?: "Unable to parse controls layout."
        }
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.95f)
                .heightIn(max = 760.dp),
            shape = RoundedCornerShape(22.dp),
            color = GothObsidian,
            tonalElevation = 6.dp,
            border = BorderStroke(1.dp, GothBorderHighlight),
        ) {
            Column(
                modifier = Modifier.padding(20.dp),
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
                        color = GothCharcoalElevated,
                        border = BorderStroke(1.dp, GothBorder),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                imageVector = Icons.Rounded.AutoFixHigh,
                                contentDescription = null,
                                tint = GothWhite,
                                modifier = Modifier.size(24.dp),
                            )
                        }
                    }
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = "Touch Controls Converter",
                            style = MaterialTheme.typography.titleLarge,
                            fontWeight = FontWeight.Bold,
                            color = GothWhite,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = "Zalith 1/2, MojoLauncher/MJ, DroidBridge → Diamond v3",
                            style = MaterialTheme.typography.bodySmall,
                            color = GothMutedGray,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    FilledTonalIconButton(
                        onClick = onOpenOnlineSetup,
                        shape = CircleShape,
                        colors = IconButtonDefaults.filledTonalIconButtonColors(
                            containerColor = GothCharcoalElevated,
                            contentColor = GothWhite,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Sync,
                            contentDescription = "Online Setup & Sync",
                        )
                    }
                    IconButton(
                        onClick = onDismiss,
                        colors = IconButtonDefaults.iconButtonColors(
                            contentColor = GothWhite,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Close",
                        )
                    }
                }

                Column(
                    modifier = Modifier
                        .weight(1f, fill = false)
                        .verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        FilterChip(
                            selected = !usePasteMode,
                            onClick = { usePasteMode = false },
                            shape = CircleShape,
                            colors = chipColors,
                            border = if (!usePasteMode) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                            label = { Text("Import File (.json / .zip)") },
                            leadingIcon = {
                                Icon(
                                    imageVector = Icons.Rounded.FolderOpen,
                                    contentDescription = null,
                                    modifier = Modifier.size(18.dp),
                                )
                            },
                            modifier = Modifier.weight(1f),
                        )
                        FilterChip(
                            selected = usePasteMode,
                            onClick = { usePasteMode = true },
                            shape = CircleShape,
                            colors = chipColors,
                            border = if (usePasteMode) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                            label = { Text("Paste JSON") },
                            leadingIcon = {
                                Icon(
                                    imageVector = Icons.Rounded.Code,
                                    contentDescription = null,
                                    modifier = Modifier.size(18.dp),
                                )
                            },
                            modifier = Modifier.weight(1f),
                        )
                    }

                    if (!usePasteMode) {
                        Card(
                            shape = RoundedCornerShape(16.dp),
                            border = BorderStroke(1.dp, GothBorder),
                            colors = CardDefaults.cardColors(
                                containerColor = GothCharcoal,
                            ),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(14.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = if (sourceLabel.isNotBlank()) sourceLabel else "No layout file selected",
                                        style = MaterialTheme.typography.titleSmall,
                                        fontWeight = FontWeight.SemiBold,
                                        color = GothWhite,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(
                                        text = "Supports .json layouts and MojoLauncher / MJ .zip packs",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothMutedGray,
                                    )
                                }
                                FilledTonalButton(
                                    onClick = {
                                        filePicker.launch(
                                            arrayOf(
                                                "application/json",
                                                "application/zip",
                                                "application/x-zip-compressed",
                                                "text/plain",
                                                "*/*",
                                            ),
                                        )
                                    },
                                    shape = CircleShape,
                                    colors = ButtonDefaults.filledTonalButtonColors(
                                        containerColor = GothCharcoalElevated,
                                        contentColor = GothWhite,
                                    ),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.FolderOpen,
                                        contentDescription = null,
                                        modifier = Modifier.size(18.dp),
                                    )
                                    Spacer(modifier = Modifier.width(6.dp))
                                    Text("Browse")
                                }
                            }
                        }
                    } else {
                        OutlinedTextField(
                            value = pastedJson,
                            onValueChange = { pastedJson = it },
                            label = { Text("Paste Controls JSON") },
                            placeholder = { Text("{ \"mControlDataList\": [ ... ] }") },
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(132.dp),
                            shape = RoundedCornerShape(16.dp),
                            colors = textFieldColors,
                            maxLines = 8,
                        )
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(
                                text = "Starter Templates",
                                style = MaterialTheme.typography.labelLarge,
                                fontWeight = FontWeight.SemiBold,
                                color = GothMutedGray,
                            )
                            if (isLoadingTemplate) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(16.dp),
                                    color = GothWhite,
                                    strokeWidth = 2.dp,
                                )
                            } else {
                                Text(
                                    text = if (manifest.fromOnline) "Online synced" else "Offline ready",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = GothSoftWhite,
                                )
                            }
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            manifest.templates.forEach { tpl ->
                                val isSelected = sourceLabel == tpl.name && !usePasteMode
                                FilterChip(
                                    selected = isSelected,
                                    onClick = {
                                        if (tpl.builtInJson != null) {
                                            sourceBytes = tpl.builtInJson.toByteArray(StandardCharsets.UTF_8)
                                            sourceLabel = tpl.name
                                            usePasteMode = false
                                            selectedFormat = SourceLauncherFormat.AUTO
                                            errorMessage = null
                                        } else if (tpl.url != null) {
                                            isLoadingTemplate = true
                                            errorMessage = null
                                            scope.launch {
                                                val bytes = TouchControlsConverter.fetchOnlineTemplateBytes(tpl.url)
                                                isLoadingTemplate = false
                                                if (bytes != null) {
                                                    sourceBytes = bytes
                                                    sourceLabel = tpl.name
                                                    usePasteMode = false
                                                    selectedFormat = SourceLauncherFormat.AUTO
                                                } else {
                                                    errorMessage = "Unable to download template '${tpl.name}'."
                                                }
                                            }
                                        }
                                    },
                                    shape = CircleShape,
                                    colors = chipColors,
                                    border = if (isSelected) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                                    label = { Text(tpl.name) },
                                )
                            }
                        }
                    }

                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(
                                text = "Source Format",
                                style = MaterialTheme.typography.labelLarge,
                                fontWeight = FontWeight.SemiBold,
                                color = GothMutedGray,
                            )
                            val detected = conversionReport?.detectedFormat
                            if (detected != null) {
                                Surface(
                                    shape = CircleShape,
                                    color = GothCharcoalElevated,
                                    border = BorderStroke(1.dp, GothBorderHighlight),
                                ) {
                                    Text(
                                        text = "Detected: ${detected.displayName}",
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.SemiBold,
                                        color = GothWhite,
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                    )
                                }
                            }
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            SourceLauncherFormat.entries.forEach { fmt ->
                                val isSelected = selectedFormat == fmt
                                FilterChip(
                                    selected = isSelected,
                                    onClick = { selectedFormat = fmt },
                                    shape = CircleShape,
                                    colors = chipColors,
                                    border = if (isSelected) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                                    label = { Text(fmt.displayName) },
                                )
                            }
                        }
                    }

                    Card(
                        shape = RoundedCornerShape(16.dp),
                        border = BorderStroke(1.dp, GothBorder),
                        colors = CardDefaults.cardColors(
                            containerColor = GothCharcoal,
                        ),
                    ) {
                        Column(
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = "Keep Native MJ Joystick",
                                        style = MaterialTheme.typography.bodyMedium,
                                        fontWeight = FontWeight.SemiBold,
                                        color = GothWhite,
                                    )
                                    Text(
                                        text = "Preserves analog sticks natively instead of converting to WASD D-Pad",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothMutedGray,
                                    )
                                }
                                Switch(
                                    checked = keepNativeJoystick,
                                    onCheckedChange = { keepNativeJoystick = it },
                                    colors = switchColors,
                                )
                            }
                            HorizontalDivider(color = GothBorder)
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = "Add Sprint Toggle on Forward-Lock",
                                        style = MaterialTheme.typography.bodyMedium,
                                        fontWeight = FontWeight.SemiBold,
                                        color = GothWhite,
                                    )
                                    Text(
                                        text = "Places a toggleable SPRINT (L-Ctrl) button above W",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = GothMutedGray,
                                    )
                                }
                                Switch(
                                    checked = includeSprintOnForwardLock && !keepNativeJoystick,
                                    onCheckedChange = { includeSprintOnForwardLock = it },
                                    enabled = !keepNativeJoystick,
                                    colors = switchColors,
                                )
                            }
                        }
                    }

                    if (errorMessage != null) {
                        Surface(
                            shape = RoundedCornerShape(16.dp),
                            color = GothCharcoalElevated,
                            border = BorderStroke(1.dp, GothBorderHighlight),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Row(
                                modifier = Modifier.padding(14.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Warning,
                                    contentDescription = null,
                                    tint = GothMutedError,
                                )
                                Text(
                                    text = errorMessage ?: "",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = GothSoftWhite,
                                )
                            }
                        }
                    }

                    val report = conversionReport
                    if (report != null) {
                        Card(
                            shape = RoundedCornerShape(16.dp),
                            border = BorderStroke(1.dp, GothBorder),
                            colors = CardDefaults.cardColors(
                                containerColor = GothCharcoal,
                            ),
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    PreviewStatPill(
                                        label = "Buttons",
                                        value = report.convertedButtonCount.toString(),
                                        modifier = Modifier.weight(1f),
                                    )
                                    PreviewStatPill(
                                        label = if (keepNativeJoystick) "Native Joysticks" else "Joysticks → WASD",
                                        value = if (keepNativeJoystick) report.layout.joysticks.size.toString() else report.joysticksConverted.toString(),
                                        modifier = Modifier.weight(1f),
                                    )
                                    PreviewStatPill(
                                        label = "Warnings",
                                        value = report.warnings.size.toString(),
                                        modifier = Modifier.weight(1f),
                                    )
                                }

                                if (report.warnings.isNotEmpty()) {
                                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                        report.warnings.take(4).forEach { warn ->
                                            Text(
                                                text = "• $warn",
                                                style = MaterialTheme.typography.bodySmall,
                                                color = GothMutedGray,
                                            )
                                        }
                                        if (report.warnings.size > 4) {
                                            Text(
                                                text = "+ ${report.warnings.size - 4} more warnings",
                                                style = MaterialTheme.typography.labelSmall,
                                                color = GothMutedGray,
                                            )
                                        }
                                    }
                                }

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    OutlinedTextField(
                                        value = customName,
                                        onValueChange = { customName = it },
                                        label = { Text("Layout Name") },
                                        singleLine = true,
                                        shape = RoundedCornerShape(14.dp),
                                        colors = textFieldColors,
                                        modifier = Modifier.weight(1.2f),
                                    )
                                    OutlinedTextField(
                                        value = customAuthor,
                                        onValueChange = { customAuthor = it },
                                        label = { Text("Author") },
                                        singleLine = true,
                                        shape = RoundedCornerShape(14.dp),
                                        colors = textFieldColors,
                                        modifier = Modifier.weight(1f),
                                    )
                                }
                            }
                        }
                    }

                    LegalNoticeFooter()
                }

                val activeReport = conversionReport
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    FilledTonalButton(
                        onClick = {
                            if (activeReport != null) {
                                val saved = TouchControlsManager.saveConvertedLayout(
                                    context = context,
                                    report = activeReport,
                                    customName = customName,
                                    customAuthor = customAuthor,
                                    setActive = true,
                                )
                                onConverted(saved, false)
                            }
                        },
                        enabled = activeReport != null && (activeReport.layout.buttons.isNotEmpty() || activeReport.layout.joysticks.isNotEmpty()),
                        modifier = Modifier.weight(1f),
                        shape = CircleShape,
                        colors = ButtonDefaults.filledTonalButtonColors(
                            containerColor = GothCharcoalElevated,
                            contentColor = GothWhite,
                            disabledContainerColor = GothCharcoal,
                            disabledContentColor = GothDimGray,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Save,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text("Save & Activate")
                    }
                    Button(
                        onClick = {
                            if (activeReport != null) {
                                val saved = TouchControlsManager.saveConvertedLayout(
                                    context = context,
                                    report = activeReport,
                                    customName = customName,
                                    customAuthor = customAuthor,
                                    setActive = true,
                                )
                                onConverted(saved, true)
                            }
                        },
                        enabled = activeReport != null && (activeReport.layout.buttons.isNotEmpty() || activeReport.layout.joysticks.isNotEmpty()),
                        modifier = Modifier.weight(1f),
                        shape = CircleShape,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = GothWhite,
                            contentColor = GothPitchBlack,
                            disabledContainerColor = GothCharcoalElevated,
                            disabledContentColor = GothDimGray,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Edit,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp),
                        )
                        Spacer(modifier = Modifier.width(6.dp))
                        Text("Save & Open Editor", fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }
}

@Composable
private fun PreviewStatPill(
    label: String,
    value: String,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(14.dp),
        color = GothPitchBlack,
        border = BorderStroke(1.dp, GothBorder),
    ) {
        Column(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 10.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text(
                text = value,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.Bold,
                color = GothWhite,
            )
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                color = GothMutedGray,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun LegalNoticeFooter() {
    Surface(
        shape = RoundedCornerShape(16.dp),
        color = GothPitchBlack,
        border = BorderStroke(1.dp, GothBorder),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
            verticalAlignment = Alignment.Top,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Icon(
                imageVector = Icons.Rounded.Info,
                contentDescription = null,
                tint = GothDimGray,
                modifier = Modifier
                    .padding(top = 1.dp)
                    .size(16.dp),
            )
            Text(
                text = TouchControlsConverter.LEGAL_NOTICE,
                style = MaterialTheme.typography.labelSmall,
                color = GothMutedGray,
            )
        }
    }
}
