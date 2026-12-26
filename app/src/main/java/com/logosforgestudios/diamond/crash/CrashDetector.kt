package com.logosforgestudios.diamond.crash

import android.app.ActivityManager
import android.app.ApplicationExitInfo
import android.content.Context
import android.content.Intent
import android.os.Build
import com.logosforgestudios.diamond.engine.HorizonEngine
import java.io.File
import java.io.PrintWriter
import java.io.StringWriter
import java.nio.charset.StandardCharsets
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale
import java.util.concurrent.TimeUnit
import kotlin.system.exitProcess

data class CrashReportData(
    val id: String,
    val source: String,
    val timestamp: Long,
    val title: String,
    val errorSummary: String,
    val fullReportText: String,
    val reportFile: File,
)

object CrashDetector {
    private const val PREFS_NAME = "diamond_crash_detector"
    private const val KEY_LAST_SEEN_CRASH = "last_seen_crash_id"
    private const val KEY_LAST_EXIT_TS = "last_seen_exit_timestamp"

    private fun activeSessionFile(context: Context): File =
        File(HorizonEngine.baseDir(context), ".game_session_active")

    private fun cleanExitFile(context: Context): File =
        File(HorizonEngine.baseDir(context), ".game_session_clean")

    fun sanitizeReportText(raw: String, maxLines: Int = 320, maxLineLength: Int = 220): String {
        val out = ArrayList<String>(maxLines)
        val sb = StringBuilder()
        for (i in 0 until raw.length) {
            val c = raw[i]
            if (c == '\n') {
                val line = sb.toString().trimEnd()
                if (line.isNotEmpty() || out.lastOrNull()?.isNotEmpty() == true) {
                    out.add(if (line.length > maxLineLength) line.take(maxLineLength) + "..." else line)
                    if (out.size >= maxLines) break
                }
                sb.setLength(0)
            } else if (c == '\t') {
                if (sb.length < maxLineLength) sb.append("  ")
            } else if (c.code in 32..126 || (c.code >= 160 && c != '\uFFFD')) {
                if (sb.length < maxLineLength) sb.append(c)
            }
        }
        if (sb.isNotEmpty() && out.size < maxLines) {
            val line = sb.toString().trimEnd()
            out.add(if (line.length > maxLineLength) line.take(maxLineLength) + "..." else line)
        }
        return out.joinToString("\n")
    }

    private fun extractPrintableTombstoneLines(bytes: ByteArray): String {
        val ascii = StringBuilder(bytes.size)
        for (b in bytes) {
            val v = b.toInt() and 0xFF
            if (v in 32..126) {
                ascii.append(v.toChar())
            } else {
                ascii.append('\n')
            }
        }
        val interesting = ascii.toString()
            .lineSequence()
            .map { it.trim() }
            .filter { token ->
                token.length >= 6 && (
                    token.contains("SIG", ignoreCase = false) ||
                        token.contains("Scudo", ignoreCase = true) ||
                        token.contains("Fatal", ignoreCase = true) ||
                        token.contains("abort", ignoreCase = true) ||
                        token.contains("panic", ignoreCase = true) ||
                        token.contains("Error", ignoreCase = true) ||
                        token.contains("failed", ignoreCase = true) ||
                        token.contains("alloc", ignoreCase = true) ||
                        token.contains("memory", ignoreCase = true) ||
                        token.contains("assert", ignoreCase = true) ||
                        token.contains("FORTIFY", ignoreCase = true) ||
                        token.contains("CHECK", ignoreCase = false) ||
                        token.contains("horizon", ignoreCase = true) ||
                        token.contains("android_main", ignoreCase = true) ||
                        token.contains("wgpu", ignoreCase = true) ||
                        token.contains("vulkan", ignoreCase = true) ||
                        token.contains("mali", ignoreCase = true) ||
                        token.contains(".so")
                    )
            }
            .distinct()
            .take(45)
            .map { if (it.length > 160) it.take(160) + "..." else it }
            .toList()
        return interesting.joinToString("\n")
    }

