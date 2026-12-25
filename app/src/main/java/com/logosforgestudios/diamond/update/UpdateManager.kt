package com.logosforgestudios.diamond.update

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.Locale

data class ReleaseApkAsset(
    val name: String,
    val downloadUrl: String,
    val sizeBytes: Long,
    val matchedAbi: String,
)

data class UpdateReleaseInfo(
    val tagName: String,
    val versionName: String,
    val releaseTitle: String,
    val changelogMarkdown: String,
    val publishedAt: String,
    val htmlUrl: String,
    val currentVersion: String,
    val isUpdateAvailable: Boolean,
    val selectedAsset: ReleaseApkAsset?,
    val expectedSha256: String?,
    val checksumAssetName: String?,
    val devicePrimaryAbi: String,
)

sealed class UpdateCheckResult {
    data class UpdateAvailable(val release: UpdateReleaseInfo) : UpdateCheckResult()
    data class UpToDate(val currentVersion: String, val latestVersion: String) : UpdateCheckResult()
    data class Error(val message: String) : UpdateCheckResult()
}

sealed class UpdateDownloadState {
    data object Idle : UpdateDownloadState()
    data class Downloading(
        val bytesDownloaded: Long,
        val totalBytes: Long,
        val progress: Float,
    ) : UpdateDownloadState()
    data object VerifyingChecksum : UpdateDownloadState()
    data class ReadyToInstall(
        val apkFile: File,
        val sha256Verified: Boolean,
        val computedSha256: String,
    ) : UpdateDownloadState()
    data class Failed(val message: String) : UpdateDownloadState()
}

object UpdateManager {
    const val GITHUB_OWNER = "LogosForgeStudios"
    const val GITHUB_REPO = "Diamond-Launcher"
    const val GITHUB_API_TOKEN = ""

    private const val CONNECT_TIMEOUT_MS = 15000
    private const val READ_TIMEOUT_MS = 30000
    private val SHA256_HEX_REGEX = Regex("\\b([a-fA-F0-9]{64})\\b")

