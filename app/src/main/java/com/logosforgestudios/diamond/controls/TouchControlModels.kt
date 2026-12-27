package com.logosforgestudios.diamond.controls

import java.util.UUID

enum class ControlEventType {
    NONE,
    KEYBOARD,
    MOUSE,
    SPECIAL,
}

data class ControlEventSlot(
    val type: ControlEventType = ControlEventType.NONE,
    val value: String = "",
    val label: String = "NONE",
) {
    val isAssigned: Boolean
        get() = type != ControlEventType.NONE && value.isNotBlank()
}

enum class ButtonVisibilityMode(val displayName: String) {
    ALWAYS("Always"),
    IN_GAME("In-Game"),
    IN_MENU("Menus"),
}

enum class ButtonShapePreset(val displayName: String) {
    ROUNDED("Rounded"),
    SQUIRCLE("Squircle"),
    PILL("Pill / Circle"),
    SHARP("Sharp Rectangle"),
    CUT_CORNER("Custom Per-Corner"),
}

data class TouchButtonElement(
    val id: String = UUID.randomUUID().toString(),
    val text: String = "BTN",
    val normX: Float = 0.5f,
    val normY: Float = 0.5f,
    val widthDp: Float = 54f,
    val heightDp: Float = 54f,
    val linkDimensions: Boolean = true,
    val opacityPercent: Int = 85,
    val slots: List<ControlEventSlot> = listOf(
        ControlEventSlot(),
        ControlEventSlot(),
        ControlEventSlot(),
        ControlEventSlot(),
    ),
    val toggleable: Boolean = false,
    val swipe: Boolean = true,
    val passThrough: Boolean = false,
    val bgColorHex: String = "#080808",
    val bgTransparencyPercent: Int = 30,
    val strokeEnabled: Boolean = true,
    val strokeThicknessPercent: Int = 22,
    val strokeMarginX: Float = 0f,
    val strokeMarginY: Float = 0f,
    val strokeColorHex: String = "#D0D0D0",
    val strokeTransparencyPercent: Int = 20,
    val shapePreset: ButtonShapePreset = ButtonShapePreset.ROUNDED,
    val cornerTopLeftPercent: Int = 28,
    val cornerTopRightPercent: Int = 28,
    val cornerBottomRightPercent: Int = 28,
    val cornerBottomLeftPercent: Int = 28,
    val textColorHex: String = "#F5F5F5",
    val textOpacityPercent: Int = 100,
    val visibilityMode: ButtonVisibilityMode = ButtonVisibilityMode.ALWAYS,
    val textSizeSp: Float = 11f,
) {
    val cornerRadius: Float
        get() = cornerTopLeftPercent.toFloat()

    fun normalizedSlots(): List<ControlEventSlot> {
        val list = slots.take(4).toMutableList()
        while (list.size < 4) {
            list.add(ControlEventSlot())
        }
        return list
    }
}

data class TouchJoystickElement(
    val id: String = UUID.randomUUID().toString(),
    val normX: Float = 0.16f,
    val normY: Float = 0.72f,
    val sizeDp: Float = 132f,
    val knobScale: Float = 0.38f,
    val deadzoneFraction: Float = 0.18f,
    val forwardSprintLock: Boolean = true,
    val sprintLockThreshold: Float = 1.12f,
    val opacityPercent: Int = 85,
    val bgColorHex: String = "#59080808",
    val strokeColorHex: String = "#CCD0D0D0",
    val knobColorHex: String = "#E6FFFFFF",
    val visibilityMode: ButtonVisibilityMode = ButtonVisibilityMode.IN_GAME,
)

data class TouchControlLayout(
    val name: String,
    val author: String = "Logosforge Studios",
    val version: Int = 1,
    val isDefault: Boolean = false,
    val buttons: List<TouchButtonElement> = emptyList(),
    val joysticks: List<TouchJoystickElement> = emptyList(),
)

data class GlobalTouchSettings(
    val activeLayoutName: String = "Default Control",
    val sensitivityPercent: Int = 100,
    val invertedY: Boolean = false,
    val tapGesturesEnabled: Boolean = false,
    val controlSizePercent: Int = 100,
    val controlOpacityPercent: Int = 100,
    val pointerStyle: String = "diamond_arrow",
    val pointerSizePercent: Int = 100,
    val pointerColorHex: String = "#FFFFFF",
    val pointerOpacityPercent: Int = 100,
    val pointerSpeedPercent: Int = 100,
    val customPointerPath: String = "",
)
