package com.logosforgestudios.diamond.update

import android.content.Intent
import android.net.Uri
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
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
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Memory
import androidx.compose.material.icons.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Security
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material.icons.rounded.VerifiedUser
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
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
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch
import java.util.Locale

private val UpdateObsidian = Color(0xFF0E0E11)
private val UpdateSurface = Color(0xFF17171C)
private val UpdateSurfaceElevated = Color(0xFF1F1F26)
private val UpdateBorder = Color(0xFF2B2B34)
private val UpdateMuted = Color(0xFFA6A6B3)
private val UpdateAccent = Color(0xFFE4E4EC)
private val UpdateSuccess = Color(0xFF4ADE80)
private val UpdateWarning = Color(0xFFFBBF24)
private val UpdateError = Color(0xFFF87171)

@Composable
fun DiamondUpdateDialog(
    release: UpdateReleaseInfo,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var downloadState by remember(release.tagName) {
        mutableStateOf<UpdateDownloadState>(UpdateDownloadState.Idle)
    }
    var needsInstallPermission by remember { mutableStateOf(false) }

    val startDownload: () -> Unit = {
        scope.launch {
            needsInstallPermission = false
            val result = UpdateManager.downloadAndVerifyApk(
                context = context,
                release = release,
                onStateChanged = { state -> downloadState = state },
            )
            if (result is UpdateDownloadState.ReadyToInstall) {
                if (UpdateManager.canInstallPackages(context)) {
                    UpdateManager.installApk(context, result.apkFile)
                } else {
                    needsInstallPermission = true
                }
            }
        }
    }

    Dialog(
        onDismissRequest = {
            if (downloadState !is UpdateDownloadState.Downloading &&
                downloadState !is UpdateDownloadState.VerifyingChecksum
            ) {
                onDismiss()
            }
        },
        properties = DialogProperties(usePlatformDefaultWidth = false),
    ) {
        Surface(
            modifier = Modifier
                .fillMaxWidth(0.93f)
                .heightIn(max = 680.dp),
            shape = RoundedCornerShape(26.dp),
            color = UpdateObsidian,
            border = BorderStroke(1.dp, UpdateBorder),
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
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        modifier = Modifier.weight(1f),
                    ) {
                        Surface(
                            modifier = Modifier.size(44.dp),
                            shape = RoundedCornerShape(14.dp),
                            color = UpdateSurfaceElevated,
                            border = BorderStroke(1.dp, UpdateBorder),
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    imageVector = Icons.Rounded.SystemUpdate,
                                    contentDescription = null,
                                    tint = UpdateAccent,
                                    modifier = Modifier.size(22.dp),
                                )
                            }
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = release.releaseTitle,
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.Bold,
                                color = Color.White,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = "v${release.currentVersion}  →  v${release.versionName}",
                                style = MaterialTheme.typography.labelMedium,
                                color = UpdateSuccess,
                                fontWeight = FontWeight.SemiBold,
                            )
                        }
                    }
                    IconButton(
                        onClick = onDismiss,
                        enabled = downloadState !is UpdateDownloadState.Downloading &&
                            downloadState !is UpdateDownloadState.VerifyingChecksum,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Close",
                            tint = UpdateMuted,
                        )
                    }
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    UpdateMetaChip(
                        icon = Icons.Rounded.Memory,
                        label = release.selectedAsset?.matchedAbi ?: release.devicePrimaryAbi,
                        tint = UpdateAccent,
                    )
                    if (release.selectedAsset != null && release.selectedAsset.sizeBytes > 0L) {
                        UpdateMetaChip(
                            icon = Icons.Rounded.Download,
                            label = formatBytes(release.selectedAsset.sizeBytes),
                            tint = UpdateMuted,
                        )
                    }
                    if (!release.expectedSha256.isNullOrBlank()) {
                        UpdateMetaChip(
                            icon = Icons.Rounded.Security,
                            label = "SHA-256",
                            tint = UpdateSuccess,
                        )
                    }
                }

                HorizontalDivider(color = UpdateBorder)

                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f, fill = false)
                        .heightIn(min = 120.dp, max = 330.dp),
                    shape = RoundedCornerShape(18.dp),
                    color = UpdateSurface,
                    border = BorderStroke(1.dp, UpdateBorder),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .verticalScroll(rememberScrollState())
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        if (release.changelogMarkdown.isBlank()) {
                            Text(
                                text = "This release includes stability improvements and engine updates.",
                                style = MaterialTheme.typography.bodyMedium,
                                color = UpdateMuted,
                            )
                        } else {
                            MarkdownChangelogView(markdown = release.changelogMarkdown)
                        }
                    }
                }

                when (val st = downloadState) {
                    is UpdateDownloadState.Idle -> {
                        if (release.selectedAsset != null) {
                            Text(
                                text = "Package: ${release.selectedAsset.name}",
                                style = MaterialTheme.typography.labelSmall,
                                color = UpdateMuted,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }

                    is UpdateDownloadState.Downloading -> {
                        val animatedProgress by animateFloatAsState(
                            targetValue = st.progress,
                            label = "apk_download_progress",
                        )
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(16.dp),
                            color = UpdateSurfaceElevated,
                            border = BorderStroke(1.dp, UpdateBorder),
                        ) {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(
                                        text = "Downloading update...",
                                        style = MaterialTheme.typography.labelLarge,
                                        fontWeight = FontWeight.SemiBold,
                                        color = Color.White,
                                    )
                                    Text(
                                        text = "${(st.progress * 100f).toInt()}%",
                                        style = MaterialTheme.typography.labelLarge,
                                        fontWeight = FontWeight.Bold,
                                        color = UpdateSuccess,
                                    )
                                }
                                if (st.totalBytes > 0L) {
                                    LinearProgressIndicator(
                                        progress = { animatedProgress },
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .height(8.dp)
                                            .clip(RoundedCornerShape(4.dp)),
                                        color = UpdateSuccess,
                                        trackColor = UpdateBorder,
                                    )
                                    Text(
                                        text = "${formatBytes(st.bytesDownloaded)} / ${formatBytes(st.totalBytes)}",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = UpdateMuted,
                                    )
                                } else {
                                    LinearProgressIndicator(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .height(8.dp)
                                            .clip(RoundedCornerShape(4.dp)),
                                        color = UpdateSuccess,
                                        trackColor = UpdateBorder,
                                    )
                                    Text(
                                        text = "${formatBytes(st.bytesDownloaded)} downloaded",
                                        style = MaterialTheme.typography.labelSmall,
                                        color = UpdateMuted,
                                    )
                                }
                            }
                        }
                    }

                    is UpdateDownloadState.VerifyingChecksum -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(16.dp),
                            color = UpdateSurfaceElevated,
                            border = BorderStroke(1.dp, UpdateBorder),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(14.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(20.dp),
                                    strokeWidth = 2.5.dp,
                                    color = UpdateSuccess,
                                )
                                Text(
                                    text = "Verifying SHA-256 integrity...",
                                    style = MaterialTheme.typography.bodyMedium,
                                    fontWeight = FontWeight.Medium,
                                    color = Color.White,
                                )
                            }
                        }
                    }

                    is UpdateDownloadState.ReadyToInstall -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(16.dp),
                            color = UpdateSurfaceElevated,
                            border = BorderStroke(1.dp, UpdateSuccess.copy(alpha = 0.5f)),
                        ) {
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Icon(
                                        imageVector = if (st.sha256Verified) Icons.Rounded.VerifiedUser else Icons.Rounded.CheckCircle,
                                        contentDescription = null,
                                        tint = UpdateSuccess,
                                        modifier = Modifier.size(18.dp),
                                    )
                                    Text(
                                        text = if (st.sha256Verified) {
                                            "SHA-256 Verified • Ready to Install"
                                        } else {
                                            "Download Complete • Ready to Install"
                                        },
                                        style = MaterialTheme.typography.labelLarge,
                                        fontWeight = FontWeight.Bold,
                                        color = UpdateSuccess,
                                    )
                                }
                                if (needsInstallPermission) {
                                    Text(
                                        text = "Allow 'Install unknown apps' for Diamond Launcher, then tap Install APK.",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = UpdateWarning,
                                    )
                                }
                            }
                        }
                    }

                    is UpdateDownloadState.Failed -> {
                        Surface(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(16.dp),
                            color = UpdateSurfaceElevated,
                            border = BorderStroke(1.dp, UpdateError.copy(alpha = 0.5f)),
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(14.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.ErrorOutline,
                                    contentDescription = null,
                                    tint = UpdateError,
                                    modifier = Modifier.size(20.dp),
                                )
                                Text(
                                    text = st.message,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = UpdateError,
                                )
                            }
                        }
                    }
                }

                HorizontalDivider(color = UpdateBorder)

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (release.htmlUrl.isNotBlank()) {
                        TextButton(
                            onClick = {
                                runCatching {
                                    context.startActivity(
                                        Intent(Intent.ACTION_VIEW, Uri.parse(release.htmlUrl)).apply {
                                            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                                        },
                                    )
                                }
                            },
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.OpenInNew,
                                contentDescription = null,
                                modifier = Modifier.size(16.dp),
                                tint = UpdateMuted,
                            )
                            Spacer(Modifier.width(6.dp))
                            Text("GitHub", color = UpdateMuted)
                        }
                    } else {
                        Spacer(Modifier.width(4.dp))
                    }

                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        val busy = downloadState is UpdateDownloadState.Downloading ||
                            downloadState is UpdateDownloadState.VerifyingChecksum

                        if (!busy) {
                            OutlinedButton(
                                onClick = onDismiss,
                                border = BorderStroke(1.dp, UpdateBorder),
                            ) {
                                Text("Later", color = UpdateMuted)
                            }
                        }

                        when (val st = downloadState) {
                            is UpdateDownloadState.Idle, is UpdateDownloadState.Failed -> {
                                Button(
                                    onClick = startDownload,
                                    enabled = release.selectedAsset != null,
                                    colors = ButtonDefaults.buttonColors(
                                        containerColor = Color.White,
                                        contentColor = Color.Black,
                                    ),
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.Download,
                                        contentDescription = null,
                                        modifier = Modifier.size(18.dp),
                                    )
                                    Spacer(Modifier.width(6.dp))
                                    Text(
                                        text = if (st is UpdateDownloadState.Failed) "Retry" else "Update Now",
                                        fontWeight = FontWeight.Bold,
                                    )
                                }
                            }

                            is UpdateDownloadState.Downloading, is UpdateDownloadState.VerifyingChecksum -> {
                                FilledTonalButton(
                                    onClick = {},
                                    enabled = false,
                                ) {
                                    Text("Updating...")
                                }
                            }

                            is UpdateDownloadState.ReadyToInstall -> {
                                if (needsInstallPermission && !UpdateManager.canInstallPackages(context)) {
                                    Button(
                                        onClick = {
                                            UpdateManager.openInstallPermissionSettings(context)
                                            needsInstallPermission = false
                                        },
                                        colors = ButtonDefaults.buttonColors(
                                            containerColor = UpdateWarning,
                                            contentColor = Color.Black,
                                        ),
                                    ) {
                                        Text("Allow Install", fontWeight = FontWeight.Bold)
                                    }
                                } else {
                                    Button(
                                        onClick = {
                                            if (UpdateManager.canInstallPackages(context)) {
                                                UpdateManager.installApk(context, st.apkFile)
                                            } else {
                                                needsInstallPermission = true
                                                UpdateManager.openInstallPermissionSettings(context)
                                            }
                                        },
                                        colors = ButtonDefaults.buttonColors(
                                            containerColor = UpdateSuccess,
                                            contentColor = Color.Black,
                                        ),
                                    ) {
                                        Text("Install APK", fontWeight = FontWeight.Bold)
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

@Composable
private fun UpdateMetaChip(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    tint: Color,
) {
    Surface(
        shape = RoundedCornerShape(10.dp),
        color = UpdateSurfaceElevated,
        border = BorderStroke(1.dp, UpdateBorder),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 5.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = tint,
                modifier = Modifier.size(14.dp),
            )
            Text(
                text = label,
                style = MaterialTheme.typography.labelSmall,
                color = tint,
                fontWeight = FontWeight.SemiBold,
            )
        }
    }
}

@Composable
fun MarkdownChangelogView(markdown: String) {
    val lines = remember(markdown) { markdown.replace("\r\n", "\n").split("\n") }
    var idx = 0
    while (idx < lines.size) {
        val rawLine = lines[idx]
        val trimmed = rawLine.trim()
        if (trimmed.isEmpty()) {
            Spacer(Modifier.height(2.dp))
            idx++
            continue
        }
        if (trimmed.startsWith("```")) {
            val codeLines = mutableListOf<String>()
            idx++
            while (idx < lines.size && !lines[idx].trim().startsWith("```")) {
                codeLines.add(lines[idx])
                idx++
            }
            if (idx < lines.size) idx++
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(10.dp),
                color = UpdateObsidian,
                border = BorderStroke(1.dp, UpdateBorder),
            ) {
                Text(
                    text = codeLines.joinToString("\n"),
                    style = MaterialTheme.typography.bodySmall.copy(
                        fontFamily = FontFamily.Monospace,
                        lineHeight = 18.sp,
                    ),
                    color = UpdateAccent,
                    modifier = Modifier.padding(10.dp),
                )
            }
            continue
        }
        if (trimmed == "---" || trimmed == "***" || trimmed == "___") {
            HorizontalDivider(
                modifier = Modifier.padding(vertical = 4.dp),
                color = UpdateBorder,
            )
            idx++
            continue
        }
        val headingMatch = Regex("^(#{1,4})\\s+(.+)$").find(trimmed)
        if (headingMatch != null) {
            val level = headingMatch.groupValues[1].length
            val text = headingMatch.groupValues[2].trim()
            val style = when (level) {
                1 -> MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.ExtraBold)
                2 -> MaterialTheme.typography.titleSmall.copy(fontWeight = FontWeight.Bold)
                else -> MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Bold)
            }
            Text(
                text = parseInlineMarkdown(text),
                style = style,
                color = Color.White,
                modifier = Modifier.padding(top = if (level <= 2) 6.dp else 3.dp, bottom = 2.dp),
            )
            idx++
            continue
        }
        if (trimmed.startsWith("> ")) {
            val quoteText = trimmed.removePrefix("> ").trim()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 2.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Box(
                    modifier = Modifier
                        .width(3.dp)
                        .height(20.dp)
                        .background(UpdateMuted.copy(alpha = 0.6f), RoundedCornerShape(2.dp)),
                )
                Text(
                    text = parseInlineMarkdown(quoteText),
                    style = MaterialTheme.typography.bodySmall.copy(fontStyle = FontStyle.Italic),
                    color = UpdateMuted,
                    modifier = Modifier.weight(1f),
                )
            }
            idx++
            continue
        }
        val bulletMatch = Regex("^[-*+]\\s+(.+)$").find(trimmed)
        if (bulletMatch != null) {
            val content = bulletMatch.groupValues[1].trim()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 4.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.Top,
            ) {
                Box(
                    modifier = Modifier
                        .padding(top = 7.dp)
                        .size(5.dp)
                        .background(UpdateAccent, CircleShape),
                )
                Text(
                    text = parseInlineMarkdown(content),
                    style = MaterialTheme.typography.bodySmall.copy(lineHeight = 19.sp),
                    color = Color(0xFFD8D8E4),
                    modifier = Modifier.weight(1f),
                )
            }
            idx++
            continue
        }
        val numMatch = Regex("^(\\d+\\.)\\s+(.+)$").find(trimmed)
        if (numMatch != null) {
            val num = numMatch.groupValues[1]
            val content = numMatch.groupValues[2].trim()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 4.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.Top,
            ) {
                Text(
                    text = num,
                    style = MaterialTheme.typography.bodySmall.copy(fontWeight = FontWeight.Bold),
                    color = UpdateAccent,
                )
                Text(
                    text = parseInlineMarkdown(content),
                    style = MaterialTheme.typography.bodySmall.copy(lineHeight = 19.sp),
                    color = Color(0xFFD8D8E4),
                    modifier = Modifier.weight(1f),
                )
            }
            idx++
            continue
        }
        Text(
            text = parseInlineMarkdown(trimmed),
            style = MaterialTheme.typography.bodySmall.copy(lineHeight = 19.sp),
            color = Color(0xFFD8D8E4),
        )
        idx++
    }
}

