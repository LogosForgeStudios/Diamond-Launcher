package com.logosforgestudios.diamond.controls

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import com.logosforgestudios.diamond.engine.HorizonEngine
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.nio.charset.StandardCharsets
import java.util.UUID

object TouchControlsManager {
    const val DEFAULT_LAYOUT_NAME = "Default Control"
    const val DEFAULT_JOYSTICK_LAYOUT_NAME = "Default Joystick"
    const val DEFAULT_BEDROCK_LAYOUT_NAME = "Bedrock Classic"
    const val DEFAULT_AUTHOR = "Logosforge Studios"
    const val AI_DOC_FILENAME = "CONTROL_SETTINGS_AI_GUIDE.md"
    private const val PREFS_NAME = "diamond_touch_controls_prefs"
    private const val CURRENT_SCHEMA_VERSION = 7

    fun touchControlsDir(context: Context): File =
        File(HorizonEngine.baseDir(context), "Touch_Controls").apply { mkdirs() }

    private val LEGACY_COLOR_MIGRATION = mapOf(
        "#0F0D18" to "#080808",
        "#120E1E" to "#080808",
        "#161022" to "#0A0A0A",
        "#131020" to "#0A0A0A",
        "#161126" to "#0C0C0C",
        "#1B162C" to "#0C0C0C",
        "#1E1B2E" to "#080808",
        "#201836" to "#0E0E0E",
        "#B8A4FF" to "#D0D0D0",
        "#C4B5FD" to "#D0D0D0",
        "#D4D0E8" to "#D4D4D4",
        "#E8A0B0" to "#FFFFFF",
        "#B8C8E8" to "#D8D8D8",
        "#F3EEFF" to "#F5F5F5",
        "#EFEAF8" to "#F5F5F5",
        "#E4DCFF" to "#FFFFFF",
        "#A855F7" to "#D0D0D0",
        "#9333EA" to "#D0D0D0",
        "#7C3AED" to "#D0D0D0",
        "#8B5CF6" to "#D0D0D0",
        "#4FD8EB" to "#DCDCDC",
        "#80DEEA" to "#DCDCDC",
        "#F48FB1" to "#FFFFFF",
        "#590F0D18" to "#59080808",
        "#CCB8A4FF" to "#CCD0D0D0",
        "#E6E4DCFF" to "#E6FFFFFF",
        "#0B0B0F" to "#080808",
        "#0E0E14" to "#0A0A0A",
        "#101016" to "#0C0C0C",
        "#121218" to "#0E0E0E",
        "#14141C" to "#101010",
        "#B4B4C0" to "#B8B8B8",
        "#C8C8D2" to "#CCCCCC",
        "#C8C8D4" to "#CCCCCC",
        "#D0D0DC" to "#D4D4D4",
        "#D4D4DE" to "#D8D8D8",
        "#D8D8E2" to "#DCDCDC",
        "#DCDCE6" to "#E0E0E0",
        "#F0F0F6" to "#F2F2F2",
        "#F4F4F8" to "#F5F5F5",
        "#590B0B0F" to "#59080808",
        "#CCC8C8D2" to "#CCD0D0D0",
    )

    private fun migrateLegacyColorHex(hex: String, fallback: String): String {
        val norm = hex.trim().uppercase()
        if (norm.isEmpty()) return fallback
        return LEGACY_COLOR_MIGRATION[norm] ?: hex
    }

    private fun containsLegacyPurplePalette(text: String): Boolean {
        val upper = text.uppercase()
        return LEGACY_COLOR_MIGRATION.keys.any { upper.contains(it) }
    }

    fun ensureInitialized(context: Context) {
        val dir = touchControlsDir(context)
        val defaultFile = File(dir, "$DEFAULT_LAYOUT_NAME.json")
        val existingText = runCatching { if (defaultFile.isFile) defaultFile.readText() else "" }.getOrDefault("")
        val isUserModified = existingText.contains("\"userModified\": true")
        val hasCurrentSchema = existingText.contains("\"schemaVersion\": $CURRENT_SCHEMA_VERSION")
        val needsRefresh = !defaultFile.isFile ||
            defaultFile.length() < 64L ||
            (!isUserModified && (
                !existingText.contains("toggle_mouse") ||
                !existingText.contains("toggle_hud_controls") ||
                !existingText.contains("toggle_ime") ||
                !hasCurrentSchema ||
                existingText.contains("\"text\": \"Left\"") ||
                containsLegacyPurplePalette(existingText)
            ))
        if (needsRefresh) {
            saveLayoutToFile(defaultFile, buildDefaultLayout())
        } else if (isUserModified && (!hasCurrentSchema || containsLegacyPurplePalette(existingText))) {
            runCatching {
                val migrated = parseLayoutFromJsonText(existingText, DEFAULT_LAYOUT_NAME)
                saveLayoutToFile(defaultFile, migrated, userModified = true)
            }
        }
        val joystickFile = File(dir, "$DEFAULT_JOYSTICK_LAYOUT_NAME.json")
        val joystickText = runCatching { if (joystickFile.isFile) joystickFile.readText() else "" }.getOrDefault("")
        val joystickNeedsRefresh = !joystickFile.isFile ||
            joystickFile.length() < 64L ||
            (!joystickText.contains("\"userModified\": true") && !joystickText.contains("\"schemaVersion\": $CURRENT_SCHEMA_VERSION"))
        if (joystickNeedsRefresh) {
            saveLayoutToFile(joystickFile, buildDefaultJoystickLayout())
        }
        val bedrockFile = File(dir, "$DEFAULT_BEDROCK_LAYOUT_NAME.json")
        val bedrockText = runCatching { if (bedrockFile.isFile) bedrockFile.readText() else "" }.getOrDefault("")
        val bedrockNeedsRefresh = !bedrockFile.isFile ||
            bedrockFile.length() < 64L ||
            (!bedrockText.contains("\"userModified\": true") && !bedrockText.contains("\"schemaVersion\": $CURRENT_SCHEMA_VERSION"))
        if (bedrockNeedsRefresh) {
            saveLayoutToFile(bedrockFile, buildDefaultBedrockClassicLayout())
        }
        val docFile = File(dir, AI_DOC_FILENAME)
        if (!docFile.isFile || docFile.length() < 128L) {
            docFile.writeText(buildAiGuideMarkdown())
        }
    }

