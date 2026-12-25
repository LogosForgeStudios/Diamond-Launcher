package com.logosforgestudios.diamond.controls

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.nio.charset.StandardCharsets
import java.util.Locale
import java.util.UUID
import java.util.zip.ZipInputStream
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.round

enum class SourceLauncherFormat(val displayName: String) {
    AUTO("Auto-Detect"),
    DIAMOND_NATIVE("Diamond Native (v3)"),
    ZALITH_1("Zalith Launcher 1"),
    ZALITH_2("Zalith Launcher 2"),
    MOJO_MJ("MojoLauncher / MJ"),
    DROIDBRIDGE("DroidBridge"),
}

data class ConverterOptions(
    val format: SourceLauncherFormat = SourceLauncherFormat.AUTO,
    val screenWidthDp: Float = 854f,
    val screenHeightDp: Float = 480f,
    val preferredScale: Float = 1.0f,
    val convertJoysticksToWasd: Boolean = false,
    val includeSprintOnForwardLock: Boolean = true,
    val preserveStyling: Boolean = true,
    val deduplicateIds: Boolean = true,
    val density: Float = 2.0f,
)

data class ConversionReport(
    val layout: TouchControlLayout,
    val detectedFormat: SourceLauncherFormat,
    val sourceButtonCount: Int,
    val convertedButtonCount: Int,
    val joysticksConverted: Int,
    val sprintTogglesAdded: Int,
    val warnings: List<String>,
    val sourceEntryName: String? = null,
)

data class OnlineTemplateEntry(
    val id: String,
    val name: String,
    val author: String,
    val format: SourceLauncherFormat,
    val description: String,
    val url: String? = null,
    val builtInJson: String? = null,
)

data class ConverterSyncManifest(
    val version: String,
    val updatedAt: String,
    val fromOnline: Boolean,
    val templates: List<OnlineTemplateEntry>,
    val statusMessage: String,
)

object TouchControlsConverter {
    const val BASE_ONLINE_URL = "https://isamasih-kryptonite.github.io/diamond-controls-converter/"
    private const val MANIFEST_URL = "${BASE_ONLINE_URL}manifest.json"
    private const val INDEX_FALLBACK_URL = "${BASE_ONLINE_URL}templates/index.json"
    private const val PREFS_NAME = "diamond_controls_converter_prefs"
    private const val KEY_ONLINE_SETUP_DONE = "online_setup_done"
    private const val CONNECT_TIMEOUT_MS = 4500
    private const val READ_TIMEOUT_MS = 6000
    private const val MAX_DOWNLOAD_BYTES = 2 * 1024 * 1024

    const val LEGAL_NOTICE =
        "Clean-room independent converter by Logosforge Studios. Not affiliated with, endorsed by, or derived from Zalith Launcher, MojoLauncher, PojavLauncher, or DroidBridge."

    fun isOnlineSetupDone(context: Context): Boolean {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        return prefs.getBoolean(KEY_ONLINE_SETUP_DONE, false)
    }

