package com.logosforgestudios.diamond.crash

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.BugReport
import androidx.compose.material.icons.rounded.ContentCopy
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.IosShare
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedIconButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color as ComposeColor
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.logosforgestudios.diamond.MainActivity
import com.logosforgestudios.diamond.ui.theme.DiamondLauncherTheme
import com.logosforgestudios.diamond.ui.theme.DiamondSansFontFamily
import com.logosforgestudios.diamond.ui.theme.GothicAmethyst
import com.logosforgestudios.diamond.ui.theme.GothicAmethystGlow
import com.logosforgestudios.diamond.ui.theme.GothicBorder
import com.logosforgestudios.diamond.ui.theme.GothicBorderHighlight
import com.logosforgestudios.diamond.ui.theme.GothicCrimson
import com.logosforgestudios.diamond.ui.theme.GothicCursiveBrandTitle
import com.logosforgestudios.diamond.ui.theme.GothicDimSilver
import com.logosforgestudios.diamond.ui.theme.GothicMutedSilver
import com.logosforgestudios.diamond.ui.theme.GothicObsidian
import com.logosforgestudios.diamond.ui.theme.GothicPitchBlack
import com.logosforgestudios.diamond.ui.theme.GothicSilver
import com.logosforgestudios.diamond.ui.theme.GothicSurface
import com.logosforgestudios.diamond.ui.theme.GothicSurfaceElevated
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.nio.charset.StandardCharsets

private val GothPitchBlack = ComposeColor(0xFF050508)
private val GothObsidian = ComposeColor(0xFF0B0B0F)
private val GothCharcoal = ComposeColor(0xFF131318)
private val GothCharcoalElevated = ComposeColor(0xFF1B1B22)
private val GothBorder = ComposeColor(0xFF2A2A32)
private val GothBorderHighlight = ComposeColor(0xFF484854)
private val GothWhite = ComposeColor(0xFFFFFFFF)
private val GothSoftWhite = ComposeColor(0xFFE6E6EC)
private val GothMutedGray = ComposeColor(0xFFA0A0AC)
private val GothMutedError = ComposeColor(0xFFE0B4B4)

class CrashReportActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.decorView.setBackgroundColor(0xFF050508.toInt())
        val darkBarStyle = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(
            statusBarStyle = darkBarStyle,
            navigationBarStyle = darkBarStyle,
        )

        val crashId = intent?.getStringExtra(EXTRA_CRASH_ID) ?: "crash-report.txt"
        val crashSource = intent?.getStringExtra(EXTRA_CRASH_SOURCE) ?: "Horizon / Launcher"
        val crashTitle = intent?.getStringExtra(EXTRA_CRASH_TITLE) ?: "Crash & Error Inspector"
        val crashSummary = intent?.getStringExtra(EXTRA_CRASH_SUMMARY) ?: "Unexpected exit detected."
        val crashFilePath = intent?.getStringExtra(EXTRA_CRASH_FILE_PATH).orEmpty()

        CrashDetector.acknowledgeCrash(this, crashId)

        setContent {
            DiamondLauncherTheme(
                darkTheme = true,
                dynamicColor = false,
                amoledDark = true,
            ) {
                CrashReportScreen(
                    crashId = crashId,
                    source = crashSource,
                    title = crashTitle,
                    summary = crashSummary,
                    filePath = crashFilePath,
                    onBackToLauncher = {
                        val homeIntent = Intent(this, MainActivity::class.java).apply {
                            addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
                        }
                        startActivity(homeIntent)
                        finish()
                    },
                )
            }
        }
    }

    companion object {
        const val EXTRA_CRASH_ID = "extra_crash_id"
        const val EXTRA_CRASH_SOURCE = "extra_crash_source"
        const val EXTRA_CRASH_TITLE = "extra_crash_title"
        const val EXTRA_CRASH_SUMMARY = "extra_crash_summary"
        const val EXTRA_CRASH_FILE_PATH = "extra_crash_file_path"
    }
}