    fun loadGlobalSettings(context: Context): GlobalTouchSettings {
        ensureInitialized(context)
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val activeName = prefs.getString("active_layout", DEFAULT_LAYOUT_NAME) ?: DEFAULT_LAYOUT_NAME
        val resolvedName = if (layoutFile(context, activeName).isFile) activeName else DEFAULT_LAYOUT_NAME
        val validPointerStyles = setOf(
            "pixel_crosshair",
            "classic_arrow",
            "minecraft_cross",
            "dot_ring",
            "custom_png",
        )
        val rawPointerStyle = prefs.getString("pointer_style", "pixel_crosshair")
            ?.let { if (it == "mc_cross") "minecraft_cross" else it }
        val pointerStyle = rawPointerStyle
            ?.takeIf { it in validPointerStyles }
            ?: "pixel_crosshair"
        val pointerColorHex = prefs.getString("pointer_color_hex", "#FFFFFF")
            ?.trim()
            ?.takeIf { it.startsWith("#") && (it.length == 7 || it.length == 9) }
            ?: "#FFFFFF"
        return GlobalTouchSettings(
            activeLayoutName = resolvedName,
            sensitivityPercent = prefs.getInt("sensitivity_percent", 100).coerceIn(10, 300),
            invertedY = prefs.getBoolean("inverted_y", false),
            tapGesturesEnabled = prefs.getBoolean("tap_gestures_enabled", false),
            controlSizePercent = prefs.getInt("control_size_percent", 100).coerceIn(50, 150),
            controlOpacityPercent = prefs.getInt("control_opacity_percent", 100).coerceIn(10, 100),
            pointerStyle = pointerStyle,
            pointerSizePercent = prefs.getInt("pointer_size_percent", 100).coerceIn(25, 300),
            pointerColorHex = pointerColorHex,
            pointerOpacityPercent = prefs.getInt("pointer_opacity_percent", 100).coerceIn(10, 100),
            pointerSpeedPercent = prefs.getInt("pointer_speed_percent", 100).coerceIn(30, 250),
            customPointerPath = prefs.getString("custom_pointer_path", "") ?: "",
        )
    }