    fun markOnlineSetupDone(context: Context) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putBoolean(KEY_ONLINE_SETUP_DONE, true)
            .apply()
    }

    private fun manifestCacheFile(context: Context): File {
        val cacheDir = File(TouchControlsManager.touchControlsDir(context), ".converter_cache")
        cacheDir.mkdirs()
        return File(cacheDir, "manifest.json")
    }

    fun loadCachedManifest(context: Context): ConverterSyncManifest {
        val cacheFile = manifestCacheFile(context)
        if (cacheFile.isFile && cacheFile.length() > 16L) {
            runCatching {
                val text = cacheFile.readText(StandardCharsets.UTF_8)
                val parsed = parseManifestJson(text, fromOnline = false, statusMessage = "Loaded cached templates")
                if (parsed.templates.isNotEmpty()) {
                    return parsed
                }
            }
        }
        return buildOfflineManifest("Using offline clean-room starter templates")
    }

    suspend fun syncOnlineManifest(context: Context): ConverterSyncManifest = withContext(Dispatchers.IO) {
        val primaryText = fetchHttpsText(MANIFEST_URL)
        if (!primaryText.isNullOrBlank()) {
            val parsed = runCatching {
                parseManifestJson(primaryText, fromOnline = true, statusMessage = "Synced latest schema & templates")
            }.getOrNull()
            if (parsed != null && parsed.templates.isNotEmpty()) {
                runCatching {
                    manifestCacheFile(context).writeText(primaryText, StandardCharsets.UTF_8)
                }
                return@withContext parsed
            }
        }
        val fallbackText = fetchHttpsText(INDEX_FALLBACK_URL)
        if (!fallbackText.isNullOrBlank()) {
            val parsed = runCatching {
                parseManifestJson(fallbackText, fromOnline = true, statusMessage = "Synced template index")
            }.getOrNull()
            if (parsed != null && parsed.templates.isNotEmpty()) {
                runCatching {
                    manifestCacheFile(context).writeText(fallbackText, StandardCharsets.UTF_8)
                }
                return@withContext parsed
            }
        }
        val cached = loadCachedManifest(context)
        if (cached.templates.isNotEmpty()) {
            return@withContext cached.copy(
                fromOnline = false,
                statusMessage = "Offline fallback active (using built-in & cached templates)",
            )
        }
        buildOfflineManifest("Offline fallback active (using clean-room starter templates)")
    }

    suspend fun fetchOnlineTemplateBytes(url: String): ByteArray? = withContext(Dispatchers.IO) {
        val trimmed = url.trim()
        if (!trimmed.startsWith(BASE_ONLINE_URL)) {
            return@withContext null
        }
        fetchHttpsBytes(trimmed)
    }

    private fun fetchHttpsText(urlString: String): String? {
        val bytes = fetchHttpsBytes(urlString) ?: return null
        return bytes.toString(StandardCharsets.UTF_8)
    }

    private fun fetchHttpsBytes(urlString: String): ByteArray? {
        if (!urlString.startsWith("https://", ignoreCase = true)) {
            return null
        }
        return runCatching {
            val url = URL(urlString)
            if (!url.protocol.equals("https", ignoreCase = true)) {
                return@runCatching null
            }
            val conn = (url.openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                connectTimeout = CONNECT_TIMEOUT_MS
                readTimeout = READ_TIMEOUT_MS
                instanceFollowRedirects = false
                setRequestProperty("Accept", "application/json, application/zip, */*")
                setRequestProperty("User-Agent", "DiamondLauncher-ControlsConverter/1.0")
            }
            try {
                if (conn.responseCode !in 200..299) {
                    return@runCatching null
                }
                conn.inputStream.use { input ->
                    val out = ByteArrayOutputStream()
                    val buffer = ByteArray(8192)
                    var total = 0
                    while (true) {
                        val read = input.read(buffer)
                        if (read <= 0) break
                        total += read
                        if (total > MAX_DOWNLOAD_BYTES) {
                            return@runCatching null
                        }
                        out.write(buffer, 0, read)
                    }
                    out.toByteArray()
                }
            } finally {
                conn.disconnect()
            }
        }.getOrNull()
    }

    private fun parseManifestJson(
        rawJson: String,
        fromOnline: Boolean,
        statusMessage: String,
    ): ConverterSyncManifest {
        val trimmed = rawJson.trim().removePrefix("\uFEFF")
        val entries = mutableListOf<OnlineTemplateEntry>()
        var version = "1.0"
        var updatedAt = "offline"
        if (trimmed.startsWith("[")) {
            val arr = JSONArray(trimmed)
            parseTemplateArray(arr, entries)
        } else {
            val obj = JSONObject(trimmed)
            version = obj.optString("version", obj.optString("schemaVersion", "1.0"))
            updatedAt = obj.optString("updatedAt", obj.optString("updated", "latest"))
            val arr = obj.optJSONArray("templates")
                ?: obj.optJSONArray("items")
                ?: obj.optJSONArray("samples")
                ?: JSONArray()
            parseTemplateArray(arr, entries)
        }
        val merged = if (entries.isEmpty()) buildOfflineTemplates() else entries
        return ConverterSyncManifest(
            version = version,
            updatedAt = updatedAt,
            fromOnline = fromOnline,
            templates = merged,
            statusMessage = statusMessage,
        )
    }

    private fun parseTemplateArray(arr: JSONArray, out: MutableList<OnlineTemplateEntry>) {
        for (i in 0 until arr.length()) {
            val item = arr.optJSONObject(i) ?: continue
            val id = item.optString("id", "tpl_$i").ifBlank { "tpl_$i" }
            val name = item.optString("name", item.optString("title", "Template ${i + 1}")).ifBlank { "Template ${i + 1}" }
            val author = item.optString("author", TouchControlsManager.DEFAULT_AUTHOR).ifBlank { TouchControlsManager.DEFAULT_AUTHOR }
            val formatRaw = item.optString("format", item.optString("launcher", "AUTO"))
            val format = parseFormatToken(formatRaw)
            val description = item.optString("description", "")
            val rawUrl = item.optString("url", item.optString("path", "")).trim()
            val resolvedUrl = when {
                rawUrl.startsWith(BASE_ONLINE_URL) -> rawUrl
                rawUrl.isNotBlank() && !rawUrl.contains("://") -> BASE_ONLINE_URL + rawUrl.removePrefix("/")
                else -> null
            }
            val inlineJson = item.optString("json", "").ifBlank { null }
            if (resolvedUrl != null || inlineJson != null) {
                out.add(
                    OnlineTemplateEntry(
                        id = id,
                        name = name,
                        author = author,
                        format = format,
                        description = description,
                        url = resolvedUrl,
                        builtInJson = inlineJson,
                    ),
                )
            }
        }
    }

    private fun parseFormatToken(token: String): SourceLauncherFormat {
        val norm = token.trim().uppercase(Locale.US)
        return when {
            norm.contains("ZALITH_2") || norm.contains("ZALITH2") || norm == "ZL2" -> SourceLauncherFormat.ZALITH_2
            norm.contains("ZALITH") || norm == "ZL1" -> SourceLauncherFormat.ZALITH_1
            norm.contains("MOJO") || norm == "MJ" || norm.contains("POJAV") -> SourceLauncherFormat.MOJO_MJ
            norm.contains("DROID") || norm == "DB" -> SourceLauncherFormat.DROIDBRIDGE
            norm.contains("DIAMOND") -> SourceLauncherFormat.DIAMOND_NATIVE
            else -> SourceLauncherFormat.AUTO
        }
    }

    private fun buildOfflineManifest(statusMessage: String): ConverterSyncManifest =
        ConverterSyncManifest(
            version = "offline-1.0",
            updatedAt = "built-in",
            fromOnline = false,
            templates = buildOfflineTemplates(),
            statusMessage = statusMessage,
        )

    private fun buildOfflineTemplates(): List<OnlineTemplateEntry> {
        val zalith1Starter = """
            {
              "version": 8,
              "scaledAt": 100.0,
              "mControlInfoDataList": {
                "name": "Zalith 1 Starter",
                "author": "Clean-Room Starter",
                "version": "1.0"
              },
              "mJoystickDataList": [
                {
                  "name": "Joystick",
                  "dynamicX": "0.14 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.70 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 132.0,
                  "height": 132.0,
                  "forwardLock": true,
                  "opacity": 0.85,
                  "bgColor": -14607570,
                  "strokeColor": -3751937
                }
              ],
              "mControlDataList": [
                {
                  "name": "PRI",
                  "dynamicX": "0.80 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.52 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 54.0,
                  "height": 54.0,
                  "keycodes": [-3, 0, 0, 0],
                  "opacity": 0.85,
                  "isToggle": false,
                  "passThruEnabled": false,
                  "isSwipeable": false
                },
                {
                  "name": "SEC",
                  "dynamicX": "0.89 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.52 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 54.0,
                  "height": 54.0,
                  "keycodes": [-4, 0, 0, 0],
                  "opacity": 0.85
                },
                {
                  "name": "JUMP",
                  "dynamicX": "0.87 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.73 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 62.0,
                  "height": 62.0,
                  "keycodes": [32, 0, 0, 0],
                  "passThruEnabled": true,
                  "cornerRadius": 50.0
                },
                {
                  "name": "SNEAK",
                  "dynamicX": "0.76 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.76 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 50.0,
                  "height": 50.0,
                  "keycodes": [340, 0, 0, 0],
                  "isToggle": true
                },
                {
                  "name": "INV",
                  "dynamicX": "0.76 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.88 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 48.0,
                  "height": 42.0,
                  "keycodes": [69, 0, 0, 0]
                },
                {
                  "name": "MOUSE",
                  "dynamicX": "0.68 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.06 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 56.0,
                  "height": 34.0,
                  "keycodes": [-6, 0, 0, 0],
                  "isToggle": true
                },
                {
                  "name": "HUD",
                  "dynamicX": "0.77 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.06 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 48.0,
                  "height": 34.0,
                  "keycodes": [-2, 0, 0, 0],
                  "isToggle": true
                }
              ]
            }
        """.trimIndent()

        val zalith2Starter = """
            {
              "editorVersion": 12,
              "info": {
                "name": "Zalith 2 Starter",
                "author": "Clean-Room Starter"
              },
              "styles": [
                {
                  "uuid": "st-default",
                  "lightStyle": {
                    "alpha": 0.85,
                    "backgroundColor": -14607570,
                    "borderColor": -3751937,
                    "contentColor": -790785,
                    "borderRadius": { "leftTop": 28, "rightTop": 28, "rightBottom": 28, "leftBottom": 28 }
                  }
                }
              ],
              "layers": [
                {
                  "name": "Main",
                  "visibilityType": "ALWAYS",
                  "joystickButtons": [
                    {
                      "uuid": "joy-1",
                      "position": { "x": 1400, "y": 7200 },
                      "size": { "widthPercentage": 1500, "heightPercentage": 2800 },
                      "canLock": true,
                      "style": "st-default"
                    }
                  ],
                  "normalButtons": [
                    {
                      "uuid": "btn-pri",
                      "text": "PRI",
                      "position": { "x": 8000, "y": 5000 },
                      "size": { "widthDp": 54, "heightDp": 54 },
                      "clickEvents": [{ "type": "launcher.event.mouse_left" }],
                      "style": "st-default"
                    },
                    {
                      "uuid": "btn-sec",
                      "text": "SEC",
                      "position": { "x": 9000, "y": 5000 },
                      "size": { "widthDp": 54, "heightDp": 54 },
                      "clickEvents": [{ "type": "launcher.event.mouse_right" }],
                      "style": "st-default"
                    },
                    {
                      "uuid": "btn-jump",
                      "text": "JUMP",
                      "position": { "x": 8800, "y": 7400 },
                      "size": { "widthDp": 64, "heightDp": 64 },
                      "isPenetrable": true,
                      "clickEvents": [{ "type": "GLFW_KEY_SPACE" }],
                      "style": "st-default"
                    },
                    {
                      "uuid": "btn-inv",
                      "text": "INV",
                      "position": { "x": 7600, "y": 8200 },
                      "size": { "widthDp": 52, "heightDp": 44 },
                      "clickEvents": [{ "type": "GLFW_KEY_E" }],
                      "style": "st-default"
                    }
                  ]
                }
              ]
            }
        """.trimIndent()

        val mojoStarter = """
            {
              "version": 9,
              "scaledAt": 100.0,
              "mJoystickDataList": [
                {
                  "name": "Move",
                  "dynamicX": "0.13 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.68 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 128.0,
                  "height": 128.0,
                  "forwardLock": true
                }
              ],
              "mControlDataList": [
                {
                  "name": "PRI",
                  "dynamicX": "0.80 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.50 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 54.0,
                  "height": 54.0,
                  "keycodes": [-3, 0, 0, 0]
                },
                {
                  "name": "SEC",
                  "dynamicX": "0.89 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.50 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 54.0,
                  "height": 54.0,
                  "keycodes": [-4, 0, 0, 0]
                },
                {
                  "name": "JUMP",
                  "dynamicX": "0.88 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.72 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 62.0,
                  "height": 62.0,
                  "keycodes": [62, 0, 0, 0],
                  "passThruEnabled": true
                },
                {
                  "name": "INV",
                  "dynamicX": "0.77 * ${'$'}{screen_width} - ${'$'}{width} / 2",
                  "dynamicY": "0.82 * ${'$'}{screen_height} - ${'$'}{height} / 2",
                  "width": 52.0,
                  "height": 44.0,
                  "keycodes": [33, 0, 0, 0]
                }
              ]
            }
        """.trimIndent()

        val droidBridgeStarter = """
            {
              "DroidBridgeTouchControls": true,
              "name": "DroidBridge Starter",
              "author": "Clean-Room Starter",
              "controls": [
                {
                  "label": "Stick",
                  "action": "JOYSTICK",
                  "rawX": 0.14,
                  "rawY": 0.70,
                  "width": 130.0,
                  "height": 130.0,
                  "forwardLock": true
                },
                {
                  "label": "PRI",
                  "action": "MOUSE_LEFT",
                  "rawX": 0.80,
                  "rawY": 0.52,
                  "width": 54.0,
                  "height": 54.0
                },
                {
                  "label": "SEC",
                  "action": "MOUSE_RIGHT",
                  "rawX": 0.89,
                  "rawY": 0.52,
                  "width": 54.0,
                  "height": 54.0
                },
                {
                  "label": "JUMP",
                  "action": "KEY",
                  "keyCodes": [32],
                  "rawX": 0.88,
                  "rawY": 0.72,
                  "width": 62.0,
                  "height": 62.0,
                  "passThrough": true
                },
                {
                  "label": "SWAP",
                  "action": "SWAP_OFFHAND",
                  "rawX": 0.77,
                  "rawY": 0.82,
                  "width": 50.0,
                  "height": 44.0
                }
              ]
            }
        """.trimIndent()

        return listOf(
            OnlineTemplateEntry(
                id = "builtin_zalith1",
                name = "Zalith 1 Starter",
                author = "Clean-Room Starter",
                format = SourceLauncherFormat.ZALITH_1,
                description = "Joystick with forward-lock + combat & HUD buttons",
                builtInJson = zalith1Starter,
            ),
            OnlineTemplateEntry(
                id = "builtin_zalith2",
                name = "Zalith 2 Starter",
                author = "Clean-Room Starter",
                format = SourceLauncherFormat.ZALITH_2,
                description = "v12 layered layout with lockable joystick & launcher events",
                builtInJson = zalith2Starter,
            ),
            OnlineTemplateEntry(
                id = "builtin_mojo",
                name = "Mojo / MJ v9 Starter",
                author = "Clean-Room Starter",
                format = SourceLauncherFormat.MOJO_MJ,
                description = "Android KeyEvent v9 layout with forward-lock joystick",
                builtInJson = mojoStarter,
            ),
            OnlineTemplateEntry(
                id = "builtin_droidbridge",
                name = "DroidBridge Starter",
                author = "Clean-Room Starter",
                format = SourceLauncherFormat.DROIDBRIDGE,
                description = "DroidBridge controls array with joystick & offhand swap",
                builtInJson = droidBridgeStarter,
            ),
        )
    }

    fun isZipBytes(rawBytes: ByteArray): Boolean =
        rawBytes.size >= 4 &&
            rawBytes[0] == 0x50.toByte() &&
            rawBytes[1] == 0x4B.toByte() &&
            rawBytes[2] == 0x03.toByte() &&
            rawBytes[3] == 0x04.toByte()

    fun convertBytes(
        rawBytes: ByteArray,
        fallbackName: String,
        options: ConverterOptions = ConverterOptions(),
    ): ConversionReport {
        if (rawBytes.isEmpty()) {
            throw IllegalArgumentException("Input file is empty.")
        }
        var extractedEntryName: String? = null
        val jsonText: String = if (isZipBytes(rawBytes)) {
            val extracted = extractFirstJsonFromZip(rawBytes)
                ?: throw IllegalArgumentException("ZIP archive does not contain a valid .json controls file.")
            extractedEntryName = extracted.first
            extracted.second
        } else {
            rawBytes.toString(StandardCharsets.UTF_8)
        }.trim().removePrefix("\uFEFF")

        if (jsonText.isBlank()) {
            throw IllegalArgumentException("Controls JSON content is empty.")
        }

        val root = JSONObject(jsonText)
        val detected = if (options.format == SourceLauncherFormat.AUTO) {
            detectFormat(root, fromZip = extractedEntryName != null)
        } else {
            options.format
        }

        val cleanFallback = fallbackName.trim().ifBlank { "Converted Controls" }
        val report = when (detected) {
            SourceLauncherFormat.DIAMOND_NATIVE -> convertDiamondNative(root, cleanFallback, options)
            SourceLauncherFormat.ZALITH_1 -> convertZalith1(root, cleanFallback, options)
            SourceLauncherFormat.ZALITH_2 -> convertZalith2(root, cleanFallback, options)
            SourceLauncherFormat.MOJO_MJ -> convertMojoMj(root, cleanFallback, options)
            SourceLauncherFormat.DROIDBRIDGE -> convertDroidBridge(root, cleanFallback, options)
            SourceLauncherFormat.AUTO -> convertZalith1(root, cleanFallback, options)
        }

        val finalizedButtons = if (options.deduplicateIds) {
            deduplicateButtonIds(report.layout.buttons)
        } else {
            report.layout.buttons
        }
        val finalizedJoysticks = if (options.deduplicateIds) {
            deduplicateJoystickIds(report.layout.joysticks)
        } else {
            report.layout.joysticks
        }

        return report.copy(
            layout = report.layout.copy(
                version = 3,
                isDefault = false,
                buttons = finalizedButtons,
                joysticks = finalizedJoysticks,
            ),
            convertedButtonCount = finalizedButtons.size,
            sourceEntryName = extractedEntryName,
        )
    }

    private fun extractFirstJsonFromZip(zipBytes: ByteArray): Pair<String, String>? {
        var preferred: Pair<String, String>? = null
        var firstFound: Pair<String, String>? = null
        ZipInputStream(ByteArrayInputStream(zipBytes)).use { zis ->
            while (true) {
                val entry = zis.nextEntry ?: break
                val name = entry.name ?: continue
                if (!entry.isDirectory &&
                    name.lowercase(Locale.US).endsWith(".json") &&
                    !name.startsWith("__MACOSX/")
                ) {
                    val out = ByteArrayOutputStream()
                    val buf = ByteArray(4096)
                    while (true) {
                        val read = zis.read(buf)
                        if (read <= 0) break
                        out.write(buf, 0, read)
                    }
                    val content = out.toByteArray().toString(StandardCharsets.UTF_8)
                    val base = name.substringAfterLast('/').lowercase(Locale.US)
                    if (firstFound == null) {
                        firstFound = name to content
                    }
                    if (base == "layout.json" || base == "controlmap.json" || base == "controls.json") {
                        preferred = name to content
                        break
                    }
                }
                zis.closeEntry()
            }
        }
        return preferred ?: firstFound
    }

    fun detectFormat(root: JSONObject, fromZip: Boolean = false): SourceLauncherFormat {
        if (root.has("editorVersion") || (root.has("layers") && (root.has("styles") || root.has("joystickStyles") || root.has("info")))) {
            return SourceLauncherFormat.ZALITH_2
        }
        if (root.has("DroidBridgeTouchControls") || root.has("droidBridgeTouchControls")) {
            return SourceLauncherFormat.DROIDBRIDGE
        }
        val controlsArr = root.optJSONArray("controls")
        if (controlsArr != null && controlsArr.length() > 0) {
            val first = controlsArr.optJSONObject(0)
            if (first != null && (first.has("action") || first.has("rawX") || first.has("keySlots") || first.has("keyCodes"))) {
                return SourceLauncherFormat.DROIDBRIDGE
            }
        }
        if (root.has("buttons") && !root.has("mControlDataList") && !root.has("layers")) {
            return SourceLauncherFormat.DIAMOND_NATIVE
        }
        if (root.has("mControlDataList") || root.has("mDrawerDataList") || root.has("mJoystickDataList")) {
            val version = root.optInt("version", 0)
            if (version >= 9 || fromZip) {
                return SourceLauncherFormat.MOJO_MJ
            }
            val list = root.optJSONArray("mControlDataList")
            if (list != null) {
                for (i in 0 until list.length()) {
                    val item = list.optJSONObject(i) ?: continue
                    if (item.has("bitmapTag") || item.has("isHideable")) {
                        return SourceLauncherFormat.MOJO_MJ
                    }
                }
            }
            return SourceLauncherFormat.ZALITH_1
        }
        return SourceLauncherFormat.DIAMOND_NATIVE
    }

    private fun convertDiamondNative(
        root: JSONObject,
        fallbackName: String,
        options: ConverterOptions,
    ): ConversionReport {
        val warnings = mutableListOf<String>()
        val name = root.optString("name", fallbackName).ifBlank { fallbackName }
        val author = root.optString("author", TouchControlsManager.DEFAULT_AUTHOR).ifBlank { TouchControlsManager.DEFAULT_AUTHOR }
        val buttonsArr = root.optJSONArray("buttons") ?: JSONArray()
        val buttons = mutableListOf<TouchButtonElement>()
        for (i in 0 until buttonsArr.length()) {
            val b = buttonsArr.optJSONObject(i) ?: continue
            val slotsArr = b.optJSONArray("slots") ?: JSONArray()
            val slots = mutableListOf<ControlEventSlot>()
            for (s in 0 until min(4, slotsArr.length())) {
                val sObj = slotsArr.optJSONObject(s) ?: continue
                val type = runCatching {
                    ControlEventType.valueOf(sObj.optString("type", "NONE").uppercase(Locale.US))
                }.getOrDefault(ControlEventType.NONE)
                val value = sObj.optString("value", "")
                val label = sObj.optString("label", value.uppercase(Locale.US).ifBlank { "NONE" })
                slots.add(ControlEventSlot(type, value, label))
            }
            while (slots.size < 4) slots.add(ControlEventSlot())
            val preset = runCatching {
                ButtonShapePreset.valueOf(b.optString("shapePreset", "ROUNDED").uppercase(Locale.US))
            }.getOrDefault(ButtonShapePreset.ROUNDED)
            val vis = runCatching {
                ButtonVisibilityMode.valueOf(b.optString("visibilityMode", "ALWAYS").uppercase(Locale.US))
            }.getOrDefault(ButtonVisibilityMode.ALWAYS)
            buttons.add(
                TouchButtonElement(
                    id = b.optString("id", UUID.randomUUID().toString()).ifBlank { UUID.randomUUID().toString() },
                    text = b.optString("text", "BTN").ifBlank { "BTN" },
                    normX = b.optDouble("normX", 0.5).toFloat().coerceIn(0f, 1f),
                    normY = b.optDouble("normY", 0.5).toFloat().coerceIn(0f, 1f),
                    widthDp = b.optDouble("widthDp", 52.0).toFloat().coerceIn(24f, 260f),
                    heightDp = b.optDouble("heightDp", 52.0).toFloat().coerceIn(24f, 260f),
                    linkDimensions = b.optBoolean("linkDimensions", true),
                    opacityPercent = b.optInt("opacityPercent", 85).coerceIn(1, 100),
                    slots = slots,
                    toggleable = b.optBoolean("toggleable", false),
                    swipe = b.optBoolean("swipe", false),
                    passThrough = b.optBoolean("passThrough", false),
                    bgColorHex = normalizeHexColor(b.optString("bgColorHex", "#1E1B2E"), "#1E1B2E"),
                    bgTransparencyPercent = b.optInt("bgTransparencyPercent", 35).coerceIn(0, 100),
                    strokeEnabled = b.optBoolean("strokeEnabled", true),
                    strokeThicknessPercent = b.optInt("strokeThicknessPercent", 22).coerceIn(1, 100),
                    strokeMarginX = b.optDouble("strokeMarginX", 0.0).toFloat().coerceIn(-24f, 24f),
                    strokeMarginY = b.optDouble("strokeMarginY", 0.0).toFloat().coerceIn(-24f, 24f),
                    strokeColorHex = normalizeHexColor(b.optString("strokeColorHex", "#C6BFFF"), "#C6BFFF"),
                    strokeTransparencyPercent = b.optInt("strokeTransparencyPercent", 25).coerceIn(1, 100),
                    shapePreset = preset,
                    cornerTopLeftPercent = b.optInt("cornerTopLeftPercent", 28).coerceIn(0, 100),
                    cornerTopRightPercent = b.optInt("cornerTopRightPercent", 28).coerceIn(0, 100),
                    cornerBottomRightPercent = b.optInt("cornerBottomRightPercent", 28).coerceIn(0, 100),
                    cornerBottomLeftPercent = b.optInt("cornerBottomLeftPercent", 28).coerceIn(0, 100),
                    textColorHex = normalizeHexColor(b.optString("textColorHex", "#F3EEFF"), "#F3EEFF"),
                    textOpacityPercent = b.optInt("textOpacityPercent", 100).coerceIn(1, 100),
                    visibilityMode = vis,
                    textSizeSp = b.optDouble("textSizeSp", 11.0).toFloat().coerceIn(7f, 24f),
                ),
            )
        }
        val joysticksArr = root.optJSONArray("joysticks") ?: JSONArray()
        val joysticks = mutableListOf<TouchJoystickElement>()
        for (i in 0 until joysticksArr.length()) {
            val j = joysticksArr.optJSONObject(i) ?: continue
            val jVis = runCatching {
                ButtonVisibilityMode.valueOf(j.optString("visibilityMode", ButtonVisibilityMode.IN_GAME.name).uppercase(Locale.US))
            }.getOrDefault(ButtonVisibilityMode.IN_GAME)
            joysticks.add(
                TouchJoystickElement(
                    id = j.optString("id", UUID.randomUUID().toString()).ifBlank { UUID.randomUUID().toString() },
                    normX = j.optDouble("normX", 0.16).toFloat().coerceIn(0f, 1f),
                    normY = j.optDouble("normY", 0.72).toFloat().coerceIn(0f, 1f),
                    sizeDp = j.optDouble("sizeDp", 132.0).toFloat().coerceIn(64f, 280f),
                    knobScale = j.optDouble("knobScale", 0.38).toFloat().coerceIn(0.15f, 0.75f),
                    deadzoneFraction = j.optDouble("deadzoneFraction", 0.18).toFloat().coerceIn(0.02f, 0.6f),
                    forwardSprintLock = j.optBoolean("forwardSprintLock", true),
                    sprintLockThreshold = j.optDouble("sprintLockThreshold", 1.12).toFloat().coerceIn(0.75f, 2.0f),
                    opacityPercent = j.optInt("opacityPercent", 85).coerceIn(1, 100),
                    bgColorHex = j.optString("bgColorHex", "#591A1A26").ifBlank { "#591A1A26" },
                    strokeColorHex = j.optString("strokeColorHex", "#CCFFFFFF").ifBlank { "#CCFFFFFF" },
                    knobColorHex = j.optString("knobColorHex", "#E6FFFFFF").ifBlank { "#E6FFFFFF" },
                    visibilityMode = jVis,
                ),
            )
        }
        if (buttons.isEmpty() && joysticks.isEmpty()) {
            warnings.add("No buttons or joysticks were found in native Diamond layout.")
        }
        return ConversionReport(
            layout = TouchControlLayout(
                name = name,
                author = author,
                version = 3,
                isDefault = false,
                buttons = buttons,
                joysticks = joysticks,
            ),
            detectedFormat = SourceLauncherFormat.DIAMOND_NATIVE,
            sourceButtonCount = buttonsArr.length(),
            convertedButtonCount = buttons.size,
            joysticksConverted = 0,
            sprintTogglesAdded = 0,
            warnings = warnings,
        )
    }

    private fun convertZalith1(
        root: JSONObject,
        fallbackName: String,
        options: ConverterOptions,
    ): ConversionReport {
        return convertPojavFamily(
            root = root,
            fallbackName = fallbackName,
            options = options,
            detectedFormat = SourceLauncherFormat.ZALITH_1,
            useAndroidKeycodes = false,
        )
    }

    private fun convertMojoMj(
        root: JSONObject,
        fallbackName: String,
        options: ConverterOptions,
    ): ConversionReport {
        val version = root.optInt("version", 9)
        return convertPojavFamily(
            root = root,
            fallbackName = fallbackName,
            options = options,
            detectedFormat = SourceLauncherFormat.MOJO_MJ,
            useAndroidKeycodes = version >= 9,
        )
    }

    private fun convertPojavFamily(
        root: JSONObject,
        fallbackName: String,
        options: ConverterOptions,
        detectedFormat: SourceLauncherFormat,
        useAndroidKeycodes: Boolean,
    ): ConversionReport {
        val warnings = mutableListOf<String>()
        val infoObj = root.optJSONObject("mControlInfoDataList") ?: root.optJSONObject("info")
        val layoutName = infoObj?.optString("name", "")?.takeIf { it.isNotBlank() } ?: fallbackName
        val author = infoObj?.optString("author", "")?.takeIf { it.isNotBlank() }
            ?: if (detectedFormat == SourceLauncherFormat.MOJO_MJ) "MojoLauncher Import" else "Zalith 1 Import"
        val scaledAt = root.optDouble("scaledAt", 100.0).toFloat().let { if (it <= 1f) 100f else it }
        val scaleFactor = (options.preferredScale * (100f / scaledAt)).coerceIn(0.4f, 2.5f)

        val buttons = mutableListOf<TouchButtonElement>()
        val joysticks = mutableListOf<TouchJoystickElement>()
        var sourceCount = 0
        var joysticksConverted = 0
        var sprintTogglesAdded = 0

        val density = options.density.takeIf { it > 0.1f } ?: 2.0f
        var isPixelSpace = false
        var maxStaticX = 0f
        var maxStaticY = 0f

        fun inspectStaticBounds(obj: JSONObject, defaultSize: Double) {
            val dynX = obj.optString("dynamicX", "").trim()
            val dynY = obj.optString("dynamicY", "").trim()
            val w = (obj.optDouble("width", defaultSize).toFloat() * scaleFactor).coerceIn(24f, 260f)
            val h = (obj.optDouble("height", defaultSize).toFloat() * scaleFactor).coerceIn(24f, 260f)
            if (dynX.isEmpty() && obj.has("x")) {
                val rawX = obj.optDouble("x", 0.0).toFloat()
                if (rawX > options.screenWidthDp * 1.15f) {
                    isPixelSpace = true
                }
                maxStaticX = max(maxStaticX, rawX + w * density)
            }
            if (dynY.isEmpty() && obj.has("y")) {
                val rawY = obj.optDouble("y", 0.0).toFloat()
                if (rawY > options.screenHeightDp * 1.15f) {
                    isPixelSpace = true
                }
                maxStaticY = max(maxStaticY, rawY + h * density)
            }
        }

        val controlList = root.optJSONArray("mControlDataList") ?: JSONArray()
        for (i in 0 until controlList.length()) {
            val item = controlList.optJSONObject(i) ?: continue
            inspectStaticBounds(item, 52.0)
        }
        val drawerList = root.optJSONArray("mDrawerDataList") ?: JSONArray()
        for (i in 0 until drawerList.length()) {
            val drawer = drawerList.optJSONObject(i) ?: continue
            val props = drawer.optJSONObject("properties") ?: drawer
            inspectStaticBounds(props, 50.0)
        }
        val joystickList = root.optJSONArray("mJoystickDataList") ?: JSONArray()
        for (i in 0 until joystickList.length()) {
            val joy = joystickList.optJSONObject(i) ?: continue
            inspectStaticBounds(joy, 130.0)
        }

        val pixelBoundsW = max(options.screenWidthDp * density, maxStaticX)
        val pixelBoundsH = max(options.screenHeightDp * density, maxStaticY)

        for (i in 0 until controlList.length()) {
            val item = controlList.optJSONObject(i) ?: continue
            sourceCount++
            buttons.add(
                parsePojavControlButton(
                    obj = item,
                    scaleFactor = scaleFactor,
                    options = options,
                    detectedFormat = detectedFormat,
                    useAndroidKeycodes = useAndroidKeycodes,
                    warnings = warnings,
                    isPixelSpace = isPixelSpace,
                    pixelBoundsW = pixelBoundsW,
                    pixelBoundsH = pixelBoundsH,
                ),
            )
        }

        for (i in 0 until drawerList.length()) {
            val drawer = drawerList.optJSONObject(i) ?: continue
            val props = drawer.optJSONObject("properties") ?: drawer
            val subButtons = drawer.optJSONArray("buttonProperties") ?: JSONArray()
            val orient = drawer.optString("orientation", "RIGHT").uppercase(Locale.US)
            val baseW = (props.optDouble("width", 50.0).toFloat() * scaleFactor).coerceIn(24f, 260f)
            val baseH = (props.optDouble("height", 50.0).toFloat() * scaleFactor).coerceIn(24f, 260f)
            val baseCenter = evalPojavCenter(props, baseW, baseH, options, isPixelSpace, pixelBoundsW, pixelBoundsH)
            val stepX = (baseW * 1.08f) / options.screenWidthDp
            val stepY = (baseH * 1.08f) / options.screenHeightDp
            for (j in 0 until subButtons.length()) {
                val sub = subButtons.optJSONObject(j) ?: continue
                sourceCount++
                val idx = j + 1
                val offsetX = when (orient) {
                    "LEFT" -> -stepX * idx
                    "RIGHT" -> stepX * idx
                    else -> 0f
                }
                val offsetY = when (orient) {
                    "UP" -> -stepY * idx
                    "DOWN" -> stepY * idx
                    else -> 0f
                }
                val parsed = parsePojavControlButton(
                    obj = sub,
                    scaleFactor = scaleFactor,
                    options = options,
                    detectedFormat = detectedFormat,
                    useAndroidKeycodes = useAndroidKeycodes,
                    warnings = warnings,
                    isPixelSpace = isPixelSpace,
                    pixelBoundsW = pixelBoundsW,
                    pixelBoundsH = pixelBoundsH,
                )
                if (orient == "FREE") {
                    buttons.add(parsed)
                } else {
                    buttons.add(
                        parsed.copy(
                            normX = (baseCenter.first + offsetX).coerceIn(0.03f, 0.97f),
                            normY = (baseCenter.second + offsetY).coerceIn(0.03f, 0.97f),
                        ),
                    )
                }
            }
        }

        for (i in 0 until joystickList.length()) {
            val joy = joystickList.optJSONObject(i) ?: continue
            sourceCount++
            val joyW = (joy.optDouble("width", 130.0).toFloat() * scaleFactor).coerceIn(64f, 260f)
            val joyH = (joy.optDouble("height", 130.0).toFloat() * scaleFactor).coerceIn(64f, 260f)
            val center = evalPojavCenter(joy, joyW, joyH, options, isPixelSpace, pixelBoundsW, pixelBoundsH)
            val forwardLock = joy.optBoolean("forwardLock", joy.optBoolean("canLock", true))
            val bgColor = parseArgbColor(joy, "bgColor", "#1E1B2E", 35, options.preserveStyling)
            val strokeColor = parseArgbColor(joy, "strokeColor", "#C6BFFF", 25, options.preserveStyling)
            val visMode = parsePojavVisibility(joy)
            if (options.convertJoysticksToWasd) {
                val (dpadButtons, addedSprint) = buildWasdDpadFromJoystick(
                    centerNormX = center.first,
                    centerNormY = center.second,
                    joystickSizeDp = (joyW + joyH) * 0.5f,
                    forwardLock = forwardLock,
                    options = options,
                    bgColorHex = bgColor.first,
                    bgTransparencyPercent = bgColor.second,
                    strokeColorHex = strokeColor.first,
                    strokeTransparencyPercent = strokeColor.second,
                    textColorHex = "#F3EEFF",
                    visibilityMode = visMode,
                )
                buttons.addAll(dpadButtons)
                joysticksConverted++
                if (addedSprint) sprintTogglesAdded++
            } else {
                val joyOpacity = joy.optDouble("opacity", 0.85).toFloat().let {
                    if (it <= 1.0f) (it * 100f).toInt().coerceIn(1, 100) else it.toInt().coerceIn(1, 100)
                }
                val bgArgbHex = if (options.preserveStyling && (joy.has("bgColor") || joy.has("backgroundColor"))) {
                    val c = if (joy.has("bgColor")) bgColor else parseArgbColor(joy, "backgroundColor", "#1E1B2E", 35, true)
                    formatArgbHex(c.first, c.second, "#590A0A0A")
                } else {
                    "#590A0A0A"
                }
                val strokeArgbHex = if (options.preserveStyling && (joy.has("strokeColor") || joy.has("borderColor"))) {
                    val c = if (joy.has("strokeColor")) strokeColor else parseArgbColor(joy, "borderColor", "#C6BFFF", 25, true)
                    formatArgbHex(c.first, c.second, "#CCFFFFFF")
                } else {
                    "#CCFFFFFF"
                }
                val knobKey = when {
                    joy.has("knobColor") -> "knobColor"
                    joy.has("thumbColor") -> "thumbColor"
                    joy.has("stickColor") -> "stickColor"
                    joy.has("joystickColor") -> "joystickColor"
                    else -> null
                }
                val knobArgbHex = if (options.preserveStyling && knobKey != null) {
                    val kc = parseArgbColor(joy, knobKey, "#FFFFFF", 10, true)
                    formatArgbHex(kc.first, kc.second, "#E6FFFFFF")
                } else {
                    "#E6FFFFFF"
                }
                val deadzone = joy.optDouble("deadzone", joy.optDouble("deadzoneFraction", 0.16)).toFloat().let {
                    if (it > 1f) (it / 100f) else it
                }.coerceIn(0.06f, 0.45f)
                joysticks.add(
                    TouchJoystickElement(
                        id = UUID.randomUUID().toString(),
                        normX = center.first,
                        normY = center.second,
                        sizeDp = ((joyW + joyH) * 0.5f).coerceIn(64f, 260f),
                        deadzoneFraction = deadzone,
                        forwardSprintLock = forwardLock,
                        opacityPercent = joyOpacity,
                        bgColorHex = bgArgbHex,
                        strokeColorHex = strokeArgbHex,
                        knobColorHex = knobArgbHex,
                        visibilityMode = visMode,
                    ),
                )
            }
        }

        return ConversionReport(
            layout = TouchControlLayout(
                name = layoutName,
                author = author,
                version = 3,
                isDefault = false,
                buttons = buttons,
                joysticks = joysticks,
            ),
            detectedFormat = detectedFormat,
            sourceButtonCount = sourceCount,
            convertedButtonCount = buttons.size,
            joysticksConverted = joysticksConverted,
            sprintTogglesAdded = sprintTogglesAdded,
            warnings = warnings,
        )
    }

    private fun parsePojavControlButton(
        obj: JSONObject,
        scaleFactor: Float,
        options: ConverterOptions,
        detectedFormat: SourceLauncherFormat,
        useAndroidKeycodes: Boolean,
        warnings: MutableList<String>,
        isPixelSpace: Boolean = false,
        pixelBoundsW: Float = options.screenWidthDp * (options.density.takeIf { it > 0.1f } ?: 2.0f),
        pixelBoundsH: Float = options.screenHeightDp * (options.density.takeIf { it > 0.1f } ?: 2.0f),
    ): TouchButtonElement {
        val rawName = obj.optString("name", obj.optString("mName", "BTN")).trim().ifBlank { "BTN" }
        val widthDp = (obj.optDouble("width", 52.0).toFloat() * scaleFactor).coerceIn(24f, 260f)
        val heightDp = (obj.optDouble("height", 52.0).toFloat() * scaleFactor).coerceIn(24f, 260f)
        val center = evalPojavCenter(obj, widthDp, heightDp, options, isPixelSpace, pixelBoundsW, pixelBoundsH)
        val opacityFloat = obj.optDouble("opacity", 0.85).toFloat()
        val opacityPercent = if (opacityFloat <= 1.0f) {
            (opacityFloat * 100f).toInt().coerceIn(1, 100)
        } else {
            opacityFloat.toInt().coerceIn(1, 100)
        }
        val keycodesArr = obj.optJSONArray("keycodes") ?: obj.optJSONArray("mKeycodes") ?: JSONArray()
        val slots = mutableListOf<ControlEventSlot>()
        for (k in 0 until min(4, keycodesArr.length())) {
            val code = keycodesArr.optInt(k, 0)
            if (code == 0) continue
            val mapped = mapNumericKeycode(
                code = code,
                useAndroidKeycodes = useAndroidKeycodes,
                isMojo = detectedFormat == SourceLauncherFormat.MOJO_MJ,
                isDroidBridge = false,
            )
            if (mapped != null) {
                slots.add(mapped)
            } else {
                warnings.add("Unmapped keycode $code on button '$rawName'.")
            }
        }
        while (slots.size < 4) slots.add(ControlEventSlot())

        val bgField = if (obj.has("bgColor")) "bgColor" else "backgroundColor"
        val strokeField = if (obj.has("strokeColor")) "strokeColor" else "borderColor"
        val textField = when {
            obj.has("textColor") -> "textColor"
            obj.has("mTextColor") -> "mTextColor"
            else -> "contentColor"
        }
        val bg = parseArgbColor(obj, bgField, "#0A0A0A", 35, options.preserveStyling)
        val stroke = parseArgbColor(obj, strokeField, "#D0D0D0", 25, options.preserveStyling)
        val textCol = parseArgbColor(obj, textField, "#F5F5F5", 0, options.preserveStyling)
        val rawCorner = obj.optDouble("cornerRadius", 28.0).toFloat()
        val cornerVal = rawCorner.toInt().coerceIn(0, 100)
        val shapePreset = when {
            cornerVal <= 1 -> ButtonShapePreset.SHARP
            else -> ButtonShapePreset.ROUNDED
        }
        val strokeWidthDp = obj.optDouble("strokeWidth", obj.optDouble("borderWidth", 1.5)).toFloat()
        val strokeVisible = strokeWidthDp > 0.05f && stroke.second < 100
        val strokePct = ((strokeWidthDp / 6f) * 100f).toInt().coerceIn(8, 100)
        val isToggle = obj.optBoolean("isToggle", obj.optBoolean("toggleable", false))
        val isSwipe = obj.optBoolean("isSwipeable", obj.optBoolean("swipe", false))
        val isPassThrough = obj.optBoolean("passThruEnabled", obj.optBoolean("passThrough", false))
        val visMode = parsePojavVisibility(obj)
        val textSizeSp = obj.optDouble("textSize", 11.0).toFloat().coerceIn(8f, 22f)

        return TouchButtonElement(
            id = UUID.randomUUID().toString(),
            text = rawName,
            normX = center.first,
            normY = center.second,
            widthDp = widthDp,
            heightDp = heightDp,
            linkDimensions = abs(widthDp - heightDp) < 2f,
            opacityPercent = opacityPercent,
            slots = slots,
            toggleable = isToggle,
            swipe = isSwipe,
            passThrough = isPassThrough,
            bgColorHex = bg.first,
            bgTransparencyPercent = bg.second,
            strokeEnabled = strokeVisible,
            strokeThicknessPercent = strokePct,
            strokeColorHex = stroke.first,
            strokeTransparencyPercent = stroke.second,
            shapePreset = shapePreset,
            cornerTopLeftPercent = cornerVal,
            cornerTopRightPercent = cornerVal,
            cornerBottomRightPercent = cornerVal,
            cornerBottomLeftPercent = cornerVal,
            textColorHex = textCol.first,
            textOpacityPercent = (100 - textCol.second).coerceIn(1, 100),
            visibilityMode = visMode,
            textSizeSp = textSizeSp,
        )
    }

    private fun evalPojavCenter(
        obj: JSONObject,
        widthDp: Float,
        heightDp: Float,
        options: ConverterOptions,
        isPixelSpace: Boolean = false,
        pixelBoundsW: Float = options.screenWidthDp * (options.density.takeIf { it > 0.1f } ?: 2.0f),
        pixelBoundsH: Float = options.screenHeightDp * (options.density.takeIf { it > 0.1f } ?: 2.0f),
    ): Pair<Float, Float> {
        val density = options.density.takeIf { it > 0.1f } ?: 2.0f
        val vars = mapOf(
            "screen_width" to options.screenWidthDp.toDouble(),
            "screenwidth" to options.screenWidthDp.toDouble(),
            "screen_height" to options.screenHeightDp.toDouble(),
            "screenheight" to options.screenHeightDp.toDouble(),
            "width" to widthDp.toDouble(),
            "height" to heightDp.toDouble(),
            "preferred_scale" to options.preferredScale.toDouble(),
            "preferredscale" to options.preferredScale.toDouble(),
            "top" to 0.0,
            "left" to 0.0,
            "margin" to 2.0,
            "right" to (options.screenWidthDp - widthDp).toDouble(),
            "bottom" to (options.screenHeightDp - heightDp).toDouble(),
            "dp" to 1.0,
        )
        val dynX = obj.optString("dynamicX", "").trim()
        val dynY = obj.optString("dynamicY", "").trim()
        val defaultStaticX = if (isPixelSpace) pixelBoundsW * 0.5 else options.screenWidthDp * 0.5
        val defaultStaticY = if (isPixelSpace) pixelBoundsH * 0.5 else options.screenHeightDp * 0.5
        val left = if (dynX.isNotEmpty()) {
            evaluateMathExpression(dynX, vars).toFloat()
        } else {
            obj.optDouble("x", defaultStaticX).toFloat()
        }
        val top = if (dynY.isNotEmpty()) {
            evaluateMathExpression(dynY, vars).toFloat()
        } else {
            obj.optDouble("y", defaultStaticY).toFloat()
        }
        val usePixelX = dynX.isEmpty() && (isPixelSpace || left > options.screenWidthDp * 1.15f)
        val usePixelY = dynY.isEmpty() && (isPixelSpace || top > options.screenHeightDp * 1.15f)
        val normX = if (usePixelX) {
            val denomX = max(pixelBoundsW, left + widthDp * density).coerceAtLeast(1f)
            ((left + widthDp * density * 0.5f) / denomX).coerceIn(0.02f, 0.98f)
        } else {
            ((left + widthDp * 0.5f) / options.screenWidthDp).coerceIn(0.02f, 0.98f)
        }
        val normY = if (usePixelY) {
            val denomY = max(pixelBoundsH, top + heightDp * density).coerceAtLeast(1f)
            ((top + heightDp * density * 0.5f) / denomY).coerceIn(0.02f, 0.98f)
        } else {
            ((top + heightDp * 0.5f) / options.screenHeightDp).coerceIn(0.02f, 0.98f)
        }
        return normX to normY
    }

    private fun parsePojavVisibility(obj: JSONObject): ButtonVisibilityMode {
        val inGame = obj.optBoolean("displayInGame", true)
        val inMenu = obj.optBoolean("displayInMenu", true)
        return when {
            inGame && !inMenu -> ButtonVisibilityMode.IN_GAME
            !inGame && inMenu -> ButtonVisibilityMode.IN_MENU
            else -> ButtonVisibilityMode.ALWAYS
        }
    }

    private fun convertZalith2(
        root: JSONObject,
        fallbackName: String,
        options: ConverterOptions,
    ): ConversionReport {
        val warnings = mutableListOf<String>()
        val infoObj = root.optJSONObject("info")
        val layoutName = resolveZalith2Text(infoObj?.opt("name"))?.takeIf { it.isNotBlank() } ?: fallbackName
        val author = resolveZalith2Text(infoObj?.opt("author"))?.takeIf { it.isNotBlank() } ?: "Zalith 2 Import"

        val stylesMap = mutableMapOf<String, JSONObject>()
        val stylesArr = root.optJSONArray("styles") ?: JSONArray()
        for (i in 0 until stylesArr.length()) {
            val st = stylesArr.optJSONObject(i) ?: continue
            val uuid = st.optString("uuid", "")
            if (uuid.isNotBlank()) {
                stylesMap[uuid] = st
            }
        }
        val joyStylesArr = root.optJSONArray("joystickStyles") ?: JSONArray()
        for (i in 0 until joyStylesArr.length()) {
            val st = joyStylesArr.optJSONObject(i) ?: continue
            val uuid = st.optString("uuid", "")
            if (uuid.isNotBlank()) {
                stylesMap[uuid] = st
            }
        }

        val buttons = mutableListOf<TouchButtonElement>()
        val joysticks = mutableListOf<TouchJoystickElement>()
        var sourceCount = 0
        var joysticksConverted = 0
        var sprintTogglesAdded = 0

        val layersArr = root.optJSONArray("layers") ?: JSONArray()
        var isTenThousandScale = root.has("editorVersion")
        if (!isTenThousandScale) {
            scaleScan@ for (l in 0 until layersArr.length()) {
                val layer = layersArr.optJSONObject(l) ?: continue
                val normalButtons = layer.optJSONArray("normalButtons") ?: JSONArray()
                for (i in 0 until normalButtons.length()) {
                    val pos = normalButtons.optJSONObject(i)?.optJSONObject("position") ?: continue
                    if (pos.optDouble("x", 0.0) > 1.0 || pos.optDouble("y", 0.0) > 1.0) {
                        isTenThousandScale = true
                        break@scaleScan
                    }
                }
                val joyButtons = layer.optJSONArray("joystickButtons") ?: JSONArray()
                for (i in 0 until joyButtons.length()) {
                    val pos = joyButtons.optJSONObject(i)?.optJSONObject("position") ?: continue
                    if (pos.optDouble("x", 0.0) > 1.0 || pos.optDouble("y", 0.0) > 1.0) {
                        isTenThousandScale = true
                        break@scaleScan
                    }
                }
            }
        }

        for (l in 0 until layersArr.length()) {
            val layer = layersArr.optJSONObject(l) ?: continue
            val layerVis = parseZalith2Visibility(layer.optString("visibilityType", "ALWAYS"))

            val normalButtons = layer.optJSONArray("normalButtons") ?: JSONArray()
            for (i in 0 until normalButtons.length()) {
                val btn = normalButtons.optJSONObject(i) ?: continue
                sourceCount++
                val text = resolveZalith2Text(btn.opt("text"))?.takeIf { it.isNotBlank() } ?: "BTN"
                val sizeObj = btn.optJSONObject("size")
                val (widthDp, heightDp) = resolveZalith2Size(sizeObj, options, defaultDp = 52f)
                val posObj = btn.optJSONObject("position")
                val (normX, normY) = resolveZalith2Position(posObj, widthDp, heightDp, options, isTenThousandScale)
                val styleObj = stylesMap[btn.optString("style", "")]
                val styleProps = extractZalith2Style(styleObj, options.preserveStyling)
                val visMode = if (btn.has("visibilityType")) {
                    parseZalith2Visibility(btn.optString("visibilityType", "ALWAYS"))
                } else {
                    layerVis
                }
                val slots = extractZalith2Events(btn, warnings, text)
                val isSwipe = btn.optBoolean("isSwipple", btn.optBoolean("isSwipeable", false))
                val isPassThrough = btn.optBoolean("isPenetrable", btn.optBoolean("passThrough", false))
                val isToggle = btn.optBoolean("isToggleable", btn.optBoolean("toggleable", false))

                buttons.add(
                    TouchButtonElement(
                        id = UUID.randomUUID().toString(),
                        text = text,
                        normX = normX,
                        normY = normY,
                        widthDp = widthDp,
                        heightDp = heightDp,
                        linkDimensions = abs(widthDp - heightDp) < 2f,
                        opacityPercent = styleProps.opacityPercent,
                        slots = slots,
                        toggleable = isToggle,
                        swipe = isSwipe,
                        passThrough = isPassThrough,
                        bgColorHex = styleProps.bgHex,
                        bgTransparencyPercent = styleProps.bgTransparency,
                        strokeEnabled = styleProps.strokeEnabled,
                        strokeThicknessPercent = styleProps.strokeThickness,
                        strokeColorHex = styleProps.strokeHex,
                        strokeTransparencyPercent = styleProps.strokeTransparency,
                        shapePreset = styleProps.shapePreset,
                        cornerTopLeftPercent = styleProps.cTL,
                        cornerTopRightPercent = styleProps.cTR,
                        cornerBottomRightPercent = styleProps.cBR,
                        cornerBottomLeftPercent = styleProps.cBL,
                        textColorHex = styleProps.textHex,
                        textOpacityPercent = 100,
                        visibilityMode = visMode,
                        textSizeSp = 11f,
                    ),
                )
            }

            val joyButtons = layer.optJSONArray("joystickButtons") ?: JSONArray()
            for (i in 0 until joyButtons.length()) {
                val joy = joyButtons.optJSONObject(i) ?: continue
                sourceCount++
                val sizeObj = joy.optJSONObject("size")
                val (joyW, joyH) = resolveZalith2Size(sizeObj, options, defaultDp = 130f)
                val posObj = joy.optJSONObject("position")
                val (normX, normY) = resolveZalith2Position(posObj, joyW, joyH, options, isTenThousandScale)
                val canLock = joy.optBoolean("canLock", joy.optBoolean("forwardLock", true))
                val styleObj = stylesMap[joy.optString("style", "")]
                val styleProps = extractZalith2Style(styleObj, options.preserveStyling)
                val visMode = if (joy.has("visibilityType")) {
                    parseZalith2Visibility(joy.optString("visibilityType", "ALWAYS"))
                } else {
                    layerVis
                }
                if (options.convertJoysticksToWasd) {
                    val (dpadButtons, addedSprint) = buildWasdDpadFromJoystick(
                        centerNormX = normX,
                        centerNormY = normY,
                        joystickSizeDp = (joyW + joyH) * 0.5f,
                        forwardLock = canLock,
                        options = options,
                        bgColorHex = styleProps.bgHex,
                        bgTransparencyPercent = styleProps.bgTransparency,
                        strokeColorHex = styleProps.strokeHex,
                        strokeTransparencyPercent = styleProps.strokeTransparency,
                        textColorHex = styleProps.textHex,
                        visibilityMode = visMode,
                    )
                    buttons.addAll(dpadButtons)
                    joysticksConverted++
                    if (addedSprint) sprintTogglesAdded++
                } else {
                    val bgArgbHex = if (options.preserveStyling && styleObj != null) {
                        formatArgbHex(styleProps.bgHex, styleProps.bgTransparency, "#591A1A26")
                    } else {
                        "#591A1A26"
                    }
                    val strokeArgbHex = if (options.preserveStyling && styleObj != null) {
                        formatArgbHex(styleProps.strokeHex, styleProps.strokeTransparency, "#CCFFFFFF")
                    } else {
                        "#CCFFFFFF"
                    }
                    joysticks.add(
                        TouchJoystickElement(
                            id = UUID.randomUUID().toString(),
                            normX = normX,
                            normY = normY,
                            sizeDp = ((joyW + joyH) * 0.5f).coerceIn(64f, 260f),
                            forwardSprintLock = canLock,
                            opacityPercent = styleProps.opacityPercent,
                            bgColorHex = bgArgbHex,
                            strokeColorHex = strokeArgbHex,
                            knobColorHex = "#E6FFFFFF",
                            visibilityMode = visMode,
                        ),
                    )
                }
            }
        }

        return ConversionReport(
            layout = TouchControlLayout(
                name = layoutName,
                author = author,
                version = 3,
                isDefault = false,
                buttons = buttons,
                joysticks = joysticks,
            ),
            detectedFormat = SourceLauncherFormat.ZALITH_2,
            sourceButtonCount = sourceCount,
            convertedButtonCount = buttons.size,
            joysticksConverted = joysticksConverted,
            sprintTogglesAdded = sprintTogglesAdded,
            warnings = warnings,
        )
    }

    private data class ResolvedStyle(
        val opacityPercent: Int,
        val bgHex: String,
        val bgTransparency: Int,
        val strokeEnabled: Boolean,
        val strokeThickness: Int,
        val strokeHex: String,
        val strokeTransparency: Int,
        val textHex: String,
        val shapePreset: ButtonShapePreset,
        val cTL: Int,
        val cTR: Int,
        val cBR: Int,
        val cBL: Int,
    )

    private fun extractZalith2Style(styleObj: JSONObject?, preserveStyling: Boolean): ResolvedStyle {
        val defaultStyle = ResolvedStyle(
            opacityPercent = 85,
            bgHex = "#1E1B2E",
            bgTransparency = 35,
            strokeEnabled = true,
            strokeThickness = 22,
            strokeHex = "#C6BFFF",
            strokeTransparency = 25,
            textHex = "#F3EEFF",
            shapePreset = ButtonShapePreset.ROUNDED,
            cTL = 28,
            cTR = 28,
            cBR = 28,
            cBL = 28,
        )
        if (!preserveStyling || styleObj == null) return defaultStyle
        val theme = styleObj.optJSONObject("darkStyle")
            ?: styleObj.optJSONObject("lightStyle")
            ?: styleObj
        val alpha = theme.optDouble("alpha", 0.85).toFloat()
        val opacity = if (alpha <= 1f) (alpha * 100f).toInt().coerceIn(1, 100) else alpha.toInt().coerceIn(1, 100)
        val bg = parseArgbColor(theme, "backgroundColor", "#1E1B2E", 35, true)
        val stroke = parseArgbColor(theme, "borderColor", "#C6BFFF", 25, true)
        val text = parseArgbColor(theme, "contentColor", "#F3EEFF", 0, true)
        val radiusObj = theme.optJSONObject("borderRadius")
        val cTL = radiusObj?.optInt("leftTop", 28)?.coerceIn(0, 100) ?: 28
        val cTR = radiusObj?.optInt("rightTop", 28)?.coerceIn(0, 100) ?: 28
        val cBR = radiusObj?.optInt("rightBottom", 28)?.coerceIn(0, 100) ?: 28
        val cBL = radiusObj?.optInt("leftBottom", 28)?.coerceIn(0, 100) ?: 28
        val preset = when {
            cTL != cTR || cTR != cBR || cBR != cBL -> ButtonShapePreset.CUT_CORNER
            cTL <= 1 -> ButtonShapePreset.SHARP
            else -> ButtonShapePreset.ROUNDED
        }
        val borderWidthDp = theme.optDouble("borderWidth", theme.optDouble("strokeWidth", 1.5)).toFloat()
        val strokeVisible = borderWidthDp > 0.05f && stroke.second < 100
        return ResolvedStyle(
            opacityPercent = opacity,
            bgHex = bg.first,
            bgTransparency = bg.second,
            strokeEnabled = strokeVisible,
            strokeThickness = ((borderWidthDp / 6f) * 100f).toInt().coerceIn(8, 100),
            strokeHex = stroke.first,
            strokeTransparency = stroke.second,
            textHex = text.first,
            shapePreset = preset,
            cTL = cTL,
            cTR = cTR,
            cBR = cBR,
            cBL = cBL,
        )
    }

    private fun resolveZalith2Text(raw: Any?): String? {
        return when (raw) {
            is String -> raw.trim()
            is JSONObject -> raw.optString("en", raw.optString("default", raw.keys().asSequence().firstOrNull()?.let { raw.optString(it, "") } ?: "")).trim()
            is JSONArray -> {
                for (i in 0 until raw.length()) {
                    val obj = raw.optJSONObject(i) ?: continue
                    val value = obj.optString("value", obj.optString("text", "")).trim()
                    if (value.isNotBlank()) return value
                }
                null
            }
            else -> null
        }
    }

    private fun resolveZalith2Size(
        sizeObj: JSONObject?,
        options: ConverterOptions,
        defaultDp: Float,
    ): Pair<Float, Float> {
        if (sizeObj == null) return defaultDp to defaultDp
        val wRefName = sizeObj.optString("widthReference", "SCREEN_WIDTH").uppercase(Locale.US)
        val hRefName = sizeObj.optString("heightReference", "SCREEN_HEIGHT").uppercase(Locale.US)
        val wBase = if (wRefName.contains("HEIGHT")) options.screenHeightDp else options.screenWidthDp
        val hBase = if (hRefName.contains("WIDTH")) options.screenWidthDp else options.screenHeightDp
        val sizeType = sizeObj.optString("type", "").uppercase(Locale.US)
        val preferPct = sizeType.contains("PERCENT")
        val wDp = when {
            preferPct && sizeObj.has("widthPercentage") -> {
                val raw = sizeObj.optDouble("widthPercentage", 600.0).toFloat()
                val frac = if (raw > 100f) raw / 10000f else raw / 100f
                frac * wBase * options.preferredScale
            }
            sizeObj.has("widthDp") -> sizeObj.optDouble("widthDp", defaultDp.toDouble()).toFloat() * options.preferredScale
            sizeObj.has("widthPercentage") -> {
                val raw = sizeObj.optDouble("widthPercentage", 600.0).toFloat()
                val frac = if (raw > 100f) raw / 10000f else raw / 100f
                frac * wBase * options.preferredScale
            }
            sizeObj.has("width") -> sizeObj.optDouble("width", defaultDp.toDouble()).toFloat() * options.preferredScale
            else -> defaultDp
        }.coerceIn(22f, 280f)
        val hDp = when {
            preferPct && sizeObj.has("heightPercentage") -> {
                val raw = sizeObj.optDouble("heightPercentage", 1100.0).toFloat()
                val frac = if (raw > 100f) raw / 10000f else raw / 100f
                frac * hBase * options.preferredScale
            }
            sizeObj.has("heightDp") -> sizeObj.optDouble("heightDp", defaultDp.toDouble()).toFloat() * options.preferredScale
            sizeObj.has("heightPercentage") -> {
                val raw = sizeObj.optDouble("heightPercentage", 1100.0).toFloat()
                val frac = if (raw > 100f) raw / 10000f else raw / 100f
                frac * hBase * options.preferredScale
            }
            sizeObj.has("height") -> sizeObj.optDouble("height", defaultDp.toDouble()).toFloat() * options.preferredScale
            else -> wDp
        }.coerceIn(22f, 280f)
        return wDp to hDp
    }

    private fun resolveZalith2Position(
        posObj: JSONObject?,
        widthDp: Float,
        heightDp: Float,
        options: ConverterOptions,
        isTenThousandScale: Boolean,
    ): Pair<Float, Float> {
        if (posObj == null) return 0.5f to 0.5f
        val defaultCoord = if (isTenThousandScale) 5000.0 else 0.5
        val rawX = posObj.optDouble("x", defaultCoord).toFloat()
        val rawY = posObj.optDouble("y", defaultCoord).toFloat()
        val fracX = if (isTenThousandScale) (rawX / 10000f).coerceIn(0f, 1f) else rawX.coerceIn(0f, 1f)
        val fracY = if (isTenThousandScale) (rawY / 10000f).coerceIn(0f, 1f) else rawY.coerceIn(0f, 1f)
        val leftDp = fracX * max(0f, options.screenWidthDp - widthDp)
        val topDp = fracY * max(0f, options.screenHeightDp - heightDp)
        val normX = ((leftDp + widthDp * 0.5f) / options.screenWidthDp).coerceIn(0.02f, 0.98f)
        val normY = ((topDp + heightDp * 0.5f) / options.screenHeightDp).coerceIn(0.02f, 0.98f)
        return normX to normY
    }

    private fun parseZalith2Visibility(raw: String): ButtonVisibilityMode {
        val norm = raw.trim().uppercase(Locale.US)
        return when {
            norm.contains("IN_GAME") || norm == "INGAME" -> ButtonVisibilityMode.IN_GAME
            norm.contains("IN_MENU") || norm == "INMENU" || norm == "MENU" -> ButtonVisibilityMode.IN_MENU
            else -> ButtonVisibilityMode.ALWAYS
        }
    }

    private fun extractZalith2Events(
        btn: JSONObject,
        warnings: MutableList<String>,
        buttonName: String,
    ): List<ControlEventSlot> {
        val slots = mutableListOf<ControlEventSlot>()
        val eventsArr = btn.optJSONArray("clickEvents")
            ?: btn.optJSONArray("events")
            ?: btn.optJSONArray("keyEvents")
            ?: JSONArray()
        for (i in 0 until eventsArr.length()) {
            if (slots.size >= 4) break
            val ev = eventsArr.opt(i)
            val mapped = when (ev) {
                is String -> mapNamedEventToken(ev)
                is Number -> mapNumericKeycode(ev.toInt(), useAndroidKeycodes = false, isMojo = false, isDroidBridge = false)
                is JSONObject -> {
                    val token = ev.optString("key", ev.optString("type", ev.optString("event", ev.optString("code", ""))))
                    if (token.isNotBlank()) {
                        mapNamedEventToken(token)
                    } else if (ev.has("keycode")) {
                        mapNumericKeycode(ev.optInt("keycode", 0), useAndroidKeycodes = false, isMojo = false, isDroidBridge = false)
                    } else {
                        null
                    }
                }
                else -> null
            }
            if (mapped != null) {
                slots.add(mapped)
            } else {
                warnings.add("Unmapped Zalith 2 event on button '$buttonName'.")
            }
        }
        while (slots.size < 4) slots.add(ControlEventSlot())
        return slots
    }

    private fun convertDroidBridge(
        root: JSONObject,
        fallbackName: String,
        options: ConverterOptions,
    ): ConversionReport {
        val warnings = mutableListOf<String>()
        val layoutName = root.optString("name", fallbackName).ifBlank { fallbackName }
        val author = root.optString("author", "DroidBridge Import").ifBlank { "DroidBridge Import" }
        val controlsArr = root.optJSONArray("controls") ?: JSONArray()

        val buttons = mutableListOf<TouchButtonElement>()
        val joysticks = mutableListOf<TouchJoystickElement>()
        var sourceCount = 0
        var joysticksConverted = 0
        var sprintTogglesAdded = 0

        for (i in 0 until controlsArr.length()) {
            val ctrl = controlsArr.optJSONObject(i) ?: continue
            sourceCount++
            val label = ctrl.optString("label", ctrl.optString("text", ctrl.optString("name", "BTN"))).trim().ifBlank { "BTN" }
            val action = ctrl.optString("action", ctrl.optString("type", "KEY")).trim().uppercase(Locale.US)
            val isJoystick = action == "JOYSTICK" || action == "THUMBSTICK" || action == "ANALOG" || ctrl.optBoolean("isJoystick", false)
            val widthDp = ctrl.optDouble("width", ctrl.optDouble("widthDp", if (isJoystick) 130.0 else 52.0)).toFloat().coerceIn(24f, 260f)
            val heightDp = ctrl.optDouble("height", ctrl.optDouble("heightDp", if (isJoystick) 130.0 else 52.0)).toFloat().coerceIn(24f, 260f)
            val (normX, normY) = resolveDroidBridgePosition(ctrl, widthDp, heightDp, options)
            val bg = parseArgbColor(ctrl, "bgColor", "#1E1B2E", 35, options.preserveStyling)
            val stroke = parseArgbColor(ctrl, "strokeColor", "#C6BFFF", 25, options.preserveStyling)
            val textCol = parseArgbColor(ctrl, "textColor", "#F3EEFF", 0, options.preserveStyling)
            val visMode = parsePojavVisibility(ctrl)

            if (isJoystick) {
                val forwardLock = ctrl.optBoolean("forwardLock", ctrl.optBoolean("canLock", true))
                if (options.convertJoysticksToWasd) {
                    val (dpadButtons, addedSprint) = buildWasdDpadFromJoystick(
                        centerNormX = normX,
                        centerNormY = normY,
                        joystickSizeDp = (widthDp + heightDp) * 0.5f,
                        forwardLock = forwardLock,
                        options = options,
                        bgColorHex = bg.first,
                        bgTransparencyPercent = bg.second,
                        strokeColorHex = stroke.first,
                        strokeTransparencyPercent = stroke.second,
                        textColorHex = textCol.first,
                        visibilityMode = visMode,
                    )
                    buttons.addAll(dpadButtons)
                    joysticksConverted++
                    if (addedSprint) sprintTogglesAdded++
                } else {
                    val joyOpacity = ctrl.optDouble("opacity", 0.85).toFloat().let {
                        if (it <= 1f) (it * 100f).toInt().coerceIn(1, 100) else it.toInt().coerceIn(1, 100)
                    }
                    val bgArgbHex = if (options.preserveStyling && ctrl.has("bgColor")) {
                        formatArgbHex(bg.first, bg.second, "#591A1A26")
                    } else {
                        "#591A1A26"
                    }
                    val strokeArgbHex = if (options.preserveStyling && ctrl.has("strokeColor")) {
                        formatArgbHex(stroke.first, stroke.second, "#CCFFFFFF")
                    } else {
                        "#CCFFFFFF"
                    }
                    joysticks.add(
                        TouchJoystickElement(
                            id = UUID.randomUUID().toString(),
                            normX = normX,
                            normY = normY,
                            sizeDp = ((widthDp + heightDp) * 0.5f).coerceIn(64f, 260f),
                            forwardSprintLock = forwardLock,
                            opacityPercent = joyOpacity,
                            bgColorHex = bgArgbHex,
                            strokeColorHex = strokeArgbHex,
                            knobColorHex = "#E6FFFFFF",
                            visibilityMode = visMode,
                        ),
                    )
                }
                continue
            }

            val slots = extractDroidBridgeSlots(ctrl, action, warnings, label)
            val opacity = ctrl.optDouble("opacity", 0.85).toFloat().let {
                if (it <= 1f) (it * 100f).toInt().coerceIn(1, 100) else it.toInt().coerceIn(1, 100)
            }
            val corner = ctrl.optInt("cornerRadius", 28).coerceIn(0, 100)
            val shapePreset = when {
                corner >= 45 -> ButtonShapePreset.PILL
                corner <= 4 -> ButtonShapePreset.SHARP
                else -> ButtonShapePreset.ROUNDED
            }
            buttons.add(
                TouchButtonElement(
                    id = UUID.randomUUID().toString(),
                    text = label,
                    normX = normX,
                    normY = normY,
                    widthDp = widthDp,
                    heightDp = heightDp,
                    linkDimensions = abs(widthDp - heightDp) < 2f,
                    opacityPercent = opacity,
                    slots = slots,
                    toggleable = ctrl.optBoolean("toggleable", ctrl.optBoolean("isToggle", false)),
                    swipe = ctrl.optBoolean("swipe", ctrl.optBoolean("swipeable", false)),
                    passThrough = ctrl.optBoolean("passThrough", ctrl.optBoolean("passThru", false)),
                    bgColorHex = bg.first,
                    bgTransparencyPercent = bg.second,
                    strokeEnabled = true,
                    strokeThicknessPercent = 22,
                    strokeColorHex = stroke.first,
                    strokeTransparencyPercent = stroke.second,
                    shapePreset = shapePreset,
                    cornerTopLeftPercent = corner,
                    cornerTopRightPercent = corner,
                    cornerBottomRightPercent = corner,
                    cornerBottomLeftPercent = corner,
                    textColorHex = textCol.first,
                    textOpacityPercent = 100,
                    visibilityMode = visMode,
                    textSizeSp = 11f,
                ),
            )
        }

        return ConversionReport(
            layout = TouchControlLayout(
                name = layoutName,
                author = author,
                version = 3,
                isDefault = false,
                buttons = buttons,
                joysticks = joysticks,
            ),
            detectedFormat = SourceLauncherFormat.DROIDBRIDGE,
            sourceButtonCount = sourceCount,
            convertedButtonCount = buttons.size,
            joysticksConverted = joysticksConverted,
            sprintTogglesAdded = sprintTogglesAdded,
            warnings = warnings,
        )
    }

    private fun resolveDroidBridgePosition(
        ctrl: JSONObject,
        widthDp: Float,
        heightDp: Float,
        options: ConverterOptions,
    ): Pair<Float, Float> {
        val rawX = ctrl.optDouble("rawX", ctrl.optDouble("x", 0.5)).toFloat()
        val rawY = ctrl.optDouble("rawY", ctrl.optDouble("y", 0.5)).toFloat()
        val normX = if (rawX in 0f..1f) {
            rawX
        } else {
            ((rawX + widthDp * 0.5f) / options.screenWidthDp)
        }.coerceIn(0.02f, 0.98f)
        val normY = if (rawY in 0f..1f) {
            rawY
        } else {
            ((rawY + heightDp * 0.5f) / options.screenHeightDp)
        }.coerceIn(0.02f, 0.98f)
        return normX to normY
    }

    private fun extractDroidBridgeSlots(
        ctrl: JSONObject,
        action: String,
        warnings: MutableList<String>,
        label: String,
    ): List<ControlEventSlot> {
        val slots = mutableListOf<ControlEventSlot>()
        val actionSlot = when (action) {
            "MOUSE_LEFT", "PRIMARY", "ATTACK", "LMB" -> ControlEventSlot(ControlEventType.MOUSE, "mouse_left", "LMB (PRI)")
            "MOUSE_RIGHT", "SECONDARY", "USE", "RMB" -> ControlEventSlot(ControlEventType.MOUSE, "mouse_right", "RMB (SEC)")
            "MOUSE_MIDDLE", "PICK_BLOCK", "MMB" -> ControlEventSlot(ControlEventType.MOUSE, "mouse_middle", "MMB")
            "SCROLL_UP" -> ControlEventSlot(ControlEventType.MOUSE, "scroll_up", "Scroll Up")
            "SCROLL_DOWN" -> ControlEventSlot(ControlEventType.MOUSE, "scroll_down", "Scroll Down")
            "TOGGLE_MOUSE", "VIRTUAL_MOUSE" -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "Virtual Mouse")
            "TOGGLE_HUD", "HIDE_HUD" -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_hud_controls", "Hide / Show HUD")
            "TOGGLE_IME", "IME", "SOFT_KEYBOARD", "OPEN_KEYBOARD", "KEYBOARD_TOGGLE" -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_ime", "Keyboard (IME)")
            "CHAT", "CHAT_SLASH", "KEYBOARD" -> ControlEventSlot(ControlEventType.SPECIAL, "chat_slash", "Chat / Command")
            "DROP_STACK" -> ControlEventSlot(ControlEventType.SPECIAL, "drop_stack", "Drop Stack")
            "SWAP_OFFHAND", "OFFHAND" -> ControlEventSlot(ControlEventType.SPECIAL, "swap_offhand", "Swap Offhand")
            "PERSPECTIVE", "TOGGLE_PERSPECTIVE" -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_perspective", "Perspective (F5)")
            "DEBUG", "TOGGLE_DEBUG" -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_debug", "Debug (F3)")
            "SCREENSHOT" -> ControlEventSlot(ControlEventType.SPECIAL, "screenshot", "Screenshot (F2)")
            "HOTBAR_NEXT" -> ControlEventSlot(ControlEventType.SPECIAL, "hotbar_next", "Hotbar Next")
            "HOTBAR_PREV" -> ControlEventSlot(ControlEventType.SPECIAL, "hotbar_prev", "Hotbar Prev")
            else -> null
        }
        if (actionSlot != null) {
            slots.add(actionSlot)
        }
        val keyCodes = ctrl.optJSONArray("keyCodes") ?: ctrl.optJSONArray("keySlots") ?: JSONArray()
        for (k in 0 until keyCodes.length()) {
            if (slots.size >= 4) break
            val entry = keyCodes.opt(k)
            val mapped = when (entry) {
                is Number -> {
                    val code = entry.toInt()
                    if (code == 0) null else mapNumericKeycode(code, useAndroidKeycodes = false, isMojo = false, isDroidBridge = true)
                }
                is String -> mapNamedEventToken(entry)
                else -> null
            }
            if (mapped != null) {
                slots.add(mapped)
            } else if (entry is Number && entry.toInt() != 0) {
                warnings.add("Unmapped DroidBridge keycode ${entry.toInt()} on '$label'.")
            }
        }
        if (slots.isEmpty() && ctrl.has("keyCode")) {
            val code = ctrl.optInt("keyCode", 0)
            if (code != 0) {
                mapNumericKeycode(code, useAndroidKeycodes = false, isMojo = false, isDroidBridge = true)?.let { slots.add(it) }
            }
        }
        while (slots.size < 4) slots.add(ControlEventSlot())
        return slots
    }

    private fun buildWasdDpadFromJoystick(
        centerNormX: Float,
        centerNormY: Float,
        joystickSizeDp: Float,
        forwardLock: Boolean,
        options: ConverterOptions,
        bgColorHex: String,
        bgTransparencyPercent: Int,
        strokeColorHex: String,
        strokeTransparencyPercent: Int,
        textColorHex: String,
        visibilityMode: ButtonVisibilityMode,
    ): Pair<List<TouchButtonElement>, Boolean> {
        val keySizeDp = (joystickSizeDp * 0.38f).coerceIn(42f, 64f)
        val stepX = (keySizeDp * 1.06f) / options.screenWidthDp
        val stepY = (keySizeDp * 1.06f) / options.screenHeightDp

        fun makeDir(text: String, key: String, label: String, dx: Float, dy: Float): TouchButtonElement =
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = text,
                normX = (centerNormX + dx).coerceIn(0.03f, 0.97f),
                normY = (centerNormY + dy).coerceIn(0.03f, 0.97f),
                widthDp = keySizeDp,
                heightDp = keySizeDp,
                linkDimensions = true,
                opacityPercent = 85,
                slots = listOf(
                    ControlEventSlot(ControlEventType.KEYBOARD, key, label),
                    ControlEventSlot(),
                    ControlEventSlot(),
                    ControlEventSlot(),
                ),
                toggleable = false,
                swipe = true,
                passThrough = false,
                bgColorHex = bgColorHex,
                bgTransparencyPercent = bgTransparencyPercent,
                strokeEnabled = true,
                strokeThicknessPercent = 22,
                strokeColorHex = strokeColorHex,
                strokeTransparencyPercent = strokeTransparencyPercent,
                shapePreset = ButtonShapePreset.ROUNDED,
                cornerTopLeftPercent = 28,
                cornerTopRightPercent = 28,
                cornerBottomRightPercent = 28,
                cornerBottomLeftPercent = 28,
                textColorHex = textColorHex,
                textOpacityPercent = 100,
                visibilityMode = visibilityMode,
                textSizeSp = 12f,
            )

        val result = mutableListOf(
            makeDir("W", "w", "Key W", 0f, -stepY),
            makeDir("A", "a", "Key A", -stepX, 0f),
            makeDir("S", "s", "Key S", 0f, stepY),
            makeDir("D", "d", "Key D", stepX, 0f),
        )

        val addSprint = options.includeSprintOnForwardLock && forwardLock
        if (addSprint) {
            val sprintW = (keySizeDp * 1.16f).coerceIn(46f, 72f)
            val sprintH = (keySizeDp * 0.66f).coerceIn(30f, 44f)
            result.add(
                TouchButtonElement(
                    id = UUID.randomUUID().toString(),
                    text = "SPRINT",
                    normX = centerNormX.coerceIn(0.04f, 0.96f),
                    normY = (centerNormY - stepY * 1.92f).coerceIn(0.04f, 0.96f),
                    widthDp = sprintW,
                    heightDp = sprintH,
                    linkDimensions = false,
                    opacityPercent = 88,
                    slots = listOf(
                        ControlEventSlot(ControlEventType.KEYBOARD, "lctrl", "L-Ctrl (Sprint)"),
                        ControlEventSlot(),
                        ControlEventSlot(),
                        ControlEventSlot(),
                    ),
                    toggleable = true,
                    swipe = false,
                    passThrough = false,
                    bgColorHex = "#251E38",
                    bgTransparencyPercent = bgTransparencyPercent,
                    strokeEnabled = true,
                    strokeThicknessPercent = 22,
                    strokeColorHex = "#80DEEA",
                    strokeTransparencyPercent = strokeTransparencyPercent,
                    shapePreset = ButtonShapePreset.ROUNDED,
                    cornerTopLeftPercent = 28,
                    cornerTopRightPercent = 28,
                    cornerBottomRightPercent = 28,
                    cornerBottomLeftPercent = 28,
                    textColorHex = textColorHex,
                    textOpacityPercent = 100,
                    visibilityMode = visibilityMode,
                    textSizeSp = 10f,
                ),
            )
        }
        return result to addSprint
    }

    private fun mapNumericKeycode(
        code: Int,
        useAndroidKeycodes: Boolean,
        isMojo: Boolean,
        isDroidBridge: Boolean,
    ): ControlEventSlot? {
        if (code < 0) {
            return if (isDroidBridge) {
                mapDroidBridgeNegativeCode(code)
            } else {
                mapPojavNegativeCode(code, isMojo)
            }
        }
        if (useAndroidKeycodes) {
            mapAndroidKeycode(code)?.let { return it }
        }
        return mapGlfwKeycode(code)
    }

    private fun mapPojavNegativeCode(code: Int, isMojo: Boolean): ControlEventSlot? = when (code) {
        -1 -> ControlEventSlot(ControlEventType.SPECIAL, "chat_slash", "Keyboard / Chat")
        -2 -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_hud_controls", "Hide / Show HUD")
        -3 -> ControlEventSlot(ControlEventType.MOUSE, "mouse_left", "LMB (PRI)")
        -4 -> ControlEventSlot(ControlEventType.MOUSE, "mouse_right", "RMB (SEC)")
        -5 -> ControlEventSlot(ControlEventType.MOUSE, "mouse_middle", "MMB")
        -6 -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "Virtual Mouse")
        -7 -> ControlEventSlot(ControlEventType.KEYBOARD, "escape", "ESC")
        -8 -> ControlEventSlot(ControlEventType.MOUSE, "scroll_up", "Scroll Up")
        -9 -> ControlEventSlot(ControlEventType.MOUSE, "scroll_down", "Scroll Down")
        -10 -> if (isMojo) ControlEventSlot(ControlEventType.SPECIAL, "toggle_perspective", "Perspective (F5)") else null
        else -> null
    }

    private fun mapDroidBridgeNegativeCode(code: Int): ControlEventSlot? = when (code) {
        -1 -> ControlEventSlot(ControlEventType.MOUSE, "mouse_left", "LMB (PRI)")
        -2 -> ControlEventSlot(ControlEventType.MOUSE, "mouse_right", "RMB (SEC)")
        -3 -> ControlEventSlot(ControlEventType.MOUSE, "mouse_middle", "MMB")
        -4 -> ControlEventSlot(ControlEventType.MOUSE, "scroll_up", "Scroll Up")
        -5 -> ControlEventSlot(ControlEventType.MOUSE, "scroll_down", "Scroll Down")
        -6 -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "Virtual Mouse")
        -7 -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_hud_controls", "Hide / Show HUD")
        -8 -> ControlEventSlot(ControlEventType.SPECIAL, "chat_slash", "Chat / Command")
        -9 -> ControlEventSlot(ControlEventType.SPECIAL, "drop_stack", "Drop Stack")
        -10 -> ControlEventSlot(ControlEventType.SPECIAL, "swap_offhand", "Swap Offhand")
        -11 -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_perspective", "Perspective (F5)")
        -12 -> ControlEventSlot(ControlEventType.SPECIAL, "toggle_debug", "Debug (F3)")
        else -> null
    }

    private fun mapAndroidKeycode(code: Int): ControlEventSlot? {
        val key = when (code) {
            in 7..16 -> ('0' + (code - 7)).toString()
            in 29..54 -> ('a' + (code - 29)).toString()
            in 131..142 -> "f${code - 130}"
            19 -> "up"
            20 -> "down"
            21 -> "left"
            22 -> "right"
            55 -> "comma"
            56 -> "period"
            57 -> "lalt"
            58 -> "ralt"
            59 -> "lshift"
            60 -> "rshift"
            61 -> "tab"
            62 -> "space"
            66 -> "enter"
            67 -> "backspace"
            68 -> "backquote"
            69 -> "minus"
            70 -> "equal"
            71 -> "bracketleft"
            72 -> "bracketright"
            73 -> "backslash"
            74 -> "semicolon"
            75 -> "quote"
            76 -> "slash"
            92 -> "pageup"
            93 -> "pagedown"
            111 -> "escape"
            112 -> "delete"
            113 -> "lctrl"
            114 -> "rctrl"
            115 -> "capslock"
            122 -> "home"
            123 -> "end"
            124 -> "insert"
            else -> return null
        }
        return ControlEventSlot(ControlEventType.KEYBOARD, key, formatKeyLabel(key))
    }

    private fun mapGlfwKeycode(code: Int): ControlEventSlot? {
        val key = when (code) {
            32 -> "space"
            39 -> "quote"
            44 -> "comma"
            45 -> "minus"
            46 -> "period"
            47 -> "slash"
            in 48..57 -> code.toChar().toString()
            59 -> "semicolon"
            61 -> "equal"
            in 65..90 -> code.toChar().lowercaseChar().toString()
            91 -> "bracketleft"
            92 -> "backslash"
            93 -> "bracketright"
            96 -> "backquote"
            256 -> "escape"
            257 -> "enter"
            258 -> "tab"
            259 -> "backspace"
            260 -> "insert"
            261 -> "delete"
            262 -> "right"
            263 -> "left"
            264 -> "down"
            265 -> "up"
            266 -> "pageup"
            267 -> "pagedown"
            268 -> "home"
            269 -> "end"
            280 -> "capslock"
            in 290..301 -> "f${code - 289}"
            340 -> "lshift"
            341 -> "lctrl"
            342 -> "lalt"
            344 -> "rshift"
            345 -> "rctrl"
            346 -> "ralt"
            else -> return null
        }
        return ControlEventSlot(ControlEventType.KEYBOARD, key, formatKeyLabel(key))
    }

    private fun mapNamedEventToken(rawToken: String): ControlEventSlot? {
        val raw = rawToken.trim()
        if (raw.isEmpty()) return null
        val lower = raw.lowercase(Locale.US)
        when {
            lower.contains("mouse_left") || lower == "lmb" || lower == "key.mouse.left" || lower == "glfw_mouse_button_left" ->
                return ControlEventSlot(ControlEventType.MOUSE, "mouse_left", "LMB (PRI)")
            lower.contains("mouse_right") || lower == "rmb" || lower == "key.mouse.right" || lower == "glfw_mouse_button_right" ->
                return ControlEventSlot(ControlEventType.MOUSE, "mouse_right", "RMB (SEC)")
            lower.contains("mouse_middle") || lower == "mmb" || lower == "key.mouse.middle" || lower == "glfw_mouse_button_middle" ->
                return ControlEventSlot(ControlEventType.MOUSE, "mouse_middle", "MMB")
            lower.contains("scroll_up") ->
                return ControlEventSlot(ControlEventType.MOUSE, "scroll_up", "Scroll Up")
            lower.contains("scroll_down") ->
                return ControlEventSlot(ControlEventType.MOUSE, "scroll_down", "Scroll Down")
            lower.contains("switch_mouse") || lower.contains("toggle_mouse") || lower.contains("virtual_mouse") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "Virtual Mouse")
            lower.contains("switch_hud") || lower.contains("toggle_hud") || lower.contains("hide_hud") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "toggle_hud_controls", "Hide / Show HUD")
            lower.contains("toggle_ime") || lower.contains("soft_keyboard") || lower.contains("open_keyboard") || lower.contains("keyboard_toggle") || lower == "ime" ->
                return ControlEventSlot(ControlEventType.SPECIAL, "toggle_ime", "Keyboard (IME)")
            lower.contains("chat_slash") || lower.contains("input_text") || lower.contains("open_chat") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "chat_slash", "Chat / Command")
            lower.contains("drop_stack") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "drop_stack", "Drop Stack")
            lower.contains("swap_offhand") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "swap_offhand", "Swap Offhand")
            lower.contains("hotbar_next") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "hotbar_next", "Hotbar Next")
            lower.contains("hotbar_prev") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "hotbar_prev", "Hotbar Prev")
            lower.contains("screenshot") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "screenshot", "Screenshot (F2)")
            lower.contains("perspective") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "toggle_perspective", "Perspective (F5)")
            lower.contains("toggle_debug") || lower.endsWith(".debug") ->
                return ControlEventSlot(ControlEventType.SPECIAL, "toggle_debug", "Debug (F3)")
            lower.contains("switch_menu") || lower.contains("open_menu") ->
                return ControlEventSlot(ControlEventType.KEYBOARD, "escape", "ESC")
        }

        val cleaned = lower
            .removePrefix("glfw_key_")
            .removePrefix("key.keyboard.")
            .removePrefix("keycode_")
            .replace('.', '_')

        val key = when (cleaned) {
            "left_shift", "lshift", "shift_left" -> "lshift"
            "right_shift", "rshift", "shift_right" -> "rshift"
            "left_control", "left_ctrl", "lctrl", "ctrl_left" -> "lctrl"
            "right_control", "right_ctrl", "rctrl", "ctrl_right" -> "rctrl"
            "left_alt", "lalt", "alt_left" -> "lalt"
            "right_alt", "ralt", "alt_right" -> "ralt"
            "space", "spacebar" -> "space"
            "escape", "esc" -> "escape"
            "enter", "return" -> "enter"
            "tab" -> "tab"
            "backspace" -> "backspace"
            "caps_lock", "capslock" -> "capslock"
            "delete", "del" -> "delete"
            "insert", "ins" -> "insert"
            "home" -> "home"
            "end" -> "end"
            "page_up", "pageup" -> "pageup"
            "page_down", "pagedown" -> "pagedown"
            "up", "arrow_up" -> "up"
            "down", "arrow_down" -> "down"
            "left", "arrow_left" -> "left"
            "right", "arrow_right" -> "right"
            "slash" -> "slash"
            "minus" -> "minus"
            "equal", "equals" -> "equal"
            "left_bracket", "bracketleft" -> "bracketleft"
            "right_bracket", "bracketright" -> "bracketright"
            "backslash" -> "backslash"
            "semicolon" -> "semicolon"
            "apostrophe", "quote" -> "quote"
            "grave_accent", "grave", "backquote" -> "backquote"
            "comma" -> "comma"
            "period" -> "period"
            else -> {
                when {
                    cleaned.length == 1 && (cleaned[0] in 'a'..'z' || cleaned[0] in '0'..'9') -> cleaned
                    cleaned.matches(Regex("^f([1-9]|1[0-2])$")) -> cleaned
                    else -> return null
                }
            }
        }
        return ControlEventSlot(ControlEventType.KEYBOARD, key, formatKeyLabel(key))
    }

    private fun formatKeyLabel(key: String): String = when (key) {
        "lshift" -> "L-Shift"
        "rshift" -> "R-Shift"
        "lctrl" -> "L-Ctrl"
        "rctrl" -> "R-Ctrl"
        "lalt" -> "L-Alt"
        "ralt" -> "R-Alt"
        "space" -> "SPACE"
        "escape" -> "ESC"
        else -> if (key.length == 1) "Key ${key.uppercase(Locale.US)}" else key.uppercase(Locale.US)
    }

    private fun parseArgbColor(
        obj: JSONObject,
        field: String,
        defaultHex: String,
        defaultTransparency: Int,
        preserveStyling: Boolean,
    ): Pair<String, Int> {
        if (!preserveStyling || !obj.has(field)) {
            return defaultHex to defaultTransparency
        }
        val raw = obj.opt(field)
        return when (raw) {
            is Number -> {
                val argb = raw.toInt()
                val alpha = (argb ushr 24) and 0xFF
                val rgb = argb and 0xFFFFFF
                val hex = String.format(Locale.US, "#%06X", rgb)
                val alphaPct = ((alpha / 255f) * 100f).toInt().coerceIn(0, 100)
                val transparency = (100 - alphaPct).coerceIn(0, 100)
                hex to transparency
            }
            is String -> {
                val cleaned = raw.trim().removePrefix("#").removePrefix("0x").removePrefix("0X")
                when (cleaned.length) {
                    8 -> {
                        val parsed = cleaned.toLongOrNull(16)
                        if (parsed != null) {
                            val alpha = ((parsed ushr 24) and 0xFFL).toInt()
                            val rgb = (parsed and 0xFFFFFFL).toInt()
                            val hex = String.format(Locale.US, "#%06X", rgb)
                            val transparency = (100 - ((alpha / 255f) * 100f).toInt()).coerceIn(0, 100)
                            hex to transparency
                        } else {
                            defaultHex to defaultTransparency
                        }
                    }
                    6 -> {
                        val hex = normalizeHexColor("#$cleaned", defaultHex)
                        hex to defaultTransparency
                    }
                    else -> defaultHex to defaultTransparency
                }
            }
            else -> defaultHex to defaultTransparency
        }
    }

    private fun normalizeHexColor(raw: String, fallback: String): String {
        val cleaned = raw.trim().removePrefix("#")
        return if (cleaned.matches(Regex("^[0-9a-fA-F]{6}$"))) {
            "#${cleaned.uppercase(Locale.US)}"
        } else {
            fallback
        }
    }

    private fun formatArgbHex(rgbHex: String, transparencyPercent: Int, fallback: String): String {
        val cleaned = rgbHex.trim().removePrefix("#")
        if (cleaned.length == 8 && cleaned.matches(Regex("^[0-9a-fA-F]{8}$"))) {
            return "#${cleaned.uppercase(Locale.US)}"
        }
        if (cleaned.length != 6 || !cleaned.matches(Regex("^[0-9a-fA-F]{6}$"))) {
            return fallback
        }
        val alphaPct = (100 - transparencyPercent.coerceIn(0, 100)).coerceIn(0, 100)
        val alphaByte = ((alphaPct / 100f) * 255f).toInt().coerceIn(0, 255)
        return String.format(Locale.US, "#%02X%s", alphaByte, cleaned.uppercase(Locale.US))
    }

    private fun deduplicateButtonIds(buttons: List<TouchButtonElement>): List<TouchButtonElement> {
        val seen = HashSet<String>()
        return buttons.map { btn ->
            val id = if (btn.id.isNotBlank() && seen.add(btn.id)) {
                btn.id
            } else {
                val fresh = UUID.randomUUID().toString()
                seen.add(fresh)
                fresh
            }
            btn.copy(id = id, text = btn.text.ifBlank { "BTN" }, slots = btn.normalizedSlots())
        }
    }

    private fun deduplicateJoystickIds(joysticks: List<TouchJoystickElement>): List<TouchJoystickElement> {
        val seen = HashSet<String>()
        return joysticks.map { joy ->
            val id = if (joy.id.isNotBlank() && seen.add(joy.id)) {
                joy.id
            } else {
                val fresh = UUID.randomUUID().toString()
                seen.add(fresh)
                fresh
            }
            joy.copy(id = id)
        }
    }

    fun evaluateMathExpression(expression: String, variables: Map<String, Double>): Double {
        if (expression.isBlank()) return 0.0
        var expanded = expression
        val bracedRegex = Regex("""\$\{([A-Za-z_][A-Za-z0-9_]*)\}""")
        expanded = bracedRegex.replace(expanded) { match ->
            val key = match.groupValues[1].lowercase(Locale.US)
            val v = variables[key] ?: 0.0
            v.toString()
        }
        val bareRegex = Regex("""\$([A-Za-z_][A-Za-z0-9_]*)""")
        expanded = bareRegex.replace(expanded) { match ->
            val key = match.groupValues[1].lowercase(Locale.US)
            val v = variables[key] ?: 0.0
            v.toString()
        }
        val dpFuncRegex = Regex("""\bdp\s*\(([^()]+)\)""", RegexOption.IGNORE_CASE)
        expanded = dpFuncRegex.replace(expanded) { match ->
            "(${match.groupValues[1]})"
        }
        return runCatching {
            MathExpressionParser(expanded, variables).parse()
        }.getOrDefault(0.0).let { if (it.isNaN() || it.isInfinite()) 0.0 else it }
    }

    private class MathExpressionParser(
        private val input: String,
        private val variables: Map<String, Double>,
    ) {
        private var pos = 0

        fun parse(): Double {
            val result = parseAddSub()
            return result
        }

        private fun skipWhitespace() {
            while (pos < input.length && input[pos].isWhitespace()) {
                pos++
            }
        }

        private fun parseAddSub(): Double {
            var left = parseMulDiv()
            while (true) {
                skipWhitespace()
                if (pos >= input.length) break
                val ch = input[pos]
                if (ch == '+') {
                    pos++
                    left += parseMulDiv()
                } else if (ch == '-') {
                    pos++
                    left -= parseMulDiv()
                } else {
                    break
                }
            }
            return left
        }

        private fun parseMulDiv(): Double {
            var left = parseUnary()
            while (true) {
                skipWhitespace()
                if (pos >= input.length) break
                val ch = input[pos]
                if (ch == '*') {
                    pos++
                    left *= parseUnary()
                } else if (ch == '/') {
                    pos++
                    val right = parseUnary()
                    left = if (abs(right) < 1e-9) 0.0 else left / right
                } else {
                    break
                }
            }
            return left
        }

        private fun parseUnary(): Double {
            skipWhitespace()
            if (pos < input.length) {
                if (input[pos] == '+') {
                    pos++
                    return parseUnary()
                }
                if (input[pos] == '-') {
                    pos++
                    return -parseUnary()
                }
            }
            return parsePrimary()
        }

        private fun parsePrimary(): Double {
            skipWhitespace()
            if (pos >= input.length) return 0.0
            val ch = input[pos]
            if (ch == '(') {
                pos++
                val v = parseAddSub()
                skipWhitespace()
                if (pos < input.length && input[pos] == ')') {
                    pos++
                }
                return v
            }
            if (ch.isDigit() || ch == '.') {
                val start = pos
                while (pos < input.length && (input[pos].isDigit() || input[pos] == '.')) {
                    pos++
                }
                if (pos < input.length && (input[pos] == 'e' || input[pos] == 'E')) {
                    val expStart = pos
                    var look = pos + 1
                    if (look < input.length && (input[look] == '+' || input[look] == '-')) {
                        look++
                    }
                    val digitStart = look
                    while (look < input.length && input[look].isDigit()) {
                        look++
                    }
                    pos = if (look > digitStart) look else expStart
                }
                return input.substring(start, pos).toDoubleOrNull() ?: 0.0
            }
            if (ch.isLetter() || ch == '_') {
                val start = pos
                while (pos < input.length && (input[pos].isLetterOrDigit() || input[pos] == '_')) {
                    pos++
                }
                val ident = input.substring(start, pos).lowercase(Locale.US)
                skipWhitespace()
                if (pos < input.length && input[pos] == '(') {
                    pos++
                    val args = mutableListOf<Double>()
                    skipWhitespace()
                    if (pos < input.length && input[pos] != ')') {
                        args.add(parseAddSub())
                        while (true) {
                            skipWhitespace()
                            if (pos < input.length && input[pos] == ',') {
                                pos++
                                args.add(parseAddSub())
                            } else {
                                break
                            }
                        }
                    }
                    skipWhitespace()
                    if (pos < input.length && input[pos] == ')') {
                        pos++
                    }
                    return evalFunction(ident, args)
                }
                return variables[ident] ?: 0.0
            }
            pos++
            return 0.0
        }

        private fun evalFunction(name: String, args: List<Double>): Double = when (name) {
            "min" -> if (args.size >= 2) min(args[0], args[1]) else args.firstOrNull() ?: 0.0
            "max" -> if (args.size >= 2) max(args[0], args[1]) else args.firstOrNull() ?: 0.0
            "abs" -> abs(args.firstOrNull() ?: 0.0)
            "round" -> round(args.firstOrNull() ?: 0.0)
            "floor" -> floor(args.firstOrNull() ?: 0.0)
            "ceil" -> ceil(args.firstOrNull() ?: 0.0)
            "clamp" -> if (args.size >= 3) args[0].coerceIn(min(args[1], args[2]), max(args[1], args[2])) else args.firstOrNull() ?: 0.0
            "dp" -> (args.firstOrNull() ?: 0.0) * (variables["dp"] ?: 1.0)
            else -> args.firstOrNull() ?: 0.0
        }
    }
}