    fun getCurrentVersionName(context: Context): String {
        return runCatching {
            val info = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                context.packageManager.getPackageInfo(
                    context.packageName,
                    android.content.pm.PackageManager.PackageInfoFlags.of(0),
                )
            } else {
                @Suppress("DEPRECATION")
                context.packageManager.getPackageInfo(context.packageName, 0)
            }
            info.versionName?.trim().orEmpty().ifBlank { "1.0.0" }
        }.getOrDefault("1.0.0")
    }

    fun getSupportedAbis(): List<String> {
        val abis = Build.SUPPORTED_ABIS?.toList().orEmpty().filter { it.isNotBlank() }
        return if (abis.isNotEmpty()) abis else listOf("arm64-v8a")
    }

    suspend fun checkForUpdates(context: Context): UpdateCheckResult = withContext(Dispatchers.IO) {
        val currentVersion = getCurrentVersionName(context)
        val endpoint = "https://api.github.com/repos/$GITHUB_OWNER/$GITHUB_REPO/releases/latest"
        try {
            val conn = openGitHubConnection(endpoint, acceptHeader = "application/vnd.github+json")
            val code = conn.responseCode
            val stream = if (code in 200..299) conn.inputStream else conn.errorStream
            val bodyText = stream?.bufferedReader()?.use { it.readText() }.orEmpty()
            conn.disconnect()

            if (code == 404) {
                return@withContext UpdateCheckResult.Error(
                    "No published GitHub release found yet for $GITHUB_OWNER/$GITHUB_REPO (or repository is private).",
                )
            }
            if (code !in 200..299) {
                return@withContext UpdateCheckResult.Error("GitHub API returned HTTP $code.")
            }

            val root = JSONObject(bodyText)
            val tagName = root.optString("tag_name", "").trim()
            val versionName = normalizeVersionString(tagName.ifBlank { root.optString("name", "") })
            val releaseTitle = root.optString("name", "").trim().ifBlank {
                if (tagName.isNotBlank()) "Diamond Launcher $tagName" else "Diamond Launcher Update"
            }
            val changelog = root.optString("body", "").trim()
            val publishedAt = root.optString("published_at", "").trim()
            val htmlUrl = root.optString("html_url", "").trim()
            val assetsArr = root.optJSONArray("assets") ?: JSONArray()

            val supportedAbis = getSupportedAbis()
            val selectedAsset = selectBestApkAsset(assetsArr, supportedAbis)
            val checksumMatch = if (selectedAsset != null) {
                resolveExpectedSha256(assetsArr, selectedAsset.name, changelog)
            } else {
                null to null
            }

            val hasNewer = isRemoteVersionNewer(currentVersion, versionName)
            val releaseInfo = UpdateReleaseInfo(
                tagName = tagName.ifBlank { "v$versionName" },
                versionName = versionName,
                releaseTitle = releaseTitle,
                changelogMarkdown = changelog,
                publishedAt = publishedAt,
                htmlUrl = htmlUrl,
                currentVersion = currentVersion,
                isUpdateAvailable = hasNewer,
                selectedAsset = selectedAsset,
                expectedSha256 = checksumMatch.first,
                checksumAssetName = checksumMatch.second,
                devicePrimaryAbi = supportedAbis.firstOrNull() ?: "universal",
            )

            if (hasNewer) {
                UpdateCheckResult.UpdateAvailable(releaseInfo)
            } else {
                UpdateCheckResult.UpToDate(
                    currentVersion = currentVersion,
                    latestVersion = versionName.ifBlank { currentVersion },
                )
            }
        } catch (e: Exception) {
            UpdateCheckResult.Error(e.message ?: "Failed to check for updates.")
        }
    }

    private const val RELEASE_NOTES_PREFS = "diamond_release_notes_cache"

    suspend fun fetchReleaseForCurrentVersion(
        context: Context,
        forceRefresh: Boolean = false,
    ): Result<UpdateReleaseInfo> = withContext(Dispatchers.IO) {
        val currentVersion = getCurrentVersionName(context)
        val normalizedCurrent = normalizeVersionString(currentVersion)
        val prefs = context.getSharedPreferences(RELEASE_NOTES_PREFS, Context.MODE_PRIVATE)
        if (!forceRefresh && prefs.getString("cached_version", null) == normalizedCurrent) {
            val cachedBody = prefs.getString("cached_body", null)
            if (!cachedBody.isNullOrBlank()) {
                return@withContext Result.success(
                    UpdateReleaseInfo(
                        tagName = prefs.getString("cached_tag", "v$normalizedCurrent").orEmpty(),
                        versionName = normalizedCurrent,
                        releaseTitle = prefs.getString("cached_title", "Diamond Launcher v$normalizedCurrent").orEmpty(),
                        changelogMarkdown = cachedBody,
                        publishedAt = prefs.getString("cached_published_at", "").orEmpty(),
                        htmlUrl = prefs.getString("cached_html_url", "").orEmpty(),
                        currentVersion = currentVersion,
                        isUpdateAvailable = false,
                        selectedAsset = null,
                        expectedSha256 = null,
                        checksumAssetName = null,
                        devicePrimaryAbi = getSupportedAbis().firstOrNull() ?: "universal",
                    ),
                )
            }
        }
        val candidates = listOf(
            "https://api.github.com/repos/$GITHUB_OWNER/$GITHUB_REPO/releases/tags/v$normalizedCurrent",
            "https://api.github.com/repos/$GITHUB_OWNER/$GITHUB_REPO/releases/tags/$normalizedCurrent",
            "https://api.github.com/repos/$GITHUB_OWNER/$GITHUB_REPO/releases/latest",
        )
        var lastError = "Could not load release notes from GitHub."
        for (endpoint in candidates) {
            try {
                val conn = openGitHubConnection(endpoint, acceptHeader = "application/vnd.github+json")
                val code = conn.responseCode
                val stream = if (code in 200..299) conn.inputStream else conn.errorStream
                val bodyText = stream?.bufferedReader()?.use { it.readText() }.orEmpty()
                conn.disconnect()
                if (code == 404) {
                    lastError = "Release v$normalizedCurrent is not published on GitHub yet."
                    continue
                }
                if (code !in 200..299) {
                    lastError = "GitHub API returned HTTP $code."
                    continue
                }
                val root = JSONObject(bodyText)
                val tagName = root.optString("tag_name", "").trim().ifBlank { "v$normalizedCurrent" }
                val versionName = normalizeVersionString(tagName).ifBlank { normalizedCurrent }
                val releaseTitle = root.optString("name", "").trim().ifBlank { "Diamond Launcher $tagName" }
                val changelog = root.optString("body", "").trim()
                val publishedAt = root.optString("published_at", "").trim()
                val htmlUrl = root.optString("html_url", "").trim()
                val info = UpdateReleaseInfo(
                    tagName = tagName,
                    versionName = versionName,
                    releaseTitle = releaseTitle,
                    changelogMarkdown = changelog,
                    publishedAt = publishedAt,
                    htmlUrl = htmlUrl,
                    currentVersion = currentVersion,
                    isUpdateAvailable = isRemoteVersionNewer(currentVersion, versionName),
                    selectedAsset = null,
                    expectedSha256 = null,
                    checksumAssetName = null,
                    devicePrimaryAbi = getSupportedAbis().firstOrNull() ?: "universal",
                )
                prefs.edit()
                    .putString("cached_version", normalizedCurrent)
                    .putString("cached_tag", info.tagName)
                    .putString("cached_title", info.releaseTitle)
                    .putString("cached_body", info.changelogMarkdown)
                    .putString("cached_published_at", info.publishedAt)
                    .putString("cached_html_url", info.htmlUrl)
                    .apply()
                return@withContext Result.success(info)
            } catch (e: Exception) {
                lastError = e.message ?: lastError
            }
        }
        Result.failure(IllegalStateException(lastError))
    }

    suspend fun downloadAndVerifyApk(
        context: Context,
        release: UpdateReleaseInfo,
        onStateChanged: (UpdateDownloadState) -> Unit,
    ): UpdateDownloadState = withContext(Dispatchers.IO) {
        val asset = release.selectedAsset
            ?: return@withContext UpdateDownloadState.Failed(
                "No compatible APK found in this release for ${release.devicePrimaryAbi}.",
            ).also(onStateChanged)

        val updatesDir = File(context.cacheDir, "updates").apply { mkdirs() }
        updatesDir.listFiles()?.forEach { old ->
            if (old.isFile && old.name != asset.name) {
                old.delete()
            }
        }
        val targetFile = File(updatesDir, asset.name)
        val partFile = File(updatesDir, "${asset.name}.part")

        if (targetFile.isFile && targetFile.length() > 0L) {
            val expected = release.expectedSha256
            if (!expected.isNullOrBlank()) {
                onStateChanged(UpdateDownloadState.VerifyingChecksum)
                val cachedHash = computeSha256(targetFile)
                if (cachedHash.equals(expected, ignoreCase = true)) {
                    val ready = UpdateDownloadState.ReadyToInstall(
                        apkFile = targetFile,
                        sha256Verified = true,
                        computedSha256 = cachedHash,
                    )
                    onStateChanged(ready)
                    return@withContext ready
                }
            }
            targetFile.delete()
        }

        try {
            val conn = openDownloadConnection(asset.downloadUrl)
            val code = conn.responseCode
            if (code !in 200..299) {
                conn.disconnect()
                val err = UpdateDownloadState.Failed("APK download failed with HTTP $code.")
                onStateChanged(err)
                return@withContext err
            }

            val totalBytes = conn.contentLengthLong.takeIf { it > 0L } ?: asset.sizeBytes
            var downloaded = 0L
            var lastEmitMs = 0L

            BufferedInputStream(conn.inputStream).use { input ->
                FileOutputStream(partFile).use { output ->
                    val buffer = ByteArray(16 * 1024)
                    while (true) {
                        val read = input.read(buffer)
                        if (read <= 0) break
                        output.write(buffer, 0, read)
                        downloaded += read
                        val now = System.currentTimeMillis()
                        if (now - lastEmitMs >= 80L || (totalBytes > 0L && downloaded >= totalBytes)) {
                            lastEmitMs = now
                            val pct = if (totalBytes > 0L) {
                                (downloaded.toFloat() / totalBytes.toFloat()).coerceIn(0f, 1f)
                            } else {
                                0f
                            }
                            onStateChanged(
                                UpdateDownloadState.Downloading(
                                    bytesDownloaded = downloaded,
                                    totalBytes = totalBytes,
                                    progress = pct,
                                ),
                            )
                        }
                    }
                    output.flush()
                }
            }
            conn.disconnect()

            onStateChanged(UpdateDownloadState.VerifyingChecksum)
            val computedSha = computeSha256(partFile)
            val expectedSha = release.expectedSha256
            val verified = if (!expectedSha.isNullOrBlank()) {
                if (!computedSha.equals(expectedSha, ignoreCase = true)) {
                    partFile.delete()
                    val err = UpdateDownloadState.Failed(
                        "SHA-256 verification failed. The downloaded APK did not match the release checksum.",
                    )
                    onStateChanged(err)
                    return@withContext err
                }
                true
            } else {
                false
            }

            if (targetFile.exists()) targetFile.delete()
            if (!partFile.renameTo(targetFile)) {
                partFile.copyTo(targetFile, overwrite = true)
                partFile.delete()
            }

            val ready = UpdateDownloadState.ReadyToInstall(
                apkFile = targetFile,
                sha256Verified = verified,
                computedSha256 = computedSha,
            )
            onStateChanged(ready)
            ready
        } catch (e: Exception) {
            partFile.delete()
            val err = UpdateDownloadState.Failed(e.message ?: "Download interrupted.")
            onStateChanged(err)
            err
        }
    }

    fun canInstallPackages(context: Context): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            context.packageManager.canRequestPackageInstalls()
        } else {
            true
        }
    }

    fun openInstallPermissionSettings(context: Context) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val intent = Intent(
                Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:${context.packageName}"),
            ).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(intent)
        }
    }

    fun installApk(context: Context, apkFile: File): Boolean {
        return runCatching {
            val uri = FileProvider.getUriForFile(
                context,
                "${context.packageName}.fileprovider",
                apkFile,
            )
            val intent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            context.startActivity(intent)
            true
        }.getOrDefault(false)
    }

    fun selectBestApkAsset(assetsArr: JSONArray, supportedAbis: List<String>): ReleaseApkAsset? {
        val apks = mutableListOf<ReleaseApkAsset>()
        for (i in 0 until assetsArr.length()) {
            val obj = assetsArr.optJSONObject(i) ?: continue
            val name = obj.optString("name", "").trim()
            val url = obj.optString("browser_download_url", "").trim()
            if (!name.lowercase(Locale.US).endsWith(".apk") || url.isBlank()) continue
            val size = obj.optLong("size", 0L)
            val abi = detectAssetAbi(name)
            apks.add(
                ReleaseApkAsset(
                    name = name,
                    downloadUrl = url,
                    sizeBytes = size,
                    matchedAbi = abi,
                ),
            )
        }
        if (apks.isEmpty()) return null

        for (deviceAbi in supportedAbis) {
            val normDevice = deviceAbi.lowercase(Locale.US)
            val exact = apks.firstOrNull { it.matchedAbi.equals(normDevice, ignoreCase = true) }
            if (exact != null) return exact
        }

        val universal = apks.firstOrNull { it.matchedAbi == "universal" }
        if (universal != null) return universal

        return apks.first()
    }

    private fun detectAssetAbi(fileName: String): String {
        val lower = fileName.lowercase(Locale.US)
        return when {
            lower.contains("arm64-v8a") || lower.contains("arm64") || lower.contains("aarch64") -> "arm64-v8a"
            lower.contains("armeabi-v7a") || lower.contains("armeabi") || lower.contains("armv7") -> "armeabi-v7a"
            lower.contains("x86_64") || lower.contains("amd64") || lower.contains("x64") -> "x86_64"
            lower.contains("x86") || lower.contains("i686") || lower.contains("ia32") -> "x86"
            else -> "universal"
        }
    }

    private fun resolveExpectedSha256(
        assetsArr: JSONArray,
        apkFileName: String,
        changelogBody: String,
    ): Pair<String?, String?> {
        val exactSidecarNames = setOf(
            "$apkFileName.sha256".lowercase(Locale.US),
            "$apkFileName.sha256sum".lowercase(Locale.US),
            "${apkFileName.removeSuffix(".apk")}.sha256".lowercase(Locale.US),
        )
        val candidates = mutableListOf<Pair<String, String>>()
        for (i in 0 until assetsArr.length()) {
            val obj = assetsArr.optJSONObject(i) ?: continue
            val name = obj.optString("name", "").trim()
            val url = obj.optString("browser_download_url", "").trim()
            if (name.isBlank() || url.isBlank()) continue
            val lower = name.lowercase(Locale.US)
            if (lower in exactSidecarNames) {
                candidates.add(0, name to url)
            } else if (
                lower.contains("sha256") ||
                lower.contains("checksum") ||
                lower.endsWith(".sha")
            ) {
                candidates.add(name to url)
            }
        }

        for ((assetName, assetUrl) in candidates) {
            val content = fetchSmallTextFile(assetUrl) ?: continue
            val extracted = extractSha256ForFile(content, apkFileName)
            if (!extracted.isNullOrBlank()) {
                return extracted to assetName
            }
        }

        val inlineHash = extractSha256ForFile(changelogBody, apkFileName)
        if (!inlineHash.isNullOrBlank()) {
            return inlineHash to "Release Notes"
        }

        return null to null
    }

    private fun extractSha256ForFile(text: String, apkFileName: String): String? {
        val lines = text.lines().map { it.trim() }.filter { it.isNotEmpty() }
        for (line in lines) {
            if (line.contains(apkFileName, ignoreCase = true)) {
                val match = SHA256_HEX_REGEX.find(line)
                if (match != null) {
                    return match.groupValues[1].lowercase(Locale.US)
                }
            }
        }
        if (lines.size == 1) {
            val match = SHA256_HEX_REGEX.find(lines.first())
            if (match != null) {
                return match.groupValues[1].lowercase(Locale.US)
            }
        }
        return null
    }

    private fun fetchSmallTextFile(urlString: String): String? {
        return runCatching {
            val conn = openDownloadConnection(urlString)
            val code = conn.responseCode
            if (code !in 200..299) {
                conn.disconnect()
                return null
            }
            val text = conn.inputStream.bufferedReader().use { reader ->
                val buf = CharArray(32 * 1024)
                val read = reader.read(buf)
                if (read > 0) String(buf, 0, read) else ""
            }
            conn.disconnect()
            text.takeIf { it.isNotBlank() }
        }.getOrNull()
    }

    private fun openGitHubConnection(urlString: String, acceptHeader: String): HttpURLConnection {
        val conn = URL(urlString).openConnection() as HttpURLConnection
        conn.requestMethod = "GET"
        conn.connectTimeout = CONNECT_TIMEOUT_MS
        conn.readTimeout = READ_TIMEOUT_MS
        conn.instanceFollowRedirects = true
        conn.setRequestProperty("Accept", acceptHeader)
        conn.setRequestProperty("User-Agent", "Diamond-Launcher-Updater")
        if (GITHUB_API_TOKEN.isNotBlank()) {
            conn.setRequestProperty("Authorization", "Bearer $GITHUB_API_TOKEN")
        }
        return conn
    }

    private fun openDownloadConnection(urlString: String): HttpURLConnection {
        var currentUrl = urlString
        var redirects = 0
        while (redirects < 5) {
            val conn = URL(currentUrl).openConnection() as HttpURLConnection
            conn.requestMethod = "GET"
            conn.connectTimeout = CONNECT_TIMEOUT_MS
            conn.readTimeout = READ_TIMEOUT_MS
            conn.instanceFollowRedirects = false
            conn.setRequestProperty("User-Agent", "Diamond-Launcher-Updater")
            if (GITHUB_API_TOKEN.isNotBlank() && currentUrl.contains("github.com")) {
                conn.setRequestProperty("Authorization", "Bearer $GITHUB_API_TOKEN")
                conn.setRequestProperty("Accept", "application/octet-stream")
            }
            val code = conn.responseCode
            if (code in 300..399) {
                val loc = conn.getHeaderField("Location")
                conn.disconnect()
                if (loc.isNullOrBlank()) {
                    throw IllegalStateException("Empty redirect location during download.")
                }
                currentUrl = loc
                redirects++
            } else {
                return conn
            }
        }
        throw IllegalStateException("Too many redirects while downloading update.")
    }

    private fun computeSha256(file: File): String {
        val digest = MessageDigest.getInstance("SHA-256")
        FileInputStream(file).use { fis ->
            val buf = ByteArray(16 * 1024)
            while (true) {
                val read = fis.read(buf)
                if (read <= 0) break
                digest.update(buf, 0, read)
            }
        }
        return digest.digest().joinToString("") { "%02x".format(it) }
    }

    fun normalizeVersionString(raw: String): String {
        return raw.trim()
            .removePrefix("v")
            .removePrefix("V")
            .trim()
    }

    fun isRemoteVersionNewer(currentRaw: String, remoteRaw: String): Boolean {
        val cur = parseVersionTuple(currentRaw)
        val rem = parseVersionTuple(remoteRaw)
        val maxLen = maxOf(cur.size, rem.size)
        for (i in 0 until maxLen) {
            val c = cur.getOrElse(i) { 0 }
            val r = rem.getOrElse(i) { 0 }
            if (r != c) return r > c
        }
        return false
    }

    private fun parseVersionTuple(raw: String): List<Int> {
        val clean = normalizeVersionString(raw).substringBefore("-").substringBefore("+")
        return clean.split(".")
            .mapNotNull { part -> part.filter { it.isDigit() }.toIntOrNull() }
            .ifEmpty { listOf(0) }
    }
}