    fun saveGlobalSettings(context: Context, settings: GlobalTouchSettings) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit()
            .putString("active_layout", settings.activeLayoutName)
            .putInt("sensitivity_percent", settings.sensitivityPercent.coerceIn(10, 300))
            .putBoolean("inverted_y", settings.invertedY)
            .putBoolean("tap_gestures_enabled", settings.tapGesturesEnabled)
            .putInt("control_size_percent", settings.controlSizePercent.coerceIn(50, 150))
            .putInt("control_opacity_percent", settings.controlOpacityPercent.coerceIn(10, 100))
            .putString("pointer_style", settings.pointerStyle.ifBlank { "pixel_crosshair" })
            .putInt("pointer_size_percent", settings.pointerSizePercent.coerceIn(25, 300))
            .putString("pointer_color_hex", settings.pointerColorHex.ifBlank { "#FFFFFF" })
            .putInt("pointer_opacity_percent", settings.pointerOpacityPercent.coerceIn(10, 100))
            .putInt("pointer_speed_percent", settings.pointerSpeedPercent.coerceIn(30, 250))
            .putString("custom_pointer_path", settings.customPointerPath)
            .apply()
    }

    fun saveCustomPointerPng(context: Context, uri: Uri): String? {
        return runCatching {
            val cursorsDir = File(touchControlsDir(context), "cursors").apply { mkdirs() }
            val targetFile = File(cursorsDir, "custom_cursor.png")
            val tmpFile = File(cursorsDir, "custom_cursor.png.tmp")
            val input = context.contentResolver.openInputStream(uri) ?: return null
            input.use { inStream ->
                tmpFile.outputStream().use { outStream ->
                    inStream.copyTo(outStream)
                    outStream.flush()
                }
            }
            if (!tmpFile.isFile || tmpFile.length() == 0L) {
                tmpFile.delete()
                return null
            }
            if (targetFile.exists()) {
                targetFile.delete()
            }
            if (!tmpFile.renameTo(targetFile)) {
                tmpFile.copyTo(targetFile, overwrite = true)
                tmpFile.delete()
            }
            targetFile.absolutePath
        }.getOrNull()
    }

    fun listLayouts(context: Context): List<TouchControlLayout> {
        ensureInitialized(context)
        val dir = touchControlsDir(context)
        val files = dir.listFiles { f -> f.isFile && f.extension.equals("json", ignoreCase = true) }
            ?: emptyArray()
        val parsed = files.mapNotNull { file ->
            runCatching { parseLayoutFromFile(file) }.getOrNull()
        }
        val hasDefault = parsed.any { it.name.equals(DEFAULT_LAYOUT_NAME, ignoreCase = true) }
        val all = if (hasDefault) parsed else listOf(buildDefaultLayout()) + parsed
        return all.sortedWith(
            compareBy<TouchControlLayout> {
                when {
                    it.name.equals(DEFAULT_LAYOUT_NAME, ignoreCase = true) -> 0
                    it.name.equals(DEFAULT_BEDROCK_LAYOUT_NAME, ignoreCase = true) -> 1
                    it.name.equals(DEFAULT_JOYSTICK_LAYOUT_NAME, ignoreCase = true) -> 2
                    else -> 3
                }
            }.thenBy { it.name.lowercase() },
        )
    }

    fun loadLayout(context: Context, name: String): TouchControlLayout {
        ensureInitialized(context)
        val file = layoutFile(context, name)
        if (file.isFile) {
            runCatching { return parseLayoutFromFile(file) }
        }
        return buildDefaultLayout()
    }

    fun hasLayoutWithName(context: Context, name: String): Boolean {
        val trimmed = name.trim()
        if (trimmed.isEmpty()) return false
        return listLayouts(context).any { it.name.equals(trimmed, ignoreCase = true) }
    }

    fun saveCustomLayout(
        context: Context,
        layout: TouchControlLayout,
        allowOverwriteExistingCustom: Boolean,
    ): Result<TouchControlLayout> {
        val cleanName = layout.name.trim()
        if (cleanName.isEmpty()) {
            return Result.failure(IllegalArgumentException("Control layout name cannot be empty."))
        }
        val isDefault = cleanName.equals(DEFAULT_LAYOUT_NAME, ignoreCase = true)
        val targetFile = layoutFile(context, cleanName)
        if (!isDefault && !allowOverwriteExistingCustom && (targetFile.exists() || hasLayoutWithName(context, cleanName))) {
            return Result.failure(IllegalArgumentException("A control layout named '$cleanName' already exists."))
        }
        val finalized = layout.copy(
            name = if (isDefault) DEFAULT_LAYOUT_NAME else cleanName,
            isDefault = isDefault,
        )
        saveLayoutToFile(targetFile, finalized, userModified = isDefault)
        return Result.success(finalized)
    }

    fun layoutFile(context: Context, name: String): File {
        val safe = name.trim().replace(Regex("""[\/:*?"<>|]"""), "_")
        return File(touchControlsDir(context), "$safe.json")
    }

    fun buildDefaultHudButton(): TouchButtonElement = TouchButtonElement(
        id = UUID.randomUUID().toString(),
        text = "HUD",
        normX = 0.78f,
        normY = 0.06f,
        widthDp = 48f,
        heightDp = 34f,
        linkDimensions = false,
        slots = listOf(
            ControlEventSlot(ControlEventType.SPECIAL, "toggle_hud_controls", "Hide / Show HUD"),
            ControlEventSlot(),
            ControlEventSlot(),
            ControlEventSlot(),
        ),
        toggleable = true,
        swipe = false,
        passThrough = false,
        bgColorHex = "#080808",
        strokeColorHex = "#CCCCCC",
    )

    fun buildDefaultImeButton(): TouchButtonElement = TouchButtonElement(
        id = UUID.randomUUID().toString(),
        text = "IME",
        normX = 0.855f,
        normY = 0.06f,
        widthDp = 46f,
        heightDp = 34f,
        linkDimensions = false,
        slots = listOf(
            ControlEventSlot(ControlEventType.SPECIAL, "toggle_ime", "Keyboard (IME)"),
            ControlEventSlot(),
            ControlEventSlot(),
            ControlEventSlot(),
        ),
        toggleable = false,
        swipe = false,
        passThrough = false,
        bgColorHex = "#080808",
        strokeColorHex = "#B8B8B8",
    )

    fun buildDefaultJoystickLayout(): TouchControlLayout {
        val base = buildDefaultLayout()
        val moveTexts = setOf("W", "A", "S", "D")
        val keptButtons = base.buttons.filterNot { it.text in moveTexts }
        val joystick = TouchJoystickElement(
            id = UUID.randomUUID().toString(),
            normX = 0.135f,
            normY = 0.70f,
            sizeDp = 136f,
            knobScale = 0.40f,
            deadzoneFraction = 0.16f,
            forwardSprintLock = true,
            sprintLockThreshold = 0.86f,
            opacityPercent = 90,
            bgColorHex = "#59080808",
            strokeColorHex = "#CCD4D4D4",
            knobColorHex = "#E6FFFFFF",
            visibilityMode = ButtonVisibilityMode.IN_GAME,
        )
        return base.copy(
            name = DEFAULT_JOYSTICK_LAYOUT_NAME,
            isDefault = false,
            buttons = keptButtons,
            joysticks = listOf(joystick),
        )
    }

    fun buildDefaultBedrockClassicLayout(): TouchControlLayout {
        fun keySlot(key: String, label: String = key.uppercase()) = listOf(
            ControlEventSlot(ControlEventType.KEYBOARD, key.lowercase(), label),
            ControlEventSlot(),
            ControlEventSlot(),
            ControlEventSlot(),
        )
        fun mouseSlot(mouseVal: String, label: String) = listOf(
            ControlEventSlot(ControlEventType.MOUSE, mouseVal, label),
            ControlEventSlot(),
            ControlEventSlot(),
            ControlEventSlot(),
        )
        val dLeftX = 0.055f
        val dMidX = 0.125f
        val dRightX = 0.195f
        val dTopY = 0.56f
        val dMidY = 0.70f
        val dBotY = 0.84f
        val buttons = listOf(
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "W",
                normX = dMidX,
                normY = dTopY,
                widthDp = 56f,
                heightDp = 56f,
                slots = keySlot("w", "W"),
                swipe = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "A",
                normX = dLeftX,
                normY = dMidY,
                widthDp = 56f,
                heightDp = 56f,
                slots = keySlot("a", "A"),
                swipe = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "SNEAK",
                normX = dMidX,
                normY = dMidY,
                widthDp = 56f,
                heightDp = 56f,
                slots = keySlot("lshift", "SNEAK"),
                toggleable = true,
                swipe = false,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#101010",
                strokeColorHex = "#E5E5E5",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "D",
                normX = dRightX,
                normY = dMidY,
                widthDp = 56f,
                heightDp = 56f,
                slots = keySlot("d", "D"),
                swipe = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "S",
                normX = dMidX,
                normY = dBotY,
                widthDp = 56f,
                heightDp = 56f,
                slots = keySlot("s", "S"),
                swipe = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "JUMP",
                normX = 0.885f,
                normY = 0.72f,
                widthDp = 66f,
                heightDp = 66f,
                slots = keySlot("space", "SPACE"),
                passThrough = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                shapePreset = ButtonShapePreset.PILL,
                cornerTopLeftPercent = 50,
                cornerTopRightPercent = 50,
                cornerBottomRightPercent = 50,
                cornerBottomLeftPercent = 50,
                bgColorHex = "#0E0E0E",
                strokeColorHex = "#FFFFFF",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "PRI",
                normX = 0.775f,
                normY = 0.62f,
                widthDp = 52f,
                heightDp = 52f,
                slots = mouseSlot("mouse_left", "LMB (PRI)"),
                passThrough = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#FFFFFF",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "SEC",
                normX = 0.775f,
                normY = 0.77f,
                widthDp = 52f,
                heightDp = 52f,
                slots = mouseSlot("mouse_right", "RMB (SEC)"),
                passThrough = true,
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "INV",
                normX = 0.885f,
                normY = 0.88f,
                widthDp = 50f,
                heightDp = 42f,
                slots = keySlot("e", "INV"),
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#0C0C0C",
                strokeColorHex = "#FFFFFF",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "T",
                normX = 0.42f,
                normY = 0.055f,
                widthDp = 44f,
                heightDp = 38f,
                slots = keySlot("t", "CHAT"),
                visibilityMode = ButtonVisibilityMode.IN_GAME,
                bgColorHex = "#080808",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "ESC",
                normX = 0.50f,
                normY = 0.055f,
                widthDp = 46f,
                heightDp = 38f,
                slots = keySlot("escape", "ESC"),
                visibilityMode = ButtonVisibilityMode.ALWAYS,
                bgColorHex = "#080808",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "MOUSE",
                normX = 0.58f,
                normY = 0.055f,
                widthDp = 52f,
                heightDp = 38f,
                slots = listOf(
                    ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "MOUSE"),
                    ControlEventSlot(),
                    ControlEventSlot(),
                    ControlEventSlot(),
                ),
                visibilityMode = ButtonVisibilityMode.ALWAYS,
                bgColorHex = "#080808",
                strokeColorHex = "#D4D4D4",
            ),
            buildDefaultHudButton().copy(normX = 0.66f, normY = 0.055f, visibilityMode = ButtonVisibilityMode.ALWAYS),
            buildDefaultImeButton().copy(normX = 0.74f, normY = 0.055f, visibilityMode = ButtonVisibilityMode.ALWAYS),
        )
        return TouchControlLayout(
            name = DEFAULT_BEDROCK_LAYOUT_NAME,
            author = DEFAULT_AUTHOR,
            version = CURRENT_SCHEMA_VERSION,
            isDefault = false,
            buttons = buttons,
        )
    }

    fun buildDefaultLayout(): TouchControlLayout {
        fun keySlot(key: String, label: String = key.uppercase()) = listOf(
            ControlEventSlot(ControlEventType.KEYBOARD, key.lowercase(), label),
            ControlEventSlot(),
            ControlEventSlot(),
            ControlEventSlot(),
        )

        fun mouseSlot(mouseVal: String, label: String) = listOf(
            ControlEventSlot(ControlEventType.MOUSE, mouseVal, label),
            ControlEventSlot(),
            ControlEventSlot(),
            ControlEventSlot(),
        )

        val moveLeftX = 0.055f
        val moveMidX = 0.125f
        val moveRightX = 0.195f
        val moveTopY = 0.50f
        val moveMidY = 0.65f
        val moveBotY = 0.80f

        val buttons = listOf(
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "PRI",
                normX = moveLeftX,
                normY = moveTopY,
                widthDp = 52f,
                heightDp = 52f,
                slots = mouseSlot("mouse_left", "LMB (PRI)"),
                swipe = false,
                passThrough = false,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#FFFFFF",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "W",
                normX = moveMidX,
                normY = moveTopY,
                widthDp = 52f,
                heightDp = 52f,
                slots = keySlot("w", "Key W"),
                swipe = true,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "SEC",
                normX = moveRightX,
                normY = moveTopY,
                widthDp = 52f,
                heightDp = 52f,
                slots = mouseSlot("mouse_right", "RMB (SEC)"),
                swipe = false,
                passThrough = false,
                bgColorHex = "#0A0A0A",
                strokeColorHex = "#DCDCDC",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "A",
                normX = moveLeftX,
                normY = moveMidY,
                widthDp = 52f,
                heightDp = 52f,
                slots = keySlot("a", "Key A"),
                swipe = true,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "SNEAK",
                normX = moveMidX,
                normY = moveMidY,
                widthDp = 52f,
                heightDp = 52f,
                slots = keySlot("lshift", "L-Shift"),
                toggleable = true,
                swipe = false,
                passThrough = false,
                bgColorHex = "#080808",
                strokeColorHex = "#D4D4D4",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "D",
                normX = moveRightX,
                normY = moveMidY,
                widthDp = 52f,
                heightDp = 52f,
                slots = keySlot("d", "Key D"),
                swipe = true,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "S",
                normX = moveMidX,
                normY = moveBotY,
                widthDp = 52f,
                heightDp = 52f,
                slots = keySlot("s", "Key S"),
                swipe = true,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "ESC",
                normX = 0.25f,
                normY = 0.06f,
                widthDp = 45f,
                heightDp = 34f,
                linkDimensions = false,
                slots = keySlot("escape", "ESC"),
                swipe = false,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "F3",
                normX = 0.32f,
                normY = 0.06f,
                widthDp = 45f,
                heightDp = 34f,
                linkDimensions = false,
                slots = keySlot("f3", "F3"),
                swipe = false,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "F5",
                normX = 0.39f,
                normY = 0.06f,
                widthDp = 45f,
                heightDp = 34f,
                linkDimensions = false,
                slots = keySlot("f5", "F5"),
                swipe = false,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "T",
                normX = 0.46f,
                normY = 0.06f,
                widthDp = 45f,
                heightDp = 34f,
                linkDimensions = false,
                slots = keySlot("t", "Key T"),
                swipe = false,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "TAB",
                normX = 0.53f,
                normY = 0.06f,
                widthDp = 45f,
                heightDp = 34f,
                linkDimensions = false,
                slots = keySlot("tab", "TAB"),
                swipe = false,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "Q",
                normX = 0.60f,
                normY = 0.06f,
                widthDp = 45f,
                heightDp = 34f,
                linkDimensions = false,
                slots = keySlot("q", "Key Q"),
                swipe = false,
                passThrough = false,
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "MOUSE",
                normX = 0.69f,
                normY = 0.06f,
                widthDp = 56f,
                heightDp = 34f,
                linkDimensions = false,
                slots = listOf(
                    ControlEventSlot(ControlEventType.SPECIAL, "toggle_mouse", "Virtual Mouse"),
                    ControlEventSlot(),
                    ControlEventSlot(),
                    ControlEventSlot(),
                ),
                toggleable = true,
                swipe = false,
                passThrough = false,
                bgColorHex = "#080808",
                strokeColorHex = "#D4D4D4",
            ),
            buildDefaultHudButton(),
            buildDefaultImeButton(),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "INV",
                normX = 0.78f,
                normY = 0.82f,
                widthDp = 54f,
                heightDp = 46f,
                linkDimensions = false,
                slots = keySlot("e", "Key E"),
                swipe = false,
                passThrough = false,
                bgColorHex = "#080808",
                strokeColorHex = "#D8D8D8",
            ),
            TouchButtonElement(
                id = UUID.randomUUID().toString(),
                text = "JUMP",
                normX = 0.88f,
                normY = 0.64f,
                widthDp = 64f,
                heightDp = 64f,
                slots = keySlot("space", "SPACE"),
                toggleable = false,
                swipe = false,
                passThrough = true,
                shapePreset = ButtonShapePreset.PILL,
                cornerTopLeftPercent = 50,
                cornerTopRightPercent = 50,
                cornerBottomRightPercent = 50,
                cornerBottomLeftPercent = 50,
                bgColorHex = "#0E0E0E",
                strokeColorHex = "#FFFFFF",
            ),
        )
        val alwaysVisibleTexts = setOf("ESC", "MOUSE", "HUD", "IME")
        val scopedButtons = buttons.map { btn ->
            val mode = if (btn.text in alwaysVisibleTexts) {
                ButtonVisibilityMode.ALWAYS
            } else {
                ButtonVisibilityMode.IN_GAME
            }
            btn.copy(visibilityMode = mode)
        }
        return TouchControlLayout(
            name = DEFAULT_LAYOUT_NAME,
            author = DEFAULT_AUTHOR,
            version = CURRENT_SCHEMA_VERSION,
            isDefault = true,
            buttons = scopedButtons,
        )
    }

    fun importLayoutFromUri(context: Context, uri: Uri): Result<String> {
        return runCatching {
            ensureInitialized(context)
            val resolver = context.contentResolver
            val rawBytes = resolver.openInputStream(uri)?.use { stream ->
                stream.readBytes()
            } ?: throw IllegalArgumentException("Unable to open selected controls file.")
            if (rawBytes.isEmpty()) {
                throw IllegalArgumentException("Selected controls file is empty.")
            }
            var displayName: String? = null
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) displayName = cursor.getString(idx)
                }
            }
            val fallbackName = (displayName ?: "Imported Controls")
                .substringAfterLast('/')
                .removeSuffix(".json")
                .removeSuffix(".JSON")
                .removeSuffix(".zip")
                .removeSuffix(".ZIP")
                .trim()
                .ifBlank { "Imported Controls" }

            val isNativeJson = !TouchControlsConverter.isZipBytes(rawBytes) && run {
                val rawText = rawBytes.toString(StandardCharsets.UTF_8).trim().removePrefix("\uFEFF")
                runCatching {
                    val rootObj = JSONObject(rawText)
                    TouchControlsConverter.detectFormat(rootObj, fromZip = false) == SourceLauncherFormat.DIAMOND_NATIVE &&
                        (rootObj.optJSONArray("buttons") != null || rootObj.optJSONArray("joysticks") != null)
                }.getOrDefault(false)
            }

            if (isNativeJson) {
                val rawText = rawBytes.toString(StandardCharsets.UTF_8).trim().removePrefix("\uFEFF")
                val rootObj = JSONObject(rawText)
                val buttonsArr = rootObj.optJSONArray("buttons")
                val joysticksArr = rootObj.optJSONArray("joysticks")
                if ((buttonsArr == null || buttonsArr.length() == 0) && (joysticksArr == null || joysticksArr.length() == 0)) {
                    throw IllegalArgumentException("Invalid controls JSON: no buttons or joysticks defined.")
                }
                val parsed = parseLayoutFromJsonText(rawText, fallbackName)
                if (parsed.buttons.isEmpty() && parsed.joysticks.isEmpty()) {
                    throw IllegalArgumentException("Invalid controls JSON: no valid button or joystick entries.")
                }
                val rawName = parsed.name.trim().ifBlank { fallbackName }
                val finalName = if (rawName.equals(DEFAULT_LAYOUT_NAME, ignoreCase = true)) {
                    "$DEFAULT_LAYOUT_NAME (Imported)"
                } else {
                    rawName
                }
                val seenIds = HashSet<String>()
                val validatedButtons = parsed.buttons.map { btn ->
                    val uniqueId = if (btn.id.isNotBlank() && seenIds.add(btn.id)) {
                        btn.id
                    } else {
                        val fresh = UUID.randomUUID().toString()
                        seenIds.add(fresh)
                        fresh
                    }
                    btn.copy(
                        id = uniqueId,
                        text = btn.text.ifBlank { "BTN" },
                        slots = btn.normalizedSlots(),
                    )
                }
                val validatedJoysticks = parsed.joysticks.map { joy ->
                    val uniqueId = if (joy.id.isNotBlank() && seenIds.add(joy.id)) {
                        joy.id
                    } else {
                        val fresh = UUID.randomUUID().toString()
                        seenIds.add(fresh)
                        fresh
                    }
                    joy.copy(id = uniqueId)
                }
                val finalized = parsed.copy(
                    name = finalName,
                    isDefault = false,
                    buttons = validatedButtons,
                    joysticks = validatedJoysticks,
                )
                val targetFile = layoutFile(context, finalName)
                saveLayoutToFile(targetFile, finalized, userModified = false)
                val currentGlobal = loadGlobalSettings(context)
                saveGlobalSettings(context, currentGlobal.copy(activeLayoutName = finalName))
                finalName
            } else {
                val dm = context.resources.displayMetrics
                val density = dm.density.takeIf { it > 0.1f } ?: 2.0f
                val landscapeWidthDp = (maxOf(dm.widthPixels, dm.heightPixels) / density).coerceAtLeast(320f)
                val landscapeHeightDp = (minOf(dm.widthPixels, dm.heightPixels) / density).coerceAtLeast(240f)
                val options = ConverterOptions(
                    screenWidthDp = landscapeWidthDp,
                    screenHeightDp = landscapeHeightDp,
                    density = density,
                )
                val report = TouchControlsConverter.convertBytes(rawBytes, fallbackName, options)
                if (report.layout.buttons.isEmpty() && report.layout.joysticks.isEmpty()) {
                    throw IllegalArgumentException("Converted controls layout contains no valid buttons or joysticks.")
                }
                val saved = saveConvertedLayout(
                    context = context,
                    report = report,
                    customName = report.layout.name,
                    customAuthor = report.layout.author,
                    setActive = true,
                )
                saved.name
            }
        }
    }

    fun saveConvertedLayout(
        context: Context,
        report: ConversionReport,
        customName: String,
        customAuthor: String,
        setActive: Boolean,
    ): TouchControlLayout {
        ensureInitialized(context)
        val rawName = customName.trim().ifBlank { report.layout.name.trim().ifBlank { "Converted Controls" } }
        val finalName = if (rawName.equals(DEFAULT_LAYOUT_NAME, ignoreCase = true)) {
            "$DEFAULT_LAYOUT_NAME (Converted)"
        } else {
            rawName
        }
        val finalAuthor = customAuthor.trim().ifBlank {
            report.layout.author.trim().ifBlank { DEFAULT_AUTHOR }
        }
        val seenIds = HashSet<String>()
        val validatedButtons = report.layout.buttons.map { btn ->
            val uniqueId = if (btn.id.isNotBlank() && seenIds.add(btn.id)) {
                btn.id
            } else {
                val fresh = UUID.randomUUID().toString()
                seenIds.add(fresh)
                fresh
            }
            btn.copy(
                id = uniqueId,
                text = btn.text.ifBlank { "BTN" },
                slots = btn.normalizedSlots(),
            )
        }
        val validatedJoysticks = report.layout.joysticks.map { joy ->
            val uniqueId = if (joy.id.isNotBlank() && seenIds.add(joy.id)) {
                joy.id
            } else {
                val fresh = UUID.randomUUID().toString()
                seenIds.add(fresh)
                fresh
            }
            joy.copy(id = uniqueId)
        }
        val finalized = report.layout.copy(
            name = finalName,
            author = finalAuthor,
            version = CURRENT_SCHEMA_VERSION,
            isDefault = false,
            buttons = validatedButtons,
            joysticks = validatedJoysticks,
        )
        val targetFile = layoutFile(context, finalName)
        saveLayoutToFile(targetFile, finalized, userModified = false)
        if (setActive) {
            val currentGlobal = loadGlobalSettings(context)
            saveGlobalSettings(context, currentGlobal.copy(activeLayoutName = finalName))
        }
        return finalized
    }

    fun exportLayoutToUri(context: Context, layoutName: String, uri: Uri): Result<Unit> {
        return runCatching {
            ensureInitialized(context)
            val layout = loadLayout(context, layoutName)
            val formattedJson = serializeLayoutToJson(layout, userModified = false)
            val outStream = context.contentResolver.openOutputStream(uri, "wt")
                ?: context.contentResolver.openOutputStream(uri)
                ?: throw IllegalStateException("Unable to open destination file for writing.")
            outStream.use { stream ->
                stream.write(formattedJson.toByteArray(StandardCharsets.UTF_8))
                stream.flush()
            }
        }
    }

    private fun serializeLayoutToJson(layout: TouchControlLayout, userModified: Boolean = false): String {
        val root = JSONObject().apply {
            put("schemaVersion", CURRENT_SCHEMA_VERSION)
            put("name", layout.name)
            put("author", layout.author)
            put("isDefault", layout.isDefault)
            if (userModified) {
                put("userModified", true)
            }
            val arr = JSONArray()
            layout.buttons.forEach { btn ->
                val obj = JSONObject().apply {
                    put("id", btn.id)
                    put("text", btn.text)
                    put("normX", btn.normX.toDouble())
                    put("normY", btn.normY.toDouble())
                    put("widthDp", btn.widthDp.toDouble())
                    put("heightDp", btn.heightDp.toDouble())
                    put("linkDimensions", btn.linkDimensions)
                    put("opacityPercent", btn.opacityPercent)
                    put("toggleable", btn.toggleable)
                    put("swipe", btn.swipe)
                    put("passThrough", btn.passThrough)
                    put("bgColorHex", btn.bgColorHex)
                    put("bgTransparencyPercent", btn.bgTransparencyPercent)
                    put("strokeEnabled", btn.strokeEnabled)
                    put("strokeThicknessPercent", btn.strokeThicknessPercent)
                    put("strokeMarginX", btn.strokeMarginX.toDouble())
                    put("strokeMarginY", btn.strokeMarginY.toDouble())
                    put("strokeColorHex", btn.strokeColorHex)
                    put("strokeTransparencyPercent", btn.strokeTransparencyPercent)
                    put("shapePreset", btn.shapePreset.name)
                    put("cornerTopLeftPercent", btn.cornerTopLeftPercent)
                    put("cornerTopRightPercent", btn.cornerTopRightPercent)
                    put("cornerBottomRightPercent", btn.cornerBottomRightPercent)
                    put("cornerBottomLeftPercent", btn.cornerBottomLeftPercent)
                    put("textColorHex", btn.textColorHex)
                    put("textOpacityPercent", btn.textOpacityPercent)
                    put("visibilityMode", btn.visibilityMode.name)
                    put("textSizeSp", btn.textSizeSp.toDouble())
                    val slotsArr = JSONArray()
                    btn.normalizedSlots().forEach { slot ->
                        slotsArr.put(
                            JSONObject().apply {
                                put("type", slot.type.name)
                                put("value", slot.value)
                                put("label", slot.label)
                            },
                        )
                    }
                    put("slots", slotsArr)
                }
                arr.put(obj)
            }
            put("buttons", arr)
            val joyArr = JSONArray()
            layout.joysticks.forEach { joy ->
                val jObj = JSONObject().apply {
                    put("id", joy.id)
                    put("normX", joy.normX.toDouble())
                    put("normY", joy.normY.toDouble())
                    put("sizeDp", joy.sizeDp.toDouble())
                    put("knobScale", joy.knobScale.toDouble())
                    put("deadzoneFraction", joy.deadzoneFraction.toDouble())
                    put("forwardSprintLock", joy.forwardSprintLock)
                    put("sprintLockThreshold", joy.sprintLockThreshold.toDouble())
                    put("opacityPercent", joy.opacityPercent)
                    put("bgColorHex", joy.bgColorHex)
                    put("strokeColorHex", joy.strokeColorHex)
                    put("knobColorHex", joy.knobColorHex)
                    put("visibilityMode", joy.visibilityMode.name)
                }
                joyArr.put(jObj)
            }
            put("joysticks", joyArr)
        }
        return root.toString(2)
    }

    fun saveLayoutToFile(file: File, layout: TouchControlLayout, userModified: Boolean = false) {
        val formatted = serializeLayoutToJson(layout, userModified)
        file.parentFile?.mkdirs()
        val tmp = File(file.parentFile, "${file.name}.tmp")
        tmp.writeText(formatted)
        if (!tmp.renameTo(file)) {
            file.writeText(formatted)
            tmp.delete()
        }
    }

    fun parseLayoutFromFile(file: File): TouchControlLayout {
        return parseLayoutFromJsonText(file.readText(), file.nameWithoutExtension)
    }

    private fun parseLayoutFromJsonText(jsonText: String, fallbackName: String): TouchControlLayout {
        val root = JSONObject(jsonText)
        val name = root.optString("name", fallbackName)
        val isDef = name.equals(DEFAULT_LAYOUT_NAME, ignoreCase = true) || root.optBoolean("isDefault", false)
        val author = if (isDef) DEFAULT_AUTHOR else root.optString("author", DEFAULT_AUTHOR)
        val buttonsArr = root.optJSONArray("buttons") ?: JSONArray()
        val buttons = mutableListOf<TouchButtonElement>()
        for (i in 0 until buttonsArr.length()) {
            val b = buttonsArr.optJSONObject(i) ?: continue
            val slotsArr = b.optJSONArray("slots") ?: JSONArray()
            val slots = mutableListOf<ControlEventSlot>()
            for (s in 0 until minOf(4, slotsArr.length())) {
                val sObj = slotsArr.optJSONObject(s)
                if (sObj != null) {
                    val type = runCatching {
                        ControlEventType.valueOf(sObj.optString("type", "NONE").uppercase())
                    }.getOrDefault(ControlEventType.NONE)
                    val value = sObj.optString("value", "")
                    val label = sObj.optString("label", value.uppercase().ifBlank { "NONE" })
                    slots.add(ControlEventSlot(type, value, label))
                }
            }
            while (slots.size < 4) slots.add(ControlEventSlot())
            val preset = runCatching {
                ButtonShapePreset.valueOf(b.optString("shapePreset", "ROUNDED").uppercase())
            }.getOrDefault(ButtonShapePreset.ROUNDED)
            val rawText = b.optString("text", "BTN")
            val finalText = if (isDef && rawText.equals("Left", ignoreCase = true)) "PRI" else rawText
            buttons.add(
                TouchButtonElement(
                    id = b.optString("id", UUID.randomUUID().toString()),
                    text = finalText,
                    normX = b.optDouble("normX", 0.5).toFloat().coerceIn(0.0f, 1.0f),
                    normY = b.optDouble("normY", 0.5).toFloat().coerceIn(0.0f, 1.0f),
                    widthDp = b.optDouble("widthDp", 52.0).toFloat().coerceIn(24f, 260f),
                    heightDp = b.optDouble("heightDp", 52.0).toFloat().coerceIn(24f, 260f),
                    linkDimensions = b.optBoolean("linkDimensions", true),
                    opacityPercent = b.optInt("opacityPercent", 85).coerceIn(1, 100),
                    slots = slots,
                    toggleable = b.optBoolean("toggleable", false),
                    swipe = b.optBoolean("swipe", false),
                    passThrough = b.optBoolean("passThrough", false),
                    bgColorHex = if (isDef || root.optInt("schemaVersion", 0) < CURRENT_SCHEMA_VERSION) migrateLegacyColorHex(b.optString("bgColorHex", "#080808"), "#080808") else b.optString("bgColorHex", "#080808"),
                    bgTransparencyPercent = b.optInt("bgTransparencyPercent", 30).coerceIn(0, 100),
                    strokeEnabled = b.optBoolean("strokeEnabled", true),
                    strokeThicknessPercent = b.optInt("strokeThicknessPercent", 22).coerceIn(1, 100),
                    strokeMarginX = b.optDouble("strokeMarginX", 0.0).toFloat().coerceIn(-24f, 24f),
                    strokeMarginY = b.optDouble("strokeMarginY", 0.0).toFloat().coerceIn(-24f, 24f),
                    strokeColorHex = if (isDef || root.optInt("schemaVersion", 0) < CURRENT_SCHEMA_VERSION) migrateLegacyColorHex(b.optString("strokeColorHex", "#CCCCCC"), "#CCCCCC") else b.optString("strokeColorHex", "#CCCCCC"),
                    strokeTransparencyPercent = b.optInt("strokeTransparencyPercent", 20).coerceIn(1, 100),
                    shapePreset = preset,
                    cornerTopLeftPercent = b.optInt("cornerTopLeftPercent", 28).coerceIn(0, 100),
                    cornerTopRightPercent = b.optInt("cornerTopRightPercent", 28).coerceIn(0, 100),
                    cornerBottomRightPercent = b.optInt("cornerBottomRightPercent", 28).coerceIn(0, 100),
                    cornerBottomLeftPercent = b.optInt("cornerBottomLeftPercent", 28).coerceIn(0, 100),
                    textColorHex = if (isDef || root.optInt("schemaVersion", 0) < CURRENT_SCHEMA_VERSION) migrateLegacyColorHex(b.optString("textColorHex", "#F5F5F5"), "#F5F5F5") else b.optString("textColorHex", "#F5F5F5"),
                    textOpacityPercent = b.optInt("textOpacityPercent", 100).coerceIn(1, 100),
                            visibilityMode = runCatching {
                                ButtonVisibilityMode.valueOf(b.optString("visibilityMode", ButtonVisibilityMode.ALWAYS.name))
                            }.getOrDefault(ButtonVisibilityMode.ALWAYS),
                            textSizeSp = b.optDouble("textSizeSp", 11.0).toFloat().coerceIn(7f, 24f),
                ),
            )
        }
        val hasHudToggle = buttons.any { btn ->
            btn.normalizedSlots().any { it.value.equals("toggle_hud_controls", ignoreCase = true) }
        }
        if (isDef && !hasHudToggle) {
            buttons.add(buildDefaultHudButton())
        }
        val joysticksArr = root.optJSONArray("joysticks") ?: JSONArray()
        val joysticks = mutableListOf<TouchJoystickElement>()
        for (i in 0 until joysticksArr.length()) {
            val j = joysticksArr.optJSONObject(i) ?: continue
            joysticks.add(
                TouchJoystickElement(
                    id = j.optString("id", UUID.randomUUID().toString()).ifBlank { UUID.randomUUID().toString() },
                    normX = j.optDouble("normX", 0.16).toFloat().coerceIn(0.0f, 1.0f),
                    normY = j.optDouble("normY", 0.72).toFloat().coerceIn(0.0f, 1.0f),
                    sizeDp = j.optDouble("sizeDp", 132.0).toFloat().coerceIn(64f, 280f),
                    knobScale = j.optDouble("knobScale", 0.38).toFloat().coerceIn(0.15f, 0.75f),
                    deadzoneFraction = j.optDouble("deadzoneFraction", 0.18).toFloat().coerceIn(0.02f, 0.6f),
                    forwardSprintLock = j.optBoolean("forwardSprintLock", true),
                    sprintLockThreshold = j.optDouble("sprintLockThreshold", 1.12).toFloat().coerceIn(0.75f, 2.0f),
                    opacityPercent = j.optInt("opacityPercent", 85).coerceIn(1, 100),
                    bgColorHex = if (isDef || root.optInt("schemaVersion", 0) < CURRENT_SCHEMA_VERSION) migrateLegacyColorHex(j.optString("bgColorHex", "#59080808"), "#59080808") else j.optString("bgColorHex", "#59080808").ifBlank { "#59080808" },
                    strokeColorHex = if (isDef || root.optInt("schemaVersion", 0) < CURRENT_SCHEMA_VERSION) migrateLegacyColorHex(j.optString("strokeColorHex", "#CCD0D0D0"), "#CCD0D0D0") else j.optString("strokeColorHex", "#CCD0D0D0").ifBlank { "#CCD0D0D0" },
                    knobColorHex = if (isDef || root.optInt("schemaVersion", 0) < CURRENT_SCHEMA_VERSION) migrateLegacyColorHex(j.optString("knobColorHex", "#E6FFFFFF"), "#E6FFFFFF") else j.optString("knobColorHex", "#E6FFFFFF").ifBlank { "#E6FFFFFF" },
                    visibilityMode = runCatching {
                        ButtonVisibilityMode.valueOf(j.optString("visibilityMode", ButtonVisibilityMode.IN_GAME.name).uppercase())
                    }.getOrDefault(ButtonVisibilityMode.IN_GAME),
                ),
            )
        }
        return TouchControlLayout(
            name = if (isDef) DEFAULT_LAYOUT_NAME else name,
            author = author,
            version = root.optInt("schemaVersion", CURRENT_SCHEMA_VERSION),
            isDefault = isDef,
            buttons = buttons,
            joysticks = joysticks,
        )
    }

    fun buildAiGuideMarkdown(): String = buildString {
        appendLine("# Diamond Launcher - Touch Controls JSON Schema & AI Generation Guide")
        appendLine()
        appendLine("Feed this markdown file to any AI assistant (ChatGPT, Claude, Gemini, Codex) to generate or customize touch control layouts for Diamond Launcher (Minecraft 26.3).")
        appendLine()
        appendLine("## 1. Where Control Files Live (SAF Accessible)")
        appendLine("All touch control layouts are stored as `.json` files inside:")
        appendLine("`Diamond Launcher > Touch_Controls/<Layout Name>.json`")
        appendLine("You can access this folder directly in Google Files under the Diamond Launcher storage root.")
        appendLine("- `Default Control.json` is auto-generated on startup and protected from overwrite.")
        appendLine("- Custom layouts must have a unique `name` and matching `<name>.json` filename.")
        appendLine()
        appendLine("## 2. Coordinate & Sizing Rules")
        appendLine("- `normX`: Horizontal anchor from `0.01` (left edge) to `0.99` (right edge) in landscape orientation.")
        appendLine("- `normY`: Vertical anchor from `0.01` (top edge) to `0.99` (bottom edge) in landscape orientation.")
        appendLine("- `widthDp` & `heightDp`: Size in dp (`24.0` to `220.0`). When `linkDimensions` is `true`, width and height scale together.")
        appendLine("- Every button MUST have a unique `id` UUID so multi-touch clicks remain 100% independent.")
        appendLine()
        appendLine("## 3. Event Slots (SLOT 1 -> SLOT 2 -> SLOT 3 -> SLOT 4)")
        appendLine("Each button has 4 ordered event slots in `slots` (`type`: `KEYBOARD`, `MOUSE`, `SPECIAL`, or `NONE`):")
        appendLine("- Keyboard values: `a`..`z`, `0`..`9`, `f1`..`f12`, `space`, `lshift`, `rshift`, `lctrl`, `rctrl`, `lalt`, `ralt`, `tab`, `escape`, `enter`, `backspace`, `capslock`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`, `slash`, `minus`, `equal`, `bracketleft`, `bracketright`, `backslash`, `semicolon`, `quote`, `backquote`, `comma`, `period`.")
        appendLine("- Mouse values: `mouse_left` (PRI), `mouse_right` (SEC), `mouse_middle`, `scroll_up`, `scroll_down`, `toggle_mouse`.")
        appendLine("- Special values (`type: SPECIAL`): `toggle_mouse` (turns virtual mouse cursor ON/OFF), `toggle_hud_controls` (hides/shows touch buttons), `toggle_ime` (opens/closes Android keyboard), `chat_slash` (opens `/` command), `drop_stack` (Ctrl+Q full stack drop), `swap_offhand` (Key F), `hotbar_next`, `hotbar_prev`, `screenshot` (F2), `toggle_perspective` (F5), `toggle_debug` (F3).")
        appendLine()
        appendLine("## 4. Behavioral & Appearance Fields")
        appendLine("- `toggleable`: `true` latches ON/OFF on tap (default `true` for SNEAK, MOUSE, HUD).")
        appendLine("- `swipe`: `true` allows sliding finger across swipe buttons to trigger them without moving camera.")
        appendLine("- `passThrough`: `true` triggers button AND passes touch drag to game camera (default `true` for JUMP).")
        appendLine("- `shapePreset`: `ROUNDED`, `SQUIRCLE`, `PILL`, `SHARP`, or `CUT_CORNER` with `cornerTopLeftPercent`, `cornerTopRightPercent`, `cornerBottomRightPercent`, `cornerBottomLeftPercent` (`0..100`).")
        appendLine("- `bgColorHex`, `bgTransparencyPercent` (`0..100`), `strokeEnabled`, `strokeThicknessPercent` (`1..100`), `strokeMarginX`, `strokeMarginY`, `strokeColorHex`, `strokeTransparencyPercent` (`1..100`), `textColorHex`, `textOpacityPercent` (`1..100`).")
    }
}
