package com.logosforgestudios.diamond.input

import android.content.Context
import android.view.KeyEvent
import android.view.MotionEvent
import org.json.JSONObject

enum class GamepadAction(
    val id: String,
    val label: String,
    val category: String,
    val hudTipLabel: String,
) {
    ATTACK("attack", "Attack / Mine", "Combat & World", "Mine"),
    USE("use", "Use / Place Block", "Combat & World", "Use"),
    JUMP("jump", "Jump / Fly Up", "Movement", "Jump"),
    SNEAK("sneak", "Sneak / Crouch", "Movement", "Sneak"),
    SPRINT("sprint", "Sprint", "Movement", "Sprint"),
    INVENTORY("inventory", "Open Inventory", "Inventory & Items", "Inventory"),
    DROP("drop", "Drop Item", "Inventory & Items", "Drop"),
    HOTBAR_PREV("hotbar_prev", "Previous Hotbar Slot", "Inventory & Items", "Hotbar -"),
    HOTBAR_NEXT("hotbar_next", "Next Hotbar Slot", "Inventory & Items", "Hotbar +"),
    SWAP_OFFHAND("swap_offhand", "Swap Offhand", "Inventory & Items", "Offhand"),
    PICK_BLOCK("pick_block", "Pick Block", "Combat & World", "Pick"),
    CHAT("chat", "Open Chat", "Interface", "Chat"),
    PAUSE("pause", "Pause / Back", "Interface", "Menu"),
    PERSPECTIVE("perspective", "Toggle Camera View", "Camera & HUD", "Camera"),
    PLAYER_LIST("player_list", "Player List (Tab)", "Interface", "Players"),
    DEBUG_F3("debug_f3", "Debug Overlay (F3)", "Camera & HUD", "Debug"),
    SCREENSHOT("screenshot", "Take Screenshot (F2)", "Camera & HUD", "Photo"),
    CURSOR_CLICK("cursor_click", "Menu Select / Left Click", "Menu Cursor", "Select"),
    CURSOR_RIGHT_CLICK("cursor_right_click", "Menu Split / Right Click", "Menu Cursor", "Split"),
    CURSOR_QUICK_MOVE("cursor_quick_move", "Menu Quick Move (Shift+Click)", "Menu Cursor", "Quick Move"),
}

sealed class GamepadBinding {
    data class Button(val keyCode: Int) : GamepadBinding()
    data class Axis(
        val axis: Int,
        val positive: Boolean = true,
        val threshold: Float = 0.45f,
    ) : GamepadBinding()

    fun toJson(): JSONObject = when (this) {
        is Button -> JSONObject().apply {
            put("type", "button")
            put("keyCode", keyCode)
        }
        is Axis -> JSONObject().apply {
            put("type", "axis")
            put("axis", axis)
            put("positive", positive)
            put("threshold", threshold.toDouble())
        }
    }

    fun formatLabel(family: ControllerFamily): String = when (this) {
        is Button -> formatKeyCodeLabel(keyCode, family)
        is Axis -> formatAxisLabel(axis, positive, family)
    }

