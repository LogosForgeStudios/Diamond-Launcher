package com.logosforgestudios.diamond.ui.theme

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color

// Default Control Editor pure neutral monochrome palette (reactive across the entire app)
val ControlEditorPitchBlack = Color(0xFF050505)
val ControlEditorObsidian = Color(0xFF0B0B0B)
val ControlEditorCharcoal = Color(0xFF141414)
val ControlEditorCharcoalElevated = Color(0xFF1C1C1C)
val ControlEditorBorder = Color(0xFF2B2B2B)
val ControlEditorBorderHighlight = Color(0xFF4A4A4A)
val ControlEditorWhite = Color(0xFFFFFFFF)
val ControlEditorMutedText = Color(0xFFA8A8A8)
val ControlEditorDimText = Color(0xFF7A7A7A)

// Reactive app-wide color tokens (updated live by DiamondLauncherTheme for Control Editor, Material You, and Custom Wheel)
var GothicPitchBlack by mutableStateOf(ControlEditorPitchBlack)
var GothicObsidian by mutableStateOf(ControlEditorObsidian)
var GothicSurface by mutableStateOf(ControlEditorCharcoal)
var GothicSurfaceElevated by mutableStateOf(ControlEditorCharcoalElevated)
var GothicBorder by mutableStateOf(ControlEditorBorder)
var GothicBorderHighlight by mutableStateOf(ControlEditorBorderHighlight)
var GothicAmethyst by mutableStateOf(ControlEditorWhite)
var GothicAmethystGlow by mutableStateOf(Color(0xFFD8D8D8))
var GothicCrimson by mutableStateOf(Color(0xFFE4E4E4))
var GothicSilver by mutableStateOf(ControlEditorWhite)
var GothicMutedSilver by mutableStateOf(ControlEditorMutedText)
var GothicDimSilver by mutableStateOf(ControlEditorDimText)
var GothicSuccess by mutableStateOf(Color(0xFFE4E4E4))
var GothicWarning by mutableStateOf(Color(0xFFD8D8D8))

// Derived container tokens
var GothicAmethystContainer by mutableStateOf(ControlEditorCharcoalElevated)
var GothicOnAmethystContainer by mutableStateOf(ControlEditorWhite)
var GothicCrimsonContainer by mutableStateOf(ControlEditorCharcoalElevated)
var GothicOnCrimsonContainer by mutableStateOf(ControlEditorWhite)

// Legacy Material 3 color aliases mapped to the Control Editor palette
val MdLightPrimary get() = GothicAmethyst
val MdLightOnPrimary get() = GothicPitchBlack
val MdLightPrimaryContainer get() = GothicAmethystContainer
val MdLightOnPrimaryContainer get() = GothicOnAmethystContainer

val MdLightSecondary get() = GothicSurfaceElevated
val MdLightOnSecondary get() = GothicSilver
val MdLightSecondaryContainer get() = GothicSurfaceElevated
val MdLightOnSecondaryContainer get() = GothicSilver

val MdLightTertiary get() = GothicAmethystGlow
val MdLightOnTertiary get() = GothicPitchBlack
val MdLightTertiaryContainer get() = GothicSurface
val MdLightOnTertiaryContainer get() = GothicSilver

val MdLightBackground get() = GothicPitchBlack
val MdLightOnBackground get() = GothicSilver
val MdLightSurface get() = GothicObsidian
val MdLightOnSurface get() = GothicSilver
val MdLightSurfaceVariant get() = GothicSurfaceElevated
val MdLightOnSurfaceVariant get() = GothicMutedSilver
val MdLightSurfaceContainerLowest get() = GothicPitchBlack
val MdLightSurfaceContainerLow get() = GothicObsidian
val MdLightSurfaceContainer get() = GothicSurface
val MdLightSurfaceContainerHigh get() = GothicSurfaceElevated
val MdLightSurfaceContainerHighest get() = GothicBorder
val MdLightOutline get() = GothicBorderHighlight
val MdLightOutlineVariant get() = GothicBorder

val MdDarkPrimary get() = GothicAmethyst
val MdDarkOnPrimary get() = GothicPitchBlack
val MdDarkPrimaryContainer get() = GothicAmethystContainer
val MdDarkOnPrimaryContainer get() = GothicOnAmethystContainer

val MdDarkSecondary get() = GothicSurfaceElevated
val MdDarkOnSecondary get() = GothicSilver
val MdDarkSecondaryContainer get() = GothicSurfaceElevated
val MdDarkOnSecondaryContainer get() = GothicSilver

val MdDarkTertiary get() = GothicAmethystGlow
val MdDarkOnTertiary get() = GothicPitchBlack
val MdDarkTertiaryContainer get() = GothicSurface
val MdDarkOnTertiaryContainer get() = GothicSilver

val MdDarkBackground get() = GothicPitchBlack
val MdDarkOnBackground get() = GothicSilver
val MdDarkSurface get() = GothicObsidian
val MdDarkOnSurface get() = GothicSilver
val MdDarkSurfaceVariant get() = GothicSurfaceElevated
val MdDarkOnSurfaceVariant get() = GothicMutedSilver
val MdDarkSurfaceContainerLowest get() = GothicPitchBlack
val MdDarkSurfaceContainerLow get() = GothicObsidian
val MdDarkSurfaceContainer get() = GothicSurface
val MdDarkSurfaceContainerHigh get() = GothicSurfaceElevated
val MdDarkSurfaceContainerHighest get() = GothicBorder
val MdDarkOutline get() = GothicBorderHighlight
val MdDarkOutlineVariant get() = GothicBorder
