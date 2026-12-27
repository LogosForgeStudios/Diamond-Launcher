package com.logosforgestudios.diamond.input

import android.content.Context
import android.os.SystemClock
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import com.logosforgestudios.diamond.engine.HorizonNativeBridge
import kotlin.math.abs
import kotlin.math.hypot

class GamepadInputProcessor(
    private val context: Context,
    private val getScreenSize: () -> Pair<Float, Float>,
    private val postKey: (String, Boolean) -> Unit,
    private val postMouseButton: (Int, Boolean) -> Unit,
    private val postCursorDelta: (Float, Float) -> Unit,
    private val postCursorPos: (Float, Float) -> Unit,
    private val postScroll: (Float, Float) -> Unit,
    private val onGamepadActivity: (DetectedGamepad?) -> Unit,
    private val onRequestPauseMenu: () -> Unit,
) {
    private var settings: GamepadSettings = GamepadConfigStore.loadSettings(context)
    private var activeGamepad: DetectedGamepad? = null
    private var activeCalibration: GamepadCalibration = GamepadCalibration()

    private var digitalButtonsMask: Int = 0
    private var hatDpadMask: Int = 0
    private var leftStickX: Float = 0f
    private var leftStickY: Float = 0f
    private var rightStickX: Float = 0f
    private var rightStickY: Float = 0f
    private var leftTriggerAxis: Float = 0f
    private var rightTriggerAxis: Float = 0f
    private var connected: Boolean = false

    fun reloadConfig() {
        settings = GamepadConfigStore.loadSettings(context)
        activeGamepad?.let { gp ->
            activeCalibration = GamepadConfigStore.loadCalibration(context, gp.profileKey)
                ?: GamepadCalibration(profileKey = gp.profileKey, deviceName = gp.name)
        }
        syncSettingsToNative()
    }

    fun setActiveGamepad(gamepad: DetectedGamepad?) {
        activeGamepad = gamepad
        connected = gamepad != null
        if (gamepad != null) {
            activeCalibration = GamepadConfigStore.loadCalibration(context, gamepad.profileKey)
                ?: GamepadCalibration(profileKey = gamepad.profileKey, deviceName = gamepad.name)
            syncSettingsToNative()
            pushStateToNative()
        } else {
            releaseAll()
        }
    }

    fun start() {
        syncSettingsToNative()
        if (connected) {
            pushStateToNative()
        }
    }

    fun stop() {
        releaseAll()
    }

    fun releaseAll() {
        digitalButtonsMask = 0
        hatDpadMask = 0
        leftStickX = 0f
        leftStickY = 0f
        rightStickX = 0f
        rightStickY = 0f
        leftTriggerAxis = 0f
        rightTriggerAxis = 0f
        HorizonNativeBridge.pushGamepadState(
            buttons = 0,
            lx = 0f,
            ly = 0f,
            rx = 0f,
            ry = 0f,
            lt = 0f,
            rt = 0f,
            family = familyCode(),
            connected = false,
        )
    }

    private fun syncSettingsToNative() {
        val lookSens = (settings.lookSensitivityPercent / 200f).coerceIn(0.1f, 3.0f)
        val deadzone = (settings.deadzonePercent / 100f).coerceIn(0.05f, 0.45f)
        val cursorSpeed = (settings.cursorSpeedPercent / 100f).coerceIn(0.3f, 3.0f)
        HorizonNativeBridge.setGamepadSettings(
            lookSensitivity = lookSens,
            invertY = settings.invertY,
            deadzone = deadzone,
            cursorSpeed = cursorSpeed,
        )
    }

    private fun familyCode(): Int = when (settings.resolveFamily(activeGamepad?.family)) {
        ControllerFamily.XBOX -> 1
        ControllerFamily.PLAYSTATION -> 2
        ControllerFamily.NINTENDO -> 3
        ControllerFamily.GENERIC -> 1
    }

    private fun pushStateToNative() {
        val combinedButtons = digitalButtonsMask or hatDpadMask
        val lt = if ((combinedButtons and BIT_LT) != 0) maxOf(leftTriggerAxis, 1f) else leftTriggerAxis
        val rt = if ((combinedButtons and BIT_RT) != 0) maxOf(rightTriggerAxis, 1f) else rightTriggerAxis
        HorizonNativeBridge.pushGamepadState(
            buttons = combinedButtons,
            lx = leftStickX,
            ly = -leftStickY,
            rx = rightStickX,
            ry = -rightStickY,
            lt = lt,
            rt = rt,
            family = familyCode(),
            connected = true,
        )
    }

    fun handleKeyEvent(event: KeyEvent): Boolean {
        if (!HardwareInputDetector.isGamepadKeyEvent(event)) return false
        val action = event.action
        if (action != KeyEvent.ACTION_DOWN && action != KeyEvent.ACTION_UP) return true
        val pressed = action == KeyEvent.ACTION_DOWN
        if (pressed && event.repeatCount > 0) return true

        ensureGamepadFromDevice(event.device)
        val bit = mapKeyCodeToPadBit(event.keyCode)
        if (bit == 0) return false

        connected = true
        if (pressed) {
            digitalButtonsMask = digitalButtonsMask or bit
            onGamepadActivity(activeGamepad)
        } else {
            digitalButtonsMask = digitalButtonsMask and bit.inv()
        }
        pushStateToNative()
        return true
    }

    fun handleMotionEvent(event: MotionEvent): Boolean {
        val src = event.source
        if ((src and InputDevice.SOURCE_JOYSTICK) != InputDevice.SOURCE_JOYSTICK &&
            (src and InputDevice.SOURCE_GAMEPAD) != InputDevice.SOURCE_GAMEPAD &&
            (src and InputDevice.SOURCE_CLASS_JOYSTICK) == 0
        ) {
            return false
        }
        if (event.actionMasked != MotionEvent.ACTION_MOVE) return false

        ensureGamepadFromDevice(event.device)
        val cal = activeCalibration
        val baseDeadzone = (settings.deadzonePercent / 100f).coerceIn(0.05f, 0.45f)
        val lDead = maxOf(baseDeadzone, cal.lDeadzone)
        val rDead = maxOf(baseDeadzone, cal.rDeadzone)

        val lxRaw = event.getAxisValue(MotionEvent.AXIS_X) - cal.lxCenter
        val lyRaw = event.getAxisValue(MotionEvent.AXIS_Y) - cal.lyCenter
        val (lx, ly) = applyRadialDeadzone(lxRaw, lyRaw, lDead)
        leftStickX = lx
        leftStickY = ly

        val rxAxis = cal.rStickXAxis
        val ryAxis = cal.rStickYAxis
        var rxRaw = event.getAxisValue(rxAxis) - cal.rxCenter
        var ryRaw = event.getAxisValue(ryAxis) - cal.ryCenter
        if (rxRaw == 0f && ryRaw == 0f && rxAxis == MotionEvent.AXIS_Z && ryAxis == MotionEvent.AXIS_RZ) {
            val altRx = event.getAxisValue(MotionEvent.AXIS_RX)
            val altRy = event.getAxisValue(MotionEvent.AXIS_RY)
            if (altRx != 0f || altRy != 0f) {
                rxRaw = altRx
                ryRaw = altRy
            }
        }
        val (rx, ry) = applyRadialDeadzone(rxRaw, ryRaw, rDead)
        rightStickX = rx
        rightStickY = ry

        leftTriggerAxis = readTrigger(event, cal.lTriggerAxis, MotionEvent.AXIS_LTRIGGER, MotionEvent.AXIS_BRAKE, cal.lTriggerRest)
        rightTriggerAxis = readTrigger(event, cal.rTriggerAxis, MotionEvent.AXIS_RTRIGGER, MotionEvent.AXIS_GAS, cal.rTriggerRest)

        val hatX = event.getAxisValue(MotionEvent.AXIS_HAT_X)
        val hatY = event.getAxisValue(MotionEvent.AXIS_HAT_Y)
        var newHatMask = 0
        if (hatX < -0.5f) newHatMask = newHatMask or BIT_DPAD_LEFT
        if (hatX > 0.5f) newHatMask = newHatMask or BIT_DPAD_RIGHT
        if (hatY < -0.5f) newHatMask = newHatMask or BIT_DPAD_UP
        if (hatY > 0.5f) newHatMask = newHatMask or BIT_DPAD_DOWN
        hatDpadMask = newHatMask

        connected = true
        if (abs(lx) > 0.05f || abs(ly) > 0.05f || abs(rx) > 0.05f || abs(ry) > 0.05f ||
            leftTriggerAxis > 0.25f || rightTriggerAxis > 0.25f || hatDpadMask != 0
        ) {
            onGamepadActivity(activeGamepad)
        }
        pushStateToNative()
        return true
    }

    private fun ensureGamepadFromDevice(device: InputDevice?) {
        if (device == null) return
        if (activeGamepad != null && activeGamepad?.deviceId == device.id) return
        val name = device.name?.trim().orEmpty().ifBlank { "Controller" }
        val lower = name.lowercase(java.util.Locale.US)
        val gp = DetectedGamepad(
            deviceId = device.id,
            name = name,
            descriptor = device.descriptor.orEmpty(),
            vendorId = device.vendorId,
            productId = device.productId,
            family = HardwareInputDetector.detectControllerFamily(device.vendorId, device.productId, lower),
            supportedAxes = device.motionRanges.map { it.axis }.distinct(),
            hasRumble = false,
        )
        setActiveGamepad(gp)
    }

    private fun mapKeyCodeToPadBit(keyCode: Int): Int = when (keyCode) {
        KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_BUTTON_1, KeyEvent.KEYCODE_DPAD_CENTER -> BIT_SOUTH
        KeyEvent.KEYCODE_BUTTON_B, KeyEvent.KEYCODE_BUTTON_2, KeyEvent.KEYCODE_BACK -> BIT_EAST
        KeyEvent.KEYCODE_BUTTON_X, KeyEvent.KEYCODE_BUTTON_3 -> BIT_WEST
        KeyEvent.KEYCODE_BUTTON_Y, KeyEvent.KEYCODE_BUTTON_4 -> BIT_NORTH
        KeyEvent.KEYCODE_BUTTON_L1, KeyEvent.KEYCODE_BUTTON_5 -> BIT_LB
        KeyEvent.KEYCODE_BUTTON_R1, KeyEvent.KEYCODE_BUTTON_6 -> BIT_RB
        KeyEvent.KEYCODE_BUTTON_L2, KeyEvent.KEYCODE_BUTTON_7 -> BIT_LT
        KeyEvent.KEYCODE_BUTTON_R2, KeyEvent.KEYCODE_BUTTON_8 -> BIT_RT
        KeyEvent.KEYCODE_BUTTON_SELECT, KeyEvent.KEYCODE_BUTTON_9 -> BIT_SELECT
        KeyEvent.KEYCODE_BUTTON_START, KeyEvent.KEYCODE_BUTTON_10, KeyEvent.KEYCODE_MENU -> BIT_START
        KeyEvent.KEYCODE_BUTTON_THUMBL, KeyEvent.KEYCODE_BUTTON_11 -> BIT_LS
        KeyEvent.KEYCODE_BUTTON_THUMBR, KeyEvent.KEYCODE_BUTTON_12 -> BIT_RS
        KeyEvent.KEYCODE_DPAD_UP -> BIT_DPAD_UP
        KeyEvent.KEYCODE_DPAD_DOWN -> BIT_DPAD_DOWN
        KeyEvent.KEYCODE_DPAD_LEFT -> BIT_DPAD_LEFT
        KeyEvent.KEYCODE_DPAD_RIGHT -> BIT_DPAD_RIGHT
        else -> 0
    }

    private fun readTrigger(
        event: MotionEvent,
        calibratedAxis: Int,
        primaryAxis: Int,
        fallbackAxis: Int,
        restValue: Float,
    ): Float {
        var v = event.getAxisValue(calibratedAxis)
        if (v == 0f && calibratedAxis != primaryAxis) {
            v = event.getAxisValue(primaryAxis)
        }
        if (v == 0f) {
            val fb = event.getAxisValue(fallbackAxis)
            if (fb > 0f) v = fb
        }
        return if (restValue < -0.5f) {
            ((v - restValue) / (1f - restValue).coerceAtLeast(0.1f)).coerceIn(0f, 1f)
        } else {
            v.coerceIn(0f, 1f)
        }
    }

    private fun applyRadialDeadzone(x: Float, y: Float, deadzone: Float): Pair<Float, Float> {
        val mag = hypot(x.toDouble(), y.toDouble()).toFloat()
        if (mag <= deadzone) return 0f to 0f
        val norm = ((mag - deadzone) / (1f - deadzone).coerceAtLeast(0.05f)).coerceIn(0f, 1f)
        val scale = norm / mag
        return (x * scale) to (y * scale)
    }

    fun getLastFrameTimestampMs(): Long = SystemClock.uptimeMillis()

    companion object {
        private const val BIT_SOUTH = 1 shl 0
        private const val BIT_EAST = 1 shl 1
        private const val BIT_WEST = 1 shl 2
        private const val BIT_NORTH = 1 shl 3
        private const val BIT_LB = 1 shl 4
        private const val BIT_RB = 1 shl 5
        private const val BIT_LT = 1 shl 6
        private const val BIT_RT = 1 shl 7
        private const val BIT_SELECT = 1 shl 8
        private const val BIT_START = 1 shl 9
        private const val BIT_LS = 1 shl 10
        private const val BIT_RS = 1 shl 11
        private const val BIT_DPAD_UP = 1 shl 12
        private const val BIT_DPAD_DOWN = 1 shl 13
        private const val BIT_DPAD_LEFT = 1 shl 14
        private const val BIT_DPAD_RIGHT = 1 shl 15
    }
}