    companion object {
        fun fromJson(obj: JSONObject?): GamepadBinding? {
            if (obj == null) return null
            return when (obj.optString("type")) {
                "button" -> {
                    val code = obj.optInt("keyCode", -1)
                    if (code > 0) Button(code) else null
                }
                "axis" -> {
                    val axis = obj.optInt("axis", -1)
                    if (axis >= 0) {
                        Axis(
                            axis = axis,
                            positive = obj.optBoolean("positive", true),
                            threshold = obj.optDouble("threshold", 0.45).toFloat().coerceIn(0.15f, 0.95f),
                        )
                    } else {
                        null
                    }
                }
                else -> null
            }
        }

        fun formatKeyCodeLabel(keyCode: Int, family: ControllerFamily): String = when (keyCode) {
            KeyEvent.KEYCODE_BUTTON_A -> when (family) {
                ControllerFamily.PLAYSTATION -> "Cross"
                ControllerFamily.NINTENDO -> "B"
                else -> "A"
            }
            KeyEvent.KEYCODE_BUTTON_B -> when (family) {
                ControllerFamily.PLAYSTATION -> "Circle"
                ControllerFamily.NINTENDO -> "A"
                else -> "B"
            }
            KeyEvent.KEYCODE_BUTTON_X -> when (family) {
                ControllerFamily.PLAYSTATION -> "Square"
                ControllerFamily.NINTENDO -> "Y"
                else -> "X"
            }
            KeyEvent.KEYCODE_BUTTON_Y -> when (family) {
                ControllerFamily.PLAYSTATION -> "Triangle"
                ControllerFamily.NINTENDO -> "X"
                else -> "Y"
            }
            KeyEvent.KEYCODE_BUTTON_L1 -> when (family) {
                ControllerFamily.PLAYSTATION -> "L1"
                ControllerFamily.NINTENDO -> "L"
                else -> "LB"
            }
            KeyEvent.KEYCODE_BUTTON_R1 -> when (family) {
                ControllerFamily.PLAYSTATION -> "R1"
                ControllerFamily.NINTENDO -> "R"
                else -> "RB"
            }
            KeyEvent.KEYCODE_BUTTON_L2 -> when (family) {
                ControllerFamily.PLAYSTATION -> "L2"
                ControllerFamily.NINTENDO -> "ZL"
                else -> "LT"
            }
            KeyEvent.KEYCODE_BUTTON_R2 -> when (family) {
                ControllerFamily.PLAYSTATION -> "R2"
                ControllerFamily.NINTENDO -> "ZR"
                else -> "RT"
            }
            KeyEvent.KEYCODE_BUTTON_THUMBL -> if (family == ControllerFamily.PLAYSTATION) "L3" else "LS"
            KeyEvent.KEYCODE_BUTTON_THUMBR -> if (family == ControllerFamily.PLAYSTATION) "R3" else "RS"
            KeyEvent.KEYCODE_BUTTON_START -> when (family) {
                ControllerFamily.PLAYSTATION -> "Options"
                ControllerFamily.NINTENDO -> "+"
                else -> "Menu"
            }
            KeyEvent.KEYCODE_BUTTON_SELECT -> when (family) {
                ControllerFamily.PLAYSTATION -> "Share"
                ControllerFamily.NINTENDO -> "-"
                else -> "View"
            }
            KeyEvent.KEYCODE_DPAD_UP -> "D-Up"
            KeyEvent.KEYCODE_DPAD_DOWN -> "D-Down"
            KeyEvent.KEYCODE_DPAD_LEFT -> "D-Left"
            KeyEvent.KEYCODE_DPAD_RIGHT -> "D-Right"
            KeyEvent.KEYCODE_BUTTON_C -> "C"
            KeyEvent.KEYCODE_BUTTON_Z -> "Z"
            else -> KeyEvent.keyCodeToString(keyCode).removePrefix("KEYCODE_").replace("BUTTON_", "Btn ")
        }

        fun formatAxisLabel(axis: Int, positive: Boolean, family: ControllerFamily): String = when (axis) {
            MotionEvent.AXIS_LTRIGGER, MotionEvent.AXIS_BRAKE -> when (family) {
                ControllerFamily.PLAYSTATION -> "L2"
                ControllerFamily.NINTENDO -> "ZL"
                else -> "LT"
            }
            MotionEvent.AXIS_RTRIGGER, MotionEvent.AXIS_GAS -> when (family) {
                ControllerFamily.PLAYSTATION -> "R2"
                ControllerFamily.NINTENDO -> "ZR"
                else -> "RT"
            }
            MotionEvent.AXIS_HAT_X -> if (positive) "D-Right" else "D-Left"
            MotionEvent.AXIS_HAT_Y -> if (positive) "D-Down" else "D-Up"
            MotionEvent.AXIS_X -> if (positive) "LS Right" else "LS Left"
            MotionEvent.AXIS_Y -> if (positive) "LS Down" else "LS Up"
            MotionEvent.AXIS_Z -> if (positive) "RS Right" else "RS Left"
            MotionEvent.AXIS_RZ -> if (positive) "RS Down" else "RS Up"
            else -> {
                val raw = MotionEvent.axisToString(axis).removePrefix("AXIS_")
                if (positive) "$raw+" else "$raw-"
            }
        }
    }
}