@Composable
private fun CrashReportScreen(
    crashId: String,
    source: String,
    title: String,
    summary: String,
    filePath: String,
    onBackToLauncher: () -> Unit,
) {
    val context = androidx.compose.ui.platform.LocalContext.current
    val isActualCrash = source != "Diagnostics & Logcat"
    var fullText by remember { mutableStateOf("Loading diagnostic report...") }
    var allLines by remember { mutableStateOf<List<String>>(emptyList()) }
    var selectedFilter by remember { mutableIntStateOf(0) }
    var copiedFeedback by remember { mutableStateOf(false) }

    LaunchedEffect(filePath) {
        val loaded = withContext(Dispatchers.IO) {
            val file = File(filePath)
            if (file.isFile) {
                CrashDetector.sanitizeReportText(
                    runCatching { file.readText(StandardCharsets.UTF_8) }.getOrDefault(summary),
                    maxLines = 400,
                )
            } else {
                summary
            }
        }
        fullText = loaded
        allLines = loaded.lines()
    }

    val filteredLines = remember(allLines, selectedFilter) {
        when (selectedFilter) {
            1 -> allLines.filter { line ->
                line.contains("ERROR", ignoreCase = true) ||
                    line.contains("Fatal", ignoreCase = true) ||
                    line.contains("SIG", ignoreCase = false) ||
                    line.contains("Scudo", ignoreCase = true) ||
                    line.contains("panic", ignoreCase = true) ||
                    line.contains("Exception", ignoreCase = true) ||
                    line.contains("Reason", ignoreCase = true)
            }.ifEmpty { allLines.take(40) }
            2 -> allLines.filter { line ->
                line.contains("Horizon", ignoreCase = true) ||
                    line.contains("wgpu", ignoreCase = true) ||
                    line.contains("minecraft", ignoreCase = true) ||
                    line.contains("android_main", ignoreCase = true)
            }.ifEmpty { allLines }
            else -> allLines
        }
    }

    val exportDocumentLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("text/plain"),
    ) { uri ->
        if (uri != null) {
            runCatching {
                context.contentResolver.openOutputStream(uri)?.use { out ->
                    out.write(fullText.toByteArray(StandardCharsets.UTF_8))
                }
            }
        }
    }

    val chipColors = FilterChipDefaults.filterChipColors(
        containerColor = GothCharcoal,
        labelColor = GothMutedGray,
        selectedContainerColor = GothWhite,
        selectedLabelColor = GothPitchBlack,
    )
    val unselectedChipBorder = FilterChipDefaults.filterChipBorder(
        enabled = true,
        selected = false,
        borderColor = GothBorder,
        selectedBorderColor = GothWhite,
        borderWidth = 1.dp,
        selectedBorderWidth = 1.dp,
    )

    Surface(
        modifier = Modifier.fillMaxSize(),
        color = GothPitchBlack,
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .windowInsetsPadding(WindowInsets.systemBars)
                .padding(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(20.dp),
                color = GothObsidian,
                border = BorderStroke(1.dp, if (isActualCrash) GothBorderHighlight else GothBorder),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 14.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    OutlinedIconButton(
                        onClick = onBackToLauncher,
                        shape = CircleShape,
                        border = BorderStroke(1.dp, GothBorder),
                        colors = IconButtonDefaults.outlinedIconButtonColors(
                            containerColor = GothCharcoal,
                            contentColor = GothWhite,
                        ),
                    ) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                            contentDescription = "Back",
                        )
                    }
                    Spacer(modifier = Modifier.width(12.dp))
                    Surface(
                        modifier = Modifier.size(42.dp),
                        shape = RoundedCornerShape(14.dp),
                        color = GothCharcoalElevated,
                        border = BorderStroke(
                            1.dp,
                            if (isActualCrash) GothBorderHighlight else GothBorder,
                        ),
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                imageVector = Icons.Rounded.BugReport,
                                contentDescription = null,
                                tint = if (isActualCrash) GothMutedError else GothWhite,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                    }
                    Spacer(modifier = Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        GothicCursiveBrandTitle(
                            text = title,
                            fontSize = 22.sp,
                            color = GothWhite,
                        )
                        Text(
                            text = "$source • $crashId • API 1.0.1.00",
                            fontFamily = DiamondSansFontFamily,
                            style = MaterialTheme.typography.labelSmall,
                            color = GothMutedGray,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }

            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(18.dp),
                color = if (isActualCrash) GothCharcoalElevated else GothCharcoal,
                border = BorderStroke(
                    1.dp,
                    if (isActualCrash) GothBorderHighlight else GothBorder,
                ),
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Text(
                        text = if (isActualCrash) {
                            "DETECTED CRASH / EXIT SUMMARY"
                        } else {
                            "DIAGNOSTIC LOG SUMMARY (NO CRASH DETECTED)"
                        },
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 0.8.sp,
                        ),
                        color = if (isActualCrash) GothMutedError else GothMutedGray,
                    )
                    Spacer(modifier = Modifier.height(6.dp))
                    Text(
                        text = summary,
                        fontFamily = DiamondSansFontFamily,
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.SemiBold),
                        color = GothWhite,
                    )
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                FilterChip(
                    selected = selectedFilter == 0,
                    onClick = { selectedFilter = 0 },
                    shape = CircleShape,
                    colors = chipColors,
                    border = if (selectedFilter == 0) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                    label = {
                        Text(
                            text = "All Lines (${allLines.size})",
                            fontFamily = DiamondSansFontFamily,
                        )
                    },
                )
                FilterChip(
                    selected = selectedFilter == 1,
                    onClick = { selectedFilter = 1 },
                    shape = CircleShape,
                    colors = chipColors,
                    border = if (selectedFilter == 1) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                    label = {
                        Text(
                            text = "Fatal & Errors",
                            fontFamily = DiamondSansFontFamily,
                        )
                    },
                )
                FilterChip(
                    selected = selectedFilter == 2,
                    onClick = { selectedFilter = 2 },
                    shape = CircleShape,
                    colors = chipColors,
                    border = if (selectedFilter == 2) BorderStroke(1.dp, GothWhite) else unselectedChipBorder,
                    label = {
                        Text(
                            text = "Engine & Native",
                            fontFamily = DiamondSansFontFamily,
                        )
                    },
                )
            }

            Surface(
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                shape = RoundedCornerShape(18.dp),
                color = GothObsidian,
                border = BorderStroke(1.dp, GothBorder),
            ) {
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(14.dp),
                    verticalArrangement = Arrangement.spacedBy(3.dp),
                ) {
                    itemsIndexed(filteredLines) { idx, line ->
                        val isErrorLine = line.contains("ERROR", ignoreCase = true) ||
                            line.contains("Fatal", ignoreCase = true) ||
                            line.contains("SIG", ignoreCase = false) ||
                            line.contains("Scudo", ignoreCase = true) ||
                            line.contains("panic", ignoreCase = true)
                        Text(
                            text = "${(idx + 1).toString().padStart(3, ' ')}  $line",
                            fontFamily = FontFamily.Monospace,
                            fontSize = 11.sp,
                            lineHeight = 15.sp,
                            fontWeight = if (isErrorLine) FontWeight.SemiBold else FontWeight.Normal,
                            color = if (isErrorLine) GothMutedError else GothSoftWhite.copy(alpha = 0.88f),
                        )
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                OutlinedButton(
                    onClick = {
                        val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                        cm?.setPrimaryClip(ClipData.newPlainText("Diamond Crash Report", fullText))
                        copiedFeedback = true
                    },
                    modifier = Modifier.weight(1f),
                    shape = CircleShape,
                    border = BorderStroke(1.dp, GothBorderHighlight),
                    colors = ButtonDefaults.outlinedButtonColors(
                        containerColor = GothCharcoal,
                        contentColor = GothWhite,
                    ),
                ) {
                    Icon(Icons.Rounded.ContentCopy, contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = if (copiedFeedback) "Copied" else "Copy Log",
                        fontFamily = DiamondSansFontFamily,
                        fontWeight = FontWeight.SemiBold,
                    )
                }

                Button(
                    onClick = { exportDocumentLauncher.launch(crashId) },
                    modifier = Modifier.weight(1.3f),
                    shape = CircleShape,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = GothWhite,
                        contentColor = GothPitchBlack,
                    ),
                ) {
                    Icon(Icons.Rounded.IosShare, contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = "Export .txt (SAF)",
                        fontFamily = DiamondSansFontFamily,
                        fontWeight = FontWeight.Bold,
                    )
                }

                OutlinedIconButton(
                    onClick = onBackToLauncher,
                    modifier = Modifier.size(46.dp),
                    shape = CircleShape,
                    border = BorderStroke(1.dp, GothBorder),
                    colors = IconButtonDefaults.outlinedIconButtonColors(
                        containerColor = GothCharcoalElevated,
                        contentColor = GothWhite,
                    ),
                ) {
                    Icon(Icons.Rounded.Home, contentDescription = "Home")
                }
            }
        }
    }
}