    fun installUncaughtExceptionHandler(context: Context) {
        val appContext = context.applicationContext
        val prefs = appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        if (!prefs.contains(KEY_LAST_EXIT_TS)) {
            prefs.edit().putLong(KEY_LAST_EXIT_TS, System.currentTimeMillis()).apply()
        }
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, throwable ->
            runCatching {
                val report = saveJavaCrash(appContext, thread, throwable)
                acknowledgeCrash(appContext, report.id)
                launchCrashActivity(appContext, report)
            }
            Thread.sleep(250L)
            previous?.uncaughtException(thread, throwable) ?: exitProcess(10)
        }
    }

    fun launchCrashActivity(context: Context, report: CrashReportData) {
        acknowledgeCrash(context, report.id)
        val intent = Intent(context, CrashReportActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            putExtra(CrashReportActivity.EXTRA_CRASH_ID, report.id)
            putExtra(CrashReportActivity.EXTRA_CRASH_SOURCE, report.source)
            putExtra(CrashReportActivity.EXTRA_CRASH_TITLE, report.title)
            putExtra(CrashReportActivity.EXTRA_CRASH_SUMMARY, report.errorSummary)
            putExtra(CrashReportActivity.EXTRA_CRASH_FILE_PATH, report.reportFile.absolutePath)
        }
        runCatching { context.startActivity(intent) }
    }

    fun markGameSessionStart(context: Context) {
        val now = System.currentTimeMillis()
        runCatching {
            cleanExitFile(context).delete()
            val hDir = java.io.File(context.applicationContext.getExternalFilesDir(null) ?: context.applicationContext.filesDir, "horizon")
            java.io.File(hDir, "crash-kotlin-latest.txt").delete()
            activeSessionFile(context).writeText(now.toString())
        }
    }

    fun markGameSessionCleanExit(context: Context) {
        val now = System.currentTimeMillis()
        runCatching {
            activeSessionFile(context).delete()
            cleanExitFile(context).writeText(now.toString())
        }
    }

    private fun parseLogcatTimestampMs(line: String, year: Int, nowMs: Long): Long? {
        if (line.length < 18) return null
        if (line[2] != '-' || line[5] != ' ' || line[8] != ':' || line[11] != ':' || line[14] != '.') return null
        return runCatching {
            val fmt = SimpleDateFormat("yyyy-MM-dd HH:mm:ss.SSS", Locale.US)
            val parsed = fmt.parse("$year-${line.substring(0, 18)}")?.time ?: return null
            if (parsed > nowMs + 86_400_000L) {
                fmt.parse("${year - 1}-${line.substring(0, 18)}")?.time ?: parsed
            } else {
                parsed
            }
        }.getOrNull()
    }

    fun captureLogcatTail(maxLines: Int = 220, minTimestampMs: Long = 0L): String {
        return runCatching {
            val fetchCount = (maxLines * 4).coerceAtLeast(800)
            val process = ProcessBuilder(
                "logcat",
                "-d",
                "-v",
                "threadtime",
                "-t",
                fetchCount.toString(),
            ).redirectErrorStream(true).start()
            val lines = java.util.Collections.synchronizedList(mutableListOf<String>())
            val nowMs = System.currentTimeMillis()
            val year = Calendar.getInstance().get(Calendar.YEAR)
            val readerThread = Thread {
                runCatching {
                    process.inputStream.bufferedReader(StandardCharsets.UTF_8).useLines { seq ->
                        seq.forEach { line ->
                            val matchesApp = line.contains("com.logosforgestudios.diamond", ignoreCase = true) ||
                                line.contains("horizon", ignoreCase = true) ||
                                line.contains("RustPanic", ignoreCase = true) ||
                                line.contains("DEBUG", ignoreCase = false)
                            if (!matchesApp) return@forEach
                            if (minTimestampMs > 0L) {
                                val lineMs = parseLogcatTimestampMs(line, year, nowMs)
                                if (lineMs != null && lineMs < minTimestampMs - 2_000L) {
                                    return@forEach
                                }
                            }
                            lines.add(if (line.length > 220) line.take(220) + "..." else line)
                        }
                    }
                }
            }
            readerThread.start()
            process.waitFor(350, TimeUnit.MILLISECONDS)
            readerThread.join(200)
            runCatching { process.destroyForcibly() }
            val trimmed = if (lines.size > maxLines) lines.takeLast(maxLines) else lines
            sanitizeReportText(trimmed.joinToString("\n"), maxLines = maxLines).ifBlank { "No matching logcat lines returned." }
        }.getOrElse { "Logcat capture failed: ${it.message}" }
    }

    fun saveJavaCrash(context: Context, thread: Thread, throwable: Throwable): CrashReportData {
        val now = System.currentTimeMillis()
        val stamp = SimpleDateFormat("yyyy-MM-dd_HH-mm-ss", Locale.US).format(Date(now))
        val sw = StringWriter()
        throwable.printStackTrace(PrintWriter(sw))
        val stack = sanitizeReportText(sw.toString(), maxLines = 120)
        val logcat = captureLogcatTail(180)
        val instanceDir = HorizonEngine.instanceDir(context)
        val crashDir = File(instanceDir, "crash-reports").apply { mkdirs() }
        val file = File(crashDir, "crash-launcher-$stamp.txt")
        val summary = "${throwable.javaClass.simpleName}: ${throwable.message ?: "Unhandled exception on ${thread.name}"}"
        val fullText = buildString {
            appendLine("==== DIAMOND LAUNCHER CRASH REPORT ====")
            appendLine("Time: $stamp")
            appendLine("Source: Launcher / JVM (${thread.name})")
            appendLine("Device: ${Build.MANUFACTURER} ${Build.MODEL} (${Build.HARDWARE} / SDK ${Build.VERSION.SDK_INT})")
            appendLine("Summary: $summary")
            appendLine()
            appendLine("---- Stacktrace ----")
            appendLine(stack)
            appendLine()
            appendLine("---- Logcat (Recent Lines) ----")
            appendLine(logcat)
        }
        runCatching { file.writeText(fullText, StandardCharsets.UTF_8) }
        return CrashReportData(
            id = file.name,
            source = "Launcher",
            timestamp = now,
            title = "Launcher Crash Detected",
            errorSummary = summary,
            fullReportText = fullText,
            reportFile = file,
        )
    }

    private fun inspectHistoricalExitReason(
        context: Context,
        sessionStartMs: Long,
        hasNativeCrashEvidence: Boolean = false,
    ): Pair<String, String>? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R || sessionStartMs <= 0L) return null
        return runCatching {
            val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return null
            val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            val lastSeenExitTs = prefs.getLong(KEY_LAST_EXIT_TS, 0L)
            val exits = am.getHistoricalProcessExitReasons(context.packageName, 0, 8)
            val candidate = exits.firstOrNull { info ->
                val isSigKill = info.reason == ApplicationExitInfo.REASON_SIGNALED && info.status == 9
                val isLowMem = info.reason == ApplicationExitInfo.REASON_LOW_MEMORY
                val isActionable = info.reason == ApplicationExitInfo.REASON_CRASH ||
                    info.reason == ApplicationExitInfo.REASON_CRASH_NATIVE ||
                    info.reason == ApplicationExitInfo.REASON_ANR ||
                    (info.reason == ApplicationExitInfo.REASON_SIGNALED && (!isSigKill || hasNativeCrashEvidence)) ||
                    (isLowMem && hasNativeCrashEvidence) ||
                    (info.reason == ApplicationExitInfo.REASON_OTHER && info.status != 0)
                info.processName.endsWith(":game") &&
                    info.timestamp > lastSeenExitTs &&
                    info.timestamp >= (sessionStartMs - 5_000L) &&
                    isActionable
            } ?: return null

            prefs.edit().putLong(KEY_LAST_EXIT_TS, candidate.timestamp).apply()
            val reasonLabel = when (candidate.reason) {
                ApplicationExitInfo.REASON_CRASH_NATIVE -> "REASON_CRASH_NATIVE (Signal ${candidate.status})"
                ApplicationExitInfo.REASON_CRASH -> "REASON_CRASH (Kotlin/ART Exception)"
                ApplicationExitInfo.REASON_ANR -> "REASON_ANR (Not Responding)"
                ApplicationExitInfo.REASON_LOW_MEMORY -> "REASON_LOW_MEMORY (Killed by Low Memory Killer)"
                ApplicationExitInfo.REASON_SIGNALED -> "REASON_SIGNALED (Signal ${candidate.status})"
                else -> "Reason ${candidate.reason} (Status ${candidate.status})"
            }
            val traceSnippet = runCatching {
                candidate.traceInputStream?.use { input ->
                    val buf = ByteArray(65536)
                    var total = 0
                    while (total < buf.size) {
                        val n = input.read(buf, total, buf.size - total)
                        if (n <= 0) break
                        total += n
                    }
                    if (total > 0) extractPrintableTombstoneLines(buf.copyOf(total)) else ""
                }.orEmpty()
            }.getOrDefault("")
            val scudoOrSig = traceSnippet.lines().firstOrNull {
                it.contains("Scudo ERROR") || it.contains("Fatal signal") || it.contains("panicked at")
            }
            val summary = buildString {
                append(reasonLabel)
                if (!candidate.description.isNullOrBlank()) {
                    append(" — ${candidate.description}")
                }
                if (!scudoOrSig.isNullOrBlank()) {
                    append(" • $scudoOrSig")
                }
            }
            val detail = buildString {
                appendLine("Process: ${candidate.processName} (PID ${candidate.pid})")
                appendLine("Exit Reason: $reasonLabel")
                appendLine("Description: ${candidate.description ?: "none"}")
                appendLine("PSS: ${candidate.pss / 1024} MiB • RSS: ${candidate.rss / 1024} MiB")
                if (traceSnippet.isNotBlank()) {
                    appendLine()
                    appendLine("---- Extracted Tombstone Symbols & Signals ----")
                    appendLine(traceSnippet)
                }
            }
            summary to detail
        }.getOrNull()
    }

    fun checkForNewCrash(context: Context): CrashReportData? {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
        val gameRunning = am?.runningAppProcesses?.any { proc ->
            proc.processName == "com.logosforgestudios.diamond:game" ||
                proc.processName == "${context.packageName}:game"
        } == true
        if (gameRunning) {
            return null
        }

        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val lastSeenId = prefs.getString(KEY_LAST_SEEN_CRASH, null)

        val activeFile = activeSessionFile(context)
        val cleanFile = cleanExitFile(context)
        val sessionWasActive = activeFile.isFile
        val sessionStartMs = if (sessionWasActive) {
            runCatching { activeFile.readText().trim().toLong() }.getOrDefault(0L)
        } else {
            0L
        }
        val cleanExitMs = if (cleanFile.isFile) {
            runCatching { cleanFile.readText().trim().toLong() }.getOrNull() ?: (cleanFile.lastModified() + 2000L)
        } else {
            0L
        }
        val wasCleanExit = cleanFile.isFile && (!sessionWasActive || cleanExitMs >= sessionStartMs)

        if (!sessionWasActive || wasCleanExit || sessionStartMs <= 0L) {
            return null
        }

        val instanceDir = HorizonEngine.instanceDir(context)
        val crashDir = File(instanceDir, "crash-reports").apply { mkdirs() }
        val latestLogFile = File(instanceDir, "logs/latest.log")
        val summaryFile = File(crashDir, "last_crash_summary.txt")

        val newestReport = crashDir.listFiles { f ->
            f.isFile && f.name.endsWith(".txt") &&
                f.name != "last_crash_summary.txt" &&
                !f.name.startsWith("diagnostic-log-")
        }?.maxByOrNull { it.lastModified() }

        if (newestReport != null && newestReport.name != lastSeenId && newestReport.lastModified() >= sessionStartMs - 5_000L) {
            val rawReport = sanitizeReportText(
                runCatching { newestReport.readText(StandardCharsets.UTF_8) }.getOrDefault(""),
                maxLines = 220,
            )
            val summaryText = if (summaryFile.isFile && summaryFile.lastModified() >= sessionStartMs - 5_000L) {
                sanitizeReportText(runCatching { summaryFile.readText(StandardCharsets.UTF_8).trim() }.getOrDefault(""), maxLines = 6)
            } else {
                extractSummaryFromReport(rawReport)
            }
            val latestLog = if (latestLogFile.isFile) {
                sanitizeReportText(
                    runCatching { latestLogFile.readLines(StandardCharsets.UTF_8).takeLast(120).joinToString("\n") }.getOrDefault(""),
                    maxLines = 120,
                )
            } else ""
            val activeVersion = runCatching { HorizonEngine(context.applicationContext).selectedGameVersion().versionName }.getOrDefault("26.4.1")
            val logcat = captureLogcatTail(180)
            val combined = buildString {
                appendLine("==== DIAMOND LAUNCHER & HORIZON $activeVersion CRASH REPORT ====")
                appendLine("Report File: ${newestReport.absolutePath}")
                appendLine("Device: ${Build.MANUFACTURER} ${Build.MODEL} (${Build.HARDWARE} / SDK ${Build.VERSION.SDK_INT})")
                appendLine()
                if (summaryText.isNotBlank()) {
                    appendLine("---- Error Summary ----")
                    appendLine(summaryText)
                    appendLine()
                }
                appendLine("---- Crash Report ----")
                appendLine(rawReport)
                if (latestLog.isNotBlank()) {
                    appendLine()
                    appendLine("---- logs/latest.log (Tail) ----")
                    appendLine(latestLog)
                }
                appendLine()
                appendLine("---- Logcat (Tail) ----")
                appendLine(logcat)
            }
            runCatching { newestReport.writeText(combined, StandardCharsets.UTF_8) }
            acknowledgeCrash(context, newestReport.name)
            return CrashReportData(
                id = newestReport.name,
                source = if (newestReport.name.contains("launcher")) "Launcher" else "Minecraft $activeVersion (Horizon Native)",
                timestamp = newestReport.lastModified(),
                title = if (newestReport.name.contains("launcher")) "Launcher Crash Detected" else "Minecraft $activeVersion Crash Detected",
                errorSummary = summaryText.ifBlank { extractSummaryFromReport(rawReport) },
                fullReportText = combined,
                reportFile = newestReport,
            )
        }

        val latestLog = if (latestLogFile.isFile && latestLogFile.lastModified() >= sessionStartMs - 5_000L) {
            sanitizeReportText(
                runCatching { latestLogFile.readLines(StandardCharsets.UTF_8).takeLast(140).joinToString("\n") }.getOrDefault(""),
                maxLines = 140,
            )
        } else ""
        val summaryFromFile = if (summaryFile.isFile && summaryFile.lastModified() >= sessionStartMs - 5_000L) {
            sanitizeReportText(runCatching { summaryFile.readText(StandardCharsets.UTF_8).trim() }.getOrDefault(""), maxLines = 8)
        } else ""
        val exitInfoPair = inspectHistoricalExitReason(context, sessionStartMs, summaryFromFile.isNotBlank())
        val logcat = captureLogcatTail(200, minTimestampMs = sessionStartMs)
        val hasFatalEvidence = exitInfoPair != null ||
            summaryFromFile.isNotBlank() ||
            latestLog.contains("[FATAL]") ||
            latestLog.contains("panicked at", ignoreCase = true) ||
            logcat.contains("Fatal signal") ||
            logcat.contains("RustPanic")

        if (hasFatalEvidence) {
            val stamp = SimpleDateFormat("yyyy-MM-dd_HH-mm-ss", Locale.US).format(Date())
            val autoFile = File(crashDir, "crash-native-$stamp.txt")
            val detectedError = when {
                summaryFromFile.isNotBlank() -> summaryFromFile
                exitInfoPair != null -> exitInfoPair.first
                latestLog.lines().lastOrNull { it.contains("ERROR") || it.contains("panic", ignoreCase = true) } != null ->
                    latestLog.lines().last { it.contains("ERROR") || it.contains("panic", ignoreCase = true) }
                logcat.lines().lastOrNull { it.contains("Fatal signal") || it.contains("wgpu") || it.contains("Horizon:") } != null ->
                    logcat.lines().last { it.contains("Fatal signal") || it.contains("wgpu") || it.contains("Horizon:") }
                else -> "Native game process closed unexpectedly during session."
            }
            val activeVersion = runCatching { HorizonEngine(context.applicationContext).selectedGameVersion().versionName }.getOrDefault("26.4.1")
            val combined = buildString {
                appendLine("==== HORIZON $activeVersion NATIVE CRASH & LOGCAT REPORT ====")
                appendLine("Time: $stamp")
                appendLine("Device: ${Build.MANUFACTURER} ${Build.MODEL} (${Build.HARDWARE} / SDK ${Build.VERSION.SDK_INT})")
                appendLine()
                val kotlinTraceFile = java.io.File(
                    java.io.File(context.applicationContext.getExternalFilesDir(null) ?: context.applicationContext.filesDir, "horizon"),
                    "crash-kotlin-latest.txt",
                )
                val kotlinTrace = runCatching {
                    if (kotlinTraceFile.isFile) {
                        val txt = kotlinTraceFile.readText(Charsets.UTF_8).trim()
                        kotlinTraceFile.delete()
                        txt
                    } else ""
                }.getOrDefault("")
                val headlineError = if (kotlinTrace.isNotBlank()) {
                    kotlinTrace.lineSequence().drop(1).firstOrNull { it.isNotBlank() } ?: detectedError
                } else {
                    detectedError
                }
                appendLine("---- Detected Error ----")
                appendLine(headlineError)
                if (kotlinTrace.isNotBlank()) {
                    appendLine()
                    appendLine("---- Kotlin/ART Stack Trace ----")
                    appendLine(kotlinTrace)
                }
                if (exitInfoPair != null) {
                    appendLine()
                    appendLine("---- Android ApplicationExitInfo ----")
                    appendLine(exitInfoPair.second)
                }
                if (latestLog.isNotBlank()) {
                    appendLine()
                    appendLine("---- logs/latest.log ----")
                    appendLine(latestLog)
                }
                appendLine()
                appendLine("---- Logcat Output ----")
                appendLine(logcat)
            }
            runCatching { autoFile.writeText(combined, StandardCharsets.UTF_8) }
            acknowledgeCrash(context, autoFile.name)
            return CrashReportData(
                id = autoFile.name,
                source = "Minecraft $activeVersion (Horizon Native)",
                timestamp = autoFile.lastModified(),
                title = "Minecraft $activeVersion Crash Detected",
                errorSummary = detectedError,
                fullReportText = combined,
                reportFile = autoFile,
            )
        }
        return null
    }

    fun acknowledgeCrash(context: Context, crashId: String) {
        runCatching { activeSessionFile(context).delete() }
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_LAST_SEEN_CRASH, crashId)
            .putLong(KEY_LAST_EXIT_TS, System.currentTimeMillis())
            .apply()
    }

    fun loadLatestLogAndLogcat(context: Context): CrashReportData {
        val instanceDir = HorizonEngine.instanceDir(context)
        val crashDir = File(instanceDir, "crash-reports").apply { mkdirs() }
        val latestLogFile = File(instanceDir, "logs/latest.log")
        val latestLog = if (latestLogFile.isFile) {
            sanitizeReportText(
                runCatching { latestLogFile.readLines(StandardCharsets.UTF_8).takeLast(200).joinToString("\n") }.getOrDefault("latest.log is empty."),
                maxLines = 200,
            )
        } else "No logs/latest.log generated yet."
        val logcat = captureLogcatTail(220)
        val stamp = SimpleDateFormat("yyyy-MM-dd_HH-mm-ss", Locale.US).format(Date())
        val exportFile = File(crashDir, "diagnostic-log-$stamp.txt")
        val full = buildString {
            appendLine("==== DIAMOND LAUNCHER DIAGNOSTIC & LOGCAT DUMP ====")
            appendLine("Time: $stamp")
            appendLine("Device: ${Build.MANUFACTURER} ${Build.MODEL} (${Build.HARDWARE} / SDK ${Build.VERSION.SDK_INT})")
            appendLine()
            appendLine("---- logs/latest.log ----")
            appendLine(latestLog)
            appendLine()
            appendLine("---- Logcat (Recent Lines) ----")
            appendLine(logcat)
        }
        runCatching { exportFile.writeText(full, StandardCharsets.UTF_8) }
        val errLine = latestLog.lines().lastOrNull {
            it.contains("[ERROR]") || it.contains("[FATAL]") || it.contains("panicked at", ignoreCase = true)
        } ?: "No crash detected — diagnostic log snapshot."
        return CrashReportData(
            id = exportFile.name,
            source = "Diagnostics & Logcat",
            timestamp = System.currentTimeMillis(),
            title = "Crash & Logcat Inspector",
            errorSummary = errLine,
            fullReportText = full,
            reportFile = exportFile,
        )
    }

    private fun extractSummaryFromReport(raw: String): String {
        val lines = raw.lines()
        val desc = lines.firstOrNull { it.trim().startsWith("Description:") }?.substringAfter("Description:")?.trim()
        val err = lines.firstOrNull {
            it.contains("panicked at") || it.contains("Error:") || it.contains("Exception") || it.contains("Horizon:") || it.contains("Scudo")
        }?.trim()
        return listOfNotNull(desc, err).joinToString(" - ").ifBlank {
            lines.firstOrNull { it.isNotBlank() && !it.startsWith("---") && !it.startsWith("===") }
                ?: "Unexpected process termination"
        }
    }
}