data class GamepadCalibration(
    val profileKey: String = "default",
    val deviceName: String = "",
    val calibrated: Boolean = false,
    val skipped: Boolean = false,
    val lxCenter: Float = 0f,
    val lyCenter: Float = 0f,
    val rxCenter: Float = 0f,
    val ryCenter: Float = 0f,
    val lDeadzone: Float = 0.16f,
    val rDeadzone: Float = 0.16f,
    val lTriggerAxis: Int = MotionEvent.AXIS_LTRIGGER,
    val rTriggerAxis: Int = MotionEvent.AXIS_RTRIGGER,
    val lTriggerRest: Float = 0f,
    val rTriggerRest: Float = 0f,
    val rStickXAxis: Int = MotionEvent.AXIS_Z,
    val rStickYAxis: Int = MotionEvent.AXIS_RZ,
) {
    fun toJson(): JSONObject = JSONObject().apply {
        put("profileKey", profileKey)
        put("deviceName", deviceName)
        put("calibrated", calibrated)
        put("skipped", skipped)
        put("lxCenter", lxCenter.toDouble())
        put("lyCenter", lyCenter.toDouble())
        put("rxCenter", rxCenter.toDouble())
        put("ryCenter", ryCenter.toDouble())
        put("lDeadzone", lDeadzone.toDouble())
        put("rDeadzone", rDeadzone.toDouble())
        put("lTriggerAxis", lTriggerAxis)
        put("rTriggerAxis", rTriggerAxis)
        put("lTriggerRest", lTriggerRest.toDouble())
        put("rTriggerRest", rTriggerRest.toDouble())
        put("rStickXAxis", rStickXAxis)
        put("rStickYAxis", rStickYAxis)
    }

    companion object {
        fun fromJson(obj: JSONObject?): GamepadCalibration {
            if (obj == null) return GamepadCalibration()
            return GamepadCalibration(
                profileKey = obj.optString("profileKey", "default"),
                deviceName = obj.optString("deviceName", ""),
                calibrated = obj.optBoolean("calibrated", false),
                skipped = obj.optBoolean("skipped", false),
                lxCenter = obj.optDouble("lxCenter", 0.0).toFloat(),
                lyCenter = obj.optDouble("lyCenter", 0.0).toFloat(),
                rxCenter = obj.optDouble("rxCenter", 0.0).toFloat(),
                ryCenter = obj.optDouble("ryCenter", 0.0).toFloat(),
                lDeadzone = obj.optDouble("lDeadzone", 0.16).toFloat().coerceIn(0.05f, 0.45f),
                rDeadzone = obj.optDouble("rDeadzone", 0.16).toFloat().coerceIn(0.05f, 0.45f),
                lTriggerAxis = obj.optInt("lTriggerAxis", MotionEvent.AXIS_LTRIGGER),
                rTriggerAxis = obj.optInt("rTriggerAxis", MotionEvent.AXIS_RTRIGGER),
                lTriggerRest = obj.optDouble("lTriggerRest", 0.0).toFloat(),
                rTriggerRest = obj.optDouble("rTriggerRest", 0.0).toFloat(),
                rStickXAxis = obj.optInt("rStickXAxis", MotionEvent.AXIS_Z),
                rStickYAxis = obj.optInt("rStickYAxis", MotionEvent.AXIS_RZ),
            )
        }
    }
}

enum class GlyphStyleOption(val id: String, val label: String) {
    AUTO("auto", "Auto Detect"),
    XBOX("xbox", "Xbox (A/B/X/Y)"),
    PLAYSTATION("playstation", "PlayStation (Cross/Circle)"),
    NINTENDO("nintendo", "Nintendo (B/A/Y/X)"),
    GENERIC("generic", "Generic"),
}

data class GamepadSettings(
    val bindings: Map<GamepadAction, GamepadBinding> = defaultBindings(),
    val lookSensitivityPercent: Int = 100,
    val cursorSpeedPercent: Int = 100,
    val deadzonePercent: Int = 16,
    val invertY: Boolean = false,
    val showHudTips: Boolean = true,
    val autoHideTouchControls: Boolean = true,
    val glyphStyle: GlyphStyleOption = GlyphStyleOption.AUTO,
) {
    fun resolveFamily(detected: ControllerFamily?): ControllerFamily = when (glyphStyle) {
        GlyphStyleOption.AUTO -> detected ?: ControllerFamily.XBOX
        GlyphStyleOption.XBOX -> ControllerFamily.XBOX
        GlyphStyleOption.PLAYSTATION -> ControllerFamily.PLAYSTATION
        GlyphStyleOption.NINTENDO -> ControllerFamily.NINTENDO
        GlyphStyleOption.GENERIC -> ControllerFamily.GENERIC
    }

    companion object {
        fun defaultBindings(): Map<GamepadAction, GamepadBinding> = linkedMapOf(
            GamepadAction.ATTACK to GamepadBinding.Axis(MotionEvent.AXIS_RTRIGGER, true, 0.35f),
            GamepadAction.USE to GamepadBinding.Axis(MotionEvent.AXIS_LTRIGGER, true, 0.35f),
            GamepadAction.JUMP to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_A),
            GamepadAction.SNEAK to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_THUMBR),
            GamepadAction.SPRINT to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_THUMBL),
            GamepadAction.INVENTORY to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_Y),
            GamepadAction.DROP to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_B),
            GamepadAction.HOTBAR_PREV to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_L1),
            GamepadAction.HOTBAR_NEXT to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_R1),
            GamepadAction.SWAP_OFFHAND to GamepadBinding.Axis(MotionEvent.AXIS_HAT_X, false, 0.5f),
            GamepadAction.PICK_BLOCK to GamepadBinding.Axis(MotionEvent.AXIS_HAT_Y, true, 0.5f),
            GamepadAction.CHAT to GamepadBinding.Axis(MotionEvent.AXIS_HAT_X, true, 0.5f),
            GamepadAction.PAUSE to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_START),
            GamepadAction.PERSPECTIVE to GamepadBinding.Axis(MotionEvent.AXIS_HAT_Y, false, 0.5f),
            GamepadAction.PLAYER_LIST to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_SELECT),
            GamepadAction.DEBUG_F3 to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_Z),
            GamepadAction.SCREENSHOT to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_C),
            GamepadAction.CURSOR_CLICK to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_A),
            GamepadAction.CURSOR_RIGHT_CLICK to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_X),
            GamepadAction.CURSOR_QUICK_MOVE to GamepadBinding.Button(KeyEvent.KEYCODE_BUTTON_Y),
        )
    }
}

