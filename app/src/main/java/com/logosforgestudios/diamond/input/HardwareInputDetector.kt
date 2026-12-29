package com.logosforgestudios.diamond.input

import android.content.Context
import android.hardware.input.InputManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.util.Locale

enum class ControllerFamily(val displayName: String) {
    XBOX("Xbox"),
    PLAYSTATION("PlayStation"),
    NINTENDO("Nintendo"),
    GENERIC("Generic Gamepad"),
}

data class DetectedGamepad(
    val deviceId: Int,
    val name: String,
    val descriptor: String,
    val vendorId: Int,
    val productId: Int,
    val family: ControllerFamily,
    val supportedAxes: List<Int>,
    val hasRumble: Boolean,
) {
    val profileKey: String
        get() = if (descriptor.isNotBlank()) descriptor else "${vendorId}:${productId}:${name}"
}

data class ConnectedHardwareState(
    val keyboardNames: List<String> = emptyList(),
    val mouseNames: List<String> = emptyList(),
    val gamepads: List<DetectedGamepad> = emptyList(),
) {
    val hasKeyboard: Boolean get() = keyboardNames.isNotEmpty()
    val hasMouse: Boolean get() = mouseNames.isNotEmpty()
    val hasKeyboardOrMouse: Boolean get() = hasKeyboard || hasMouse
    val hasGamepad: Boolean get() = gamepads.isNotEmpty()
    val primaryGamepad: DetectedGamepad? get() = gamepads.firstOrNull()

    fun keyboardMouseSummary(): String = when {
        hasKeyboard && hasMouse -> "Keyboard & Mouse"
        hasKeyboard -> "Keyboard"
        hasMouse -> "Mouse"
        else -> ""
    }

    fun keyboardMouseDeviceSubtitle(): String {
        val parts = mutableListOf<String>()
        keyboardNames.firstOrNull()?.let { parts.add(it) }
        mouseNames.firstOrNull()?.let { m ->
            if (parts.none { it.equals(m, ignoreCase = true) }) parts.add(m)
        }
        return parts.joinToString(" • ")
    }
}

sealed class HardwareConnectionEvent {
    data class KeyboardMouseConnected(
        val title: String,
        val subtitle: String,
        val hasKeyboard: Boolean,
        val hasMouse: Boolean,
    ) : HardwareConnectionEvent()

    data class GamepadConnected(
        val gamepad: DetectedGamepad,
    ) : HardwareConnectionEvent()

    data class DeviceDisconnected(
        val label: String,
    ) : HardwareConnectionEvent()
}

object HardwareInputSessionFlags {
    @Volatile
    var launcherKbmDialogShownThisLaunch: Boolean = false

    @Volatile
    var launcherGamepadPromptShownKeys: MutableSet<String> =
        java.util.Collections.synchronizedSet(mutableSetOf())
}