private fun parseInlineMarkdown(input: String): AnnotatedString {
    return buildAnnotatedString {
        var i = 0
        val n = input.length
        while (i < n) {
            when {
                input.startsWith("**", i) -> {
                    val end = input.indexOf("**", i + 2)
                    if (end != -1) {
                        withStyle(SpanStyle(fontWeight = FontWeight.Bold, color = Color.White)) {
                            append(parseInlineMarkdown(input.substring(i + 2, end)))
                        }
                        i = end + 2
                    } else {
                        append(input[i])
                        i++
                    }
                }
                input.startsWith("__", i) -> {
                    val end = input.indexOf("__", i + 2)
                    if (end != -1) {
                        withStyle(SpanStyle(fontWeight = FontWeight.Bold, color = Color.White)) {
                            append(parseInlineMarkdown(input.substring(i + 2, end)))
                        }
                        i = end + 2
                    } else {
                        append(input[i])
                        i++
                    }
                }
                input.startsWith("~~", i) -> {
                    val end = input.indexOf("~~", i + 2)
                    if (end != -1) {
                        withStyle(SpanStyle(textDecoration = TextDecoration.LineThrough, color = UpdateMuted)) {
                            append(input.substring(i + 2, end))
                        }
                        i = end + 2
                    } else {
                        append(input[i])
                        i++
                    }
                }
                input[i] == '`' -> {
                    val end = input.indexOf('`', i + 1)
                    if (end != -1) {
                        withStyle(
                            SpanStyle(
                                fontFamily = FontFamily.Monospace,
                                background = UpdateObsidian,
                                color = Color(0xFF93C5FD),
                                fontSize = 12.sp,
                            ),
                        ) {
                            append(" ${input.substring(i + 1, end)} ")
                        }
                        i = end + 1
                    } else {
                        append(input[i])
                        i++
                    }
                }
                input[i] == '[' -> {
                    val closeBracket = input.indexOf(']', i + 1)
                    val openParen = if (closeBracket != -1 && closeBracket + 1 < n && input[closeBracket + 1] == '(') {
                        closeBracket + 1
                    } else {
                        -1
                    }
                    val closeParen = if (openParen != -1) input.indexOf(')', openParen + 1) else -1
                    if (closeBracket != -1 && openParen != -1 && closeParen != -1) {
                        val label = input.substring(i + 1, closeBracket)
                        withStyle(
                            SpanStyle(
                                color = Color(0xFF93C5FD),
                                textDecoration = TextDecoration.Underline,
                                fontWeight = FontWeight.Medium,
                            ),
                        ) {
                            append(label)
                        }
                        i = closeParen + 1
                    } else {
                        append(input[i])
                        i++
                    }
                }
                input[i] == '*' && (i + 1 < n && input[i + 1] != ' ') -> {
                    val end = input.indexOf('*', i + 1)
                    if (end != -1) {
                        withStyle(SpanStyle(fontStyle = FontStyle.Italic)) {
                            append(input.substring(i + 1, end))
                        }
                        i = end + 1
                    } else {
                        append(input[i])
                        i++
                    }
                }
                else -> {
                    append(input[i])
                    i++
                }
            }
        }
    }
}

private fun formatBytes(bytes: Long): String {
    if (bytes <= 0L) return "0 B"
    val kb = bytes / 1024.0
    val mb = kb / 1024.0
    return when {
        mb >= 1.0 -> String.format(Locale.US, "%.1f MB", mb)
        kb >= 1.0 -> String.format(Locale.US, "%.0f KB", kb)
        else -> "$bytes B"
    }
}