object GamepadConfigStore {
    private const val PREFS_NAME = "diamond_gamepad_config_v1"
    private const val KEY_SETTINGS = "gamepad_settings_json"
    private const val KEY_CALIBRATIONS = "gamepad_calibrations_json"

    fun loadSettings(context: Context): GamepadSettings {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val raw = prefs.getString(KEY_SETTINGS, null) ?: return GamepadSettings()
        return runCatching {
            val root = JSONObject(raw)
            val defaults = GamepadSettings.defaultBindings().toMutableMap()
            val bObj = root.optJSONObject("bindings")
            if (bObj != null) {
                for (action in GamepadAction.entries) {
                    val parsed = GamepadBinding.fromJson(bObj.optJSONObject(action.id))
                    if (parsed != null) defaults[action] = parsed
                }
            }
            val glyphId = root.optString("glyphStyle", GlyphStyleOption.AUTO.id)
            val glyph = GlyphStyleOption.entries.firstOrNull { it.id == glyphId } ?: GlyphStyleOption.AUTO
            GamepadSettings(
                bindings = defaults,
                lookSensitivityPercent = root.optInt("lookSensitivityPercent", 100).coerceIn(20, 300),
                cursorSpeedPercent = root.optInt("cursorSpeedPercent", 100).coerceIn(30, 250),
                deadzonePercent = root.optInt("deadzonePercent", 16).coerceIn(5, 40),
                invertY = root.optBoolean("invertY", false),
                showHudTips = root.optBoolean("showHudTips", true),
                autoHideTouchControls = root.optBoolean("autoHideTouchControls", true),
                glyphStyle = glyph,
            )
        }.getOrElse { GamepadSettings() }
    }

    fun saveSettings(context: Context, settings: GamepadSettings) {
        val bObj = JSONObject()
        settings.bindings.forEach { (action, binding) ->
            bObj.put(action.id, binding.toJson())
        }
        val root = JSONObject().apply {
            put("bindings", bObj)
            put("lookSensitivityPercent", settings.lookSensitivityPercent)
            put("cursorSpeedPercent", settings.cursorSpeedPercent)
            put("deadzonePercent", settings.deadzonePercent)
            put("invertY", settings.invertY)
            put("showHudTips", settings.showHudTips)
            put("autoHideTouchControls", settings.autoHideTouchControls)
            put("glyphStyle", settings.glyphStyle.id)
        }
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_SETTINGS, root.toString())
            .apply()
    }

    fun loadCalibration(context: Context, profileKey: String): GamepadCalibration? {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val raw = prefs.getString(KEY_CALIBRATIONS, null) ?: return null
        return runCatching {
            val root = JSONObject(raw)
            val entry = root.optJSONObject(profileKey) ?: return null
            GamepadCalibration.fromJson(entry)
        }.getOrNull()
    }

    fun saveCalibration(context: Context, calibration: GamepadCalibration) {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val root = runCatching {
            JSONObject(prefs.getString(KEY_CALIBRATIONS, "{}") ?: "{}")
        }.getOrElse { JSONObject() }
        root.put(calibration.profileKey, calibration.toJson())
        prefs.edit().putString(KEY_CALIBRATIONS, root.toString()).apply()
    }
}