class HardwareInputDetector(
    context: Context,
    private val onEvent: ((HardwareConnectionEvent) -> Unit)? = null,
) {
    private val appContext = context.applicationContext
    private val inputManager = appContext.getSystemService(Context.INPUT_SERVICE) as? InputManager
    private val mainHandler = Handler(Looper.getMainLooper())
    private val _state = MutableStateFlow(ConnectedHardwareState())
    val state: StateFlow<ConnectedHardwareState> = _state.asStateFlow()

    private var registered = false

    private val listener = object : InputManager.InputDeviceListener {
        override fun onInputDeviceAdded(deviceId: Int) {
            val prev = _state.value
            val next = scanConnectedDevices()
            _state.value = next
            dispatchDiffEvents(prev, next)
        }

        override fun onInputDeviceRemoved(deviceId: Int) {
            val prev = _state.value
            val next = scanConnectedDevices()
            _state.value = next
            dispatchDisconnectEvents(prev, next)
        }

        override fun onInputDeviceChanged(deviceId: Int) {
            val prev = _state.value
            val next = scanConnectedDevices()
            _state.value = next
            dispatchDiffEvents(prev, next)
        }
    }

    fun start() {
        _state.value = scanConnectedDevices()
        if (!registered) {
            runCatching {
                inputManager?.registerInputDeviceListener(listener, mainHandler)
                registered = true
            }
        }
    }

    fun stop() {
        if (registered) {
            runCatching { inputManager?.unregisterInputDeviceListener(listener) }
            registered = false
        }
    }

    fun refreshNow(): ConnectedHardwareState {
        val next = scanConnectedDevices()
        _state.value = next
        return next
    }

    private fun dispatchDiffEvents(prev: ConnectedHardwareState, next: ConnectedHardwareState) {
        val kbmAdded = (next.hasKeyboard && !prev.hasKeyboard) ||
            (next.hasMouse && !prev.hasMouse) ||
            (next.keyboardNames.size > prev.keyboardNames.size) ||
            (next.mouseNames.size > prev.mouseNames.size)
        if (kbmAdded && next.hasKeyboardOrMouse) {
            onEvent?.invoke(
                HardwareConnectionEvent.KeyboardMouseConnected(
                    title = "${next.keyboardMouseSummary()} Connected",
                    subtitle = next.keyboardMouseDeviceSubtitle(),
                    hasKeyboard = next.hasKeyboard,
                    hasMouse = next.hasMouse,
                ),
            )
        }
        val prevIds = prev.gamepads.map { it.deviceId }.toSet()
        next.gamepads.filter { it.deviceId !in prevIds }.forEach { gp ->
            onEvent?.invoke(HardwareConnectionEvent.GamepadConnected(gp))
        }
    }

    private fun dispatchDisconnectEvents(prev: ConnectedHardwareState, next: ConnectedHardwareState) {
        if (prev.hasKeyboardOrMouse && !next.hasKeyboardOrMouse) {
            onEvent?.invoke(HardwareConnectionEvent.DeviceDisconnected("${prev.keyboardMouseSummary()} Disconnected"))
        }
        val nextIds = next.gamepads.map { it.deviceId }.toSet()
        prev.gamepads.filter { it.deviceId !in nextIds }.forEach { gp ->
            onEvent?.invoke(HardwareConnectionEvent.DeviceDisconnected("${gp.name} Disconnected"))
        }
    }

    fun scanConnectedDevices(): ConnectedHardwareState {
        val ids = runCatching { inputManager?.inputDeviceIds ?: InputDevice.getDeviceIds() }
            .getOrElse { IntArray(0) }
        val keyboards = mutableListOf<String>()
        val mice = mutableListOf<String>()
        val gamepads = mutableListOf<DetectedGamepad>()

        for (id in ids) {
            runCatching {
                val device = InputDevice.getDevice(id) ?: return@runCatching
                if (device.isVirtual) return@runCatching
                val name = device.name?.trim().orEmpty().ifBlank { "Input Device #$id" }
                val lower = name.lowercase(Locale.US)

                if (isGamepadDevice(device)) {
                    val axes = runCatching {
                        device.motionRanges
                            .filter { (it.source and InputDevice.SOURCE_JOYSTICK) != 0 || (it.source and InputDevice.SOURCE_GAMEPAD) != 0 }
                            .map { it.axis }
                            .distinct()
                    }.getOrDefault(emptyList())
                    val hasRumble = runCatching {
                        @Suppress("DEPRECATION")
                        device.vibrator.hasVibrator()
                    }.getOrDefault(false)
                    gamepads.add(
                        DetectedGamepad(
                            deviceId = id,
                            name = name,
                            descriptor = device.descriptor.orEmpty(),
                            vendorId = device.vendorId,
                            productId = device.productId,
                            family = detectControllerFamily(device.vendorId, device.productId, lower),
                            supportedAxes = axes,
                            hasRumble = hasRumble,
                        ),
                    )
                    return@runCatching
                }

                if (isPhysicalKeyboard(device, lower)) {
                    if (keyboards.none { it.equals(name, ignoreCase = true) }) {
                        keyboards.add(name)
                    }
                }
                if (isPhysicalMouse(device, lower)) {
                    if (mice.none { it.equals(name, ignoreCase = true) }) {
                        mice.add(name)
                    }
                }
            }
        }

        return ConnectedHardwareState(
            keyboardNames = keyboards,
            mouseNames = mice,
            gamepads = gamepads,
        )
    }

    companion object {
        private fun isInternalOrSensorDeviceName(lowerName: String): Boolean {
            return lowerName.contains("fingerprint") ||
                lowerName.contains("_fp") ||
                lowerName.contains("fp_") ||
                lowerName.endsWith("fp") ||
                lowerName.contains("ts_") ||
                lowerName.contains("_ts") ||
                lowerName.contains("touch") ||
                lowerName.contains("goodix") ||
                lowerName.contains("fpc") ||
                lowerName.contains("synaptics") ||
                lowerName.contains("silead") ||
                lowerName.contains("focaltech") ||
                lowerName.contains("novatek") ||
                lowerName.contains("himax") ||
                lowerName.contains("ilitek") ||
                lowerName.contains("stylus") ||
                lowerName.contains("uinput") ||
                lowerName.contains("virtual") ||
                lowerName.contains("sensor") ||
                lowerName.contains("vivo_") ||
                lowerName.contains("qti_") ||
                lowerName.contains("gpio") ||
                lowerName.contains("pmic") ||
                lowerName.contains("pwrkey") ||
                lowerName.contains("headset") ||
                lowerName.contains("earphone") ||
                lowerName.contains("hall") ||
                lowerName.contains("qpnp")
        }

        fun isGamepadDevice(device: InputDevice): Boolean {
            if (device.isVirtual) return false
            val sources = device.sources
            if ((sources and InputDevice.SOURCE_TOUCHSCREEN) == InputDevice.SOURCE_TOUCHSCREEN) return false
            val hasGamepad = (sources and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD
            val hasJoystick = (sources and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
            if (!hasGamepad && !hasJoystick) return false
            val lower = device.name.orEmpty().lowercase(Locale.US)
            if (!hasGamepad && isInternalOrSensorDeviceName(lower)) return false
            return hasGamepad || device.motionRanges.any {
                it.axis == MotionEvent.AXIS_X || it.axis == MotionEvent.AXIS_Y ||
                    it.axis == MotionEvent.AXIS_Z || it.axis == MotionEvent.AXIS_RZ ||
                    it.axis == MotionEvent.AXIS_RX || it.axis == MotionEvent.AXIS_RY
            }
        }

        fun isGamepadKeyEvent(event: KeyEvent): Boolean {
            val src = event.source
            if ((src and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD ||
                (src and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
            ) {
                return true
            }
            if (KeyEvent.isGamepadButton(event.keyCode)) {
                return true
            }
            val isDpadKey = event.keyCode == KeyEvent.KEYCODE_DPAD_UP ||
                event.keyCode == KeyEvent.KEYCODE_DPAD_DOWN ||
                event.keyCode == KeyEvent.KEYCODE_DPAD_LEFT ||
                event.keyCode == KeyEvent.KEYCODE_DPAD_RIGHT ||
                event.keyCode == KeyEvent.KEYCODE_DPAD_CENTER
            if (isDpadKey) {
                val dev = event.device
                if (dev != null && isGamepadDevice(dev)) return true
            }
            return false
        }

        fun isPhysicalKeyboard(device: InputDevice, lowerName: String): Boolean {
            if (device.isVirtual) return false
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && !device.isExternal) return false
            val sources = device.sources
            if ((sources and InputDevice.SOURCE_TOUCHSCREEN) == InputDevice.SOURCE_TOUCHSCREEN) return false
            if ((sources and InputDevice.SOURCE_KEYBOARD) != InputDevice.SOURCE_KEYBOARD) return false
            if (device.keyboardType != InputDevice.KEYBOARD_TYPE_ALPHABETIC) return false
            if (isInternalOrSensorDeviceName(lowerName)) return false
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q && device.vendorId == 0 && device.productId == 0) return false
            val checks = device.hasKeys(KeyEvent.KEYCODE_W, KeyEvent.KEYCODE_A, KeyEvent.KEYCODE_S, KeyEvent.KEYCODE_D)
            return checks.all { it }
        }

        fun isPhysicalMouse(device: InputDevice, lowerName: String): Boolean {
            if (device.isVirtual) return false
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q && !device.isExternal) return false
            val sources = device.sources
            if ((sources and InputDevice.SOURCE_TOUCHSCREEN) == InputDevice.SOURCE_TOUCHSCREEN) return false
            if ((sources and InputDevice.SOURCE_STYLUS) == InputDevice.SOURCE_STYLUS) return false
            val isMouse = (sources and InputDevice.SOURCE_MOUSE) == InputDevice.SOURCE_MOUSE ||
                (sources and InputDevice.SOURCE_MOUSE_RELATIVE) == InputDevice.SOURCE_MOUSE_RELATIVE
            if (!isMouse) return false
            if (isInternalOrSensorDeviceName(lowerName)) return false
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q && device.vendorId == 0 && device.productId == 0) return false
            return true
        }

        fun detectControllerFamily(vendorId: Int, productId: Int, lowerName: String): ControllerFamily {
            return when {
                vendorId == 0x054C ||
                    lowerName.contains("dualsense") ||
                    lowerName.contains("dualshock") ||
                    lowerName.contains("playstation") ||
                    lowerName.contains("ps4") ||
                    lowerName.contains("ps5") ||
                    lowerName.contains("wireless controller") -> ControllerFamily.PLAYSTATION

                vendorId == 0x057E ||
                    lowerName.contains("nintendo") ||
                    lowerName.contains("joy-con") ||
                    lowerName.contains("pro controller") ||
                    lowerName.contains("switch") -> ControllerFamily.NINTENDO

                vendorId == 0x045E ||
                    lowerName.contains("xbox") ||
                    lowerName.contains("xinput") ||
                    lowerName.contains("x-box") ||
                    lowerName.contains("microsoft") ||
                    lowerName.contains("gamesir") ||
                    lowerName.contains("backbone") ||
                    lowerName.contains("kishi") ||
                    lowerName.contains("razer") ||
                    lowerName.contains("8bitdo") ||
                    productId == 0x028E -> ControllerFamily.XBOX

                else -> ControllerFamily.GENERIC
            }
        }
    }
}
