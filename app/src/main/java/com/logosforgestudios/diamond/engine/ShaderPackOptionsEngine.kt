package com.logosforgestudios.diamond.engine

import androidx.compose.runtime.Immutable
import java.io.File
import java.nio.charset.StandardCharsets
import java.util.Locale
import java.util.zip.ZipFile

@Immutable
data class ShaderOptionDef(
    val key: String,
    val label: String,
    val comment: String = "",
    val isBoolean: Boolean = false,
    val defaultValue: String = "false",
    val allowedValues: List<String> = emptyList(),
    val valueLabels: Map<String, String> = emptyMap(),
)

@Immutable
data class ShaderProfileDef(
    val id: String,
    val label: String,
    val overrides: Map<String, String>,
)

sealed interface ShaderScreenEntry {
    data class SubScreen(val screenId: String, val label: String) : ShaderScreenEntry
    data class Option(val key: String) : ShaderScreenEntry
    data object ProfileSelector : ShaderScreenEntry
}

@Immutable
data class ShaderPackOptionsModel(
    val packFileName: String,
    val packTitle: String,
    val optionsTxtPath: String,
    val profiles: List<ShaderProfileDef>,
    val screens: Map<String, List<ShaderScreenEntry>>,
    val screenLabels: Map<String, String>,
    val options: Map<String, ShaderOptionDef>,
    val currentValues: Map<String, String>,
    val parseNote: String? = null,
)

object ShaderPackOptionsEngine {
    const val GOOGLEF_SHADER_KEY = "googlef_shader"
    const val GOOGLEF_SHADER_TITLE = "googleF shader"
    const val GOOGLEF_SHADER_FILE_NAME = "googlef_shader.hshader"
    const val GOOGLEF_OPTIONS_FILE_NAME = "googlef_shader.txt"

    private val COLOR_CODE_REGEX = Regex("\u00A7[0-9a-fk-orA-FK-OR]")
    private val DEFINE_BOOL_OFF = Regex("^\\s*(?:\\x2F\\x2F)\\s*#define\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*(?:\\x2F\\x2F.*)?$")
    private val DEFINE_VAL = Regex("^\\s*#define\\s+([A-Za-z_][A-Za-z0-9_]*)(?:\\s+([^\\x2F\\r\\n]+?))?\\s*(?:\\x2F\\x2F(.*))?$")
    private val CONST_VAL = Regex("^\\s*const\\s+(?:int|float|bool)\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*=\\s*([^;]+);\\s*(?:\\x2F\\x2F(.*))?$")
    private val BRACKET_LIST = Regex("\\[([^\\]]+)\\]")

    fun isGoogleFShader(packIdOrFileName: String): Boolean {
        val normalized = packIdOrFileName.trim().lowercase(Locale.US)
        return normalized == GOOGLEF_SHADER_KEY ||
            normalized == "horizon:$GOOGLEF_SHADER_KEY" ||
            normalized == GOOGLEF_SHADER_FILE_NAME ||
            normalized == GOOGLEF_SHADER_TITLE.lowercase(Locale.US)
    }

    private fun buildFloatSteps(min: Float, max: Float, step: Float): List<String> {
        val out = mutableListOf<String>()
        var i = 0
        while (true) {
            val v = min + i * step
            if (v > max + 1e-4f) break
            val clamped = v.coerceAtMost(max)
            val formatted = String.format(Locale.US, "%.2f", clamped)
                .trimEnd('0')
                .let { if (it.endsWith(".")) "${it}0" else it }
            out.add(formatted)
            i++
        }
        return out
    }

    fun googleFQualityPresetOverrides(presetValue: String): Map<String, String> = when (presetValue.trim()) {
        "0", "Low", "low" -> mapOf(
            "quality_preset" to "0",
            "shadow_quality" to "0",
            "pbr_reflections" to "1",
            "water_quality" to "0",
            "atmospheric_fog" to "1",
            "bloom_strength" to "0.0",
            "ambient_occlusion" to "0",
        )
        "2", "High", "high" -> mapOf(
            "quality_preset" to "2",
            "shadow_quality" to "2",
            "pbr_reflections" to "2",
            "water_quality" to "2",
            "atmospheric_fog" to "2",
            "bloom_strength" to "0.3",
            "ambient_occlusion" to "1",
        )
        "3", "Ultra", "ultra" -> mapOf(
            "quality_preset" to "3",
            "shadow_quality" to "3",
            "pbr_reflections" to "2",
            "water_quality" to "2",
            "atmospheric_fog" to "2",
            "bloom_strength" to "0.35",
            "ambient_occlusion" to "2",
        )
        else -> mapOf(
            "quality_preset" to "1",
            "shadow_quality" to "2",
            "pbr_reflections" to "1",
            "water_quality" to "1",
            "atmospheric_fog" to "1",
            "bloom_strength" to "0.25",
            "ambient_occlusion" to "1",
        )
    }

    fun applyGoogleFQualityPreset(values: Map<String, String>, presetValue: String): Map<String, String> {
        val updated = LinkedHashMap(values)
        updated.putAll(googleFQualityPresetOverrides(presetValue))
        return updated
    }

    fun loadGoogleFShaderOptions(optionsTxtFile: File): ShaderPackOptionsModel {
        val canonicalTxt = if (optionsTxtFile.name.equals(GOOGLEF_OPTIONS_FILE_NAME, ignoreCase = true)) {
            optionsTxtFile
        } else {
            File(optionsTxtFile.parentFile ?: File("."), GOOGLEF_OPTIONS_FILE_NAME)
        }

        val exposureSteps = buildFloatSteps(0.5f, 2.0f, 0.05f)
        val bloomSteps = buildFloatSteps(0.0f, 1.0f, 0.05f)

        val options = linkedMapOf(
            "quality_preset" to ShaderOptionDef(
                key = "quality_preset",
                label = "Quality Preset",
                comment = "Overall Filament PBR quality profile. Changing this updates shadow, PBR, water, fog, bloom, and AO settings.",
                isBoolean = false,
                defaultValue = "1",
                allowedValues = listOf("0", "1", "2", "3"),
                valueLabels = mapOf("0" to "Low", "1" to "Medium", "2" to "High", "3" to "Ultra"),
            ),
            "shadow_quality" to ShaderOptionDef(
                key = "shadow_quality",
                label = "Shadow Quality",
                comment = "Sun and moon shadow map filtering quality. Off skips the shadow pass for maximum mobile FPS.",
                isBoolean = false,
                defaultValue = "2",
                allowedValues = listOf("0", "1", "2", "3"),
                valueLabels = mapOf("0" to "Off", "1" to "Low 512", "2" to "Medium 1024", "3" to "High 2048"),
            ),
            "pbr_reflections" to ShaderOptionDef(
                key = "pbr_reflections",
                label = "PBR Reflections",
                comment = "Filament GGX microfacet specular and split-sum hemisphere IBL reflections.",
                isBoolean = false,
                defaultValue = "1",
                allowedValues = listOf("0", "1", "2"),
                valueLabels = mapOf("0" to "Off", "1" to "Fast Sky", "2" to "Full Filament GGX"),
            ),
            "water_quality" to ShaderOptionDef(
                key = "water_quality",
                label = "Water Quality",
                comment = "Water shading detail: fast tint, Fresnel waves, or full planar mirror reflections.",
                isBoolean = false,
                defaultValue = "1",
                allowedValues = listOf("0", "1", "2"),
                valueLabels = mapOf("0" to "Fast", "1" to "Fresnel Waves", "2" to "Full Reflective"),
            ),
            "atmospheric_fog" to ShaderOptionDef(
                key = "atmospheric_fog",
                label = "Atmospheric Fog",
                comment = "Distance fog and aerial perspective: Off, fast exponential fog, or Rayleigh + Mie scattering.",
                isBoolean = false,
                defaultValue = "1",
                allowedValues = listOf("0", "1", "2"),
                valueLabels = mapOf("0" to "Off", "1" to "Fast", "2" to "Rayleigh + Mie"),
            ),
            "tone_mapping" to ShaderOptionDef(
                key = "tone_mapping",
                label = "Tone Mapping",
                comment = "Filament HDR-to-display tone mapping curve.",
                isBoolean = false,
                defaultValue = "0",
                allowedValues = listOf("0", "1", "2", "3"),
                valueLabels = mapOf("0" to "ACES Filmic", "1" to "AgX", "2" to "Neutral", "3" to "Reinhard"),
            ),
            "exposure" to ShaderOptionDef(
                key = "exposure",
                label = "Exposure",
                comment = "Camera exposure multiplier applied before tone mapping (0.5 to 2.0).",
                isBoolean = false,
                defaultValue = "1.0",
                allowedValues = exposureSteps,
                valueLabels = emptyMap(),
            ),
            "bloom_strength" to ShaderOptionDef(
                key = "bloom_strength",
                label = "Bloom Strength",
                comment = "Intensity of soft highlight bloom around emissives and sunlit speculars (0.0 to 1.0).",
                isBoolean = false,
                defaultValue = "0.25",
                allowedValues = bloomSteps,
                valueLabels = emptyMap(),
            ),
            "ambient_occlusion" to ShaderOptionDef(
                key = "ambient_occlusion",
                label = "Ambient Occlusion",
                comment = "Screen-space ambient occlusion in block corners and crevices.",
                isBoolean = false,
                defaultValue = "1",
                allowedValues = listOf("0", "1", "2"),
                valueLabels = mapOf("0" to "Off", "1" to "Low", "2" to "High"),
            ),
        )

        val profiles = listOf(
            ShaderProfileDef(id = "low", label = "Low", overrides = googleFQualityPresetOverrides("0")),
            ShaderProfileDef(id = "medium", label = "Medium", overrides = googleFQualityPresetOverrides("1")),
            ShaderProfileDef(id = "high", label = "High", overrides = googleFQualityPresetOverrides("2")),
            ShaderProfileDef(id = "ultra", label = "Ultra", overrides = googleFQualityPresetOverrides("3")),
        )

        val screens = linkedMapOf<String, List<ShaderScreenEntry>>(
            "root" to listOf(
                ShaderScreenEntry.ProfileSelector,
                ShaderScreenEntry.Option("quality_preset"),
                ShaderScreenEntry.SubScreen("lighting_pbr", "Lighting & PBR"),
                ShaderScreenEntry.SubScreen("shadows_water", "Shadows & Water"),
                ShaderScreenEntry.SubScreen("post_processing", "Post-Processing"),
            ),
            "lighting_pbr" to listOf(
                ShaderScreenEntry.Option("pbr_reflections"),
                ShaderScreenEntry.Option("ambient_occlusion"),
            ),
            "shadows_water" to listOf(
                ShaderScreenEntry.Option("shadow_quality"),
                ShaderScreenEntry.Option("water_quality"),
            ),
            "post_processing" to listOf(
                ShaderScreenEntry.Option("atmospheric_fog"),
                ShaderScreenEntry.Option("tone_mapping"),
                ShaderScreenEntry.Option("exposure"),
                ShaderScreenEntry.Option("bloom_strength"),
            ),
        )

        val screenLabels = linkedMapOf(
            "root" to "Preset",
            "lighting_pbr" to "Lighting & PBR",
            "shadows_water" to "Shadows & Water",
            "post_processing" to "Post-Processing",
        )

        val currentValues = linkedMapOf<String, String>()
        for ((k, def) in options) {
            currentValues[k] = def.defaultValue
        }

        val sourceTxt = when {
            canonicalTxt.isFile -> canonicalTxt
            optionsTxtFile.isFile -> optionsTxtFile
            else -> null
        }
        if (sourceTxt != null) {
            runCatching {
                sourceTxt.readLines(StandardCharsets.UTF_8).forEach { line ->
                    val trimmed = line.trim()
                    if (trimmed.isEmpty() || trimmed.startsWith("#")) return@forEach
                    val eq = trimmed.indexOf('=')
                    if (eq > 0) {
                        val k = trimmed.substring(0, eq).trim()
                        val v = trimmed.substring(eq + 1).trim()
                        if (k in options) {
                            currentValues[k] = v
                        }
                    }
                }
            }
        }

        return ShaderPackOptionsModel(
            packFileName = GOOGLEF_SHADER_FILE_NAME,
            packTitle = GOOGLEF_SHADER_TITLE,
            optionsTxtPath = canonicalTxt.absolutePath,
            profiles = profiles,
            screens = screens,
            screenLabels = screenLabels,
            options = options,
            currentValues = currentValues,
            parseNote = null,
        )
    }

    private fun cleanLabel(raw: String): String =
        COLOR_CODE_REGEX.replace(raw, "").trim()

    private fun prettifyKey(key: String): String =
        key.replace('_', ' ')
            .lowercase(Locale.US)
            .split(' ')
            .filter { it.isNotBlank() }
            .joinToString(" ") { w -> w.replaceFirstChar { it.uppercaseChar() } }

    fun loadShaderPackOptions(zipFile: File, optionsTxtFile: File, title: String): ShaderPackOptionsModel {
        if (isGoogleFShader(zipFile.name) || isGoogleFShader(title)) {
            return loadGoogleFShaderOptions(optionsTxtFile)
        }

        val langMap = mutableMapOf<String, String>()
        val propsMap = linkedMapOf<String, String>()
        val rawOptions = linkedMapOf<String, ShaderOptionDef>()

        if (!zipFile.isFile) {
            return ShaderPackOptionsModel(
                packFileName = zipFile.name,
                packTitle = title,
                optionsTxtPath = optionsTxtFile.absolutePath,
                profiles = emptyList(),
                screens = emptyMap(),
                screenLabels = emptyMap(),
                options = emptyMap(),
                currentValues = emptyMap(),
                parseNote = "Shader archive not found on disk.",
            )
        }

        try {
            ZipFile(zipFile).use { zip ->
                val entries = zip.entries().asSequence().toList()
                val langEntry = entries.firstOrNull {
                    !it.isDirectory && it.name.endsWith("shaders/lang/en_us.lang", ignoreCase = true)
                }
                if (langEntry != null) {
                    zip.getInputStream(langEntry).bufferedReader(StandardCharsets.UTF_8).useLines { lines ->
                        lines.forEach { line ->
                            val trimmed = line.trim()
                            if (trimmed.isEmpty() || trimmed.startsWith("#")) return@forEach
                            val eq = trimmed.indexOf('=')
                            if (eq > 0) {
                                val k = trimmed.substring(0, eq).trim()
                                val v = cleanLabel(trimmed.substring(eq + 1))
                                langMap[k] = v
                            }
                        }
                    }
                }

                val propsEntry = entries.firstOrNull {
                    !it.isDirectory && (it.name.endsWith("shaders/shaders.properties", ignoreCase = true) ||
                        it.name.equals("shaders.properties", ignoreCase = true))
                }
                if (propsEntry != null) {
                    val rawLines = zip.getInputStream(propsEntry).bufferedReader(StandardCharsets.UTF_8).use { it.readLines() }
                    val logicalLines = mutableListOf<String>()
                    val acc = StringBuilder()
                    for (line in rawLines) {
                        val trimmed = line.trim()
                        if (acc.isEmpty() && (trimmed.isEmpty() || trimmed.startsWith("#"))) continue
                        if (trimmed.endsWith("\\")) {
                            acc.append(trimmed.dropLast(1)).append(' ')
                        } else {
                            acc.append(trimmed)
                            logicalLines.add(acc.toString())
                            acc.setLength(0)
                        }
                    }
                    if (acc.isNotEmpty()) logicalLines.add(acc.toString())
                    for (l in logicalLines) {
                        val eq = l.indexOf('=')
                        if (eq > 0) {
                            val k = l.substring(0, eq).trim()
                            val v = l.substring(eq + 1).trim()
                            propsMap[k] = v
                        }
                    }
                }

                val shaderExtensions = setOf("glsl", "fsh", "vsh", "csh", "gsh")
                for (entry in entries) {
                    if (entry.isDirectory) continue
                    val lower = entry.name.lowercase(Locale.US)
                    if (!lower.contains("shaders/")) continue
                    val ext = lower.substringAfterLast('.', "")
                    if (ext !in shaderExtensions) continue
                    if (entry.size > 512_000L) continue
                    zip.getInputStream(entry).bufferedReader(StandardCharsets.UTF_8).useLines { lines ->
                        lines.forEach { rawLine ->
                            val mOff = DEFINE_BOOL_OFF.matchEntire(rawLine)
                            if (mOff != null) {
                                val key = mOff.groupValues[1]
                                if (key !in rawOptions && key.any { it.isUpperCase() }) {
                                    rawOptions[key] = buildOptionDef(key, true, "false", emptyList(), langMap)
                                }
                                return@forEach
                            }
                            val mDef = DEFINE_VAL.matchEntire(rawLine)
                            if (mDef != null) {
                                val key = mDef.groupValues[1]
                                val valPart = mDef.groupValues[2].trim()
                                val commentPart = mDef.groupValues[3]
                                val listMatch = BRACKET_LIST.find(commentPart)
                                if (listMatch != null) {
                                    val choices = listMatch.groupValues[1].trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
                                    val defVal = valPart.ifEmpty { choices.firstOrNull() ?: "0" }
                                    rawOptions[key] = buildOptionDef(key, false, defVal, choices, langMap)
                                } else if (valPart.isEmpty() && (langMap.containsKey("option.$key") || key.length >= 3)) {
                                    if (key !in rawOptions && key.any { it.isUpperCase() }) {
                                        rawOptions[key] = buildOptionDef(key, true, "true", emptyList(), langMap)
                                    }
                                } else if (valPart.equals("true", ignoreCase = true) || valPart.equals("false", ignoreCase = true)) {
                                    if (key !in rawOptions) {
                                        rawOptions[key] = buildOptionDef(key, true, valPart.lowercase(Locale.US), emptyList(), langMap)
                                    }
                                }
                                return@forEach
                            }
                            val mConst = CONST_VAL.matchEntire(rawLine)
                            if (mConst != null) {
                                val key = mConst.groupValues[1]
                                val valPart = mConst.groupValues[2].trim()
                                val commentPart = mConst.groupValues[3]
                                val listMatch = BRACKET_LIST.find(commentPart)
                                if (listMatch != null) {
                                    val choices = listMatch.groupValues[1].trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
                                    rawOptions[key] = buildOptionDef(key, false, valPart, choices, langMap)
                                }
                            }
                        }
                    }
                }
            }
        } catch (e: Exception) {
            return ShaderPackOptionsModel(
                packFileName = zipFile.name,
                packTitle = title,
                optionsTxtPath = optionsTxtFile.absolutePath,
                profiles = emptyList(),
                screens = emptyMap(),
                screenLabels = emptyMap(),
                options = emptyMap(),
                currentValues = emptyMap(),
                parseNote = "Unable to read shaderpack archive: ${e.message ?: e.javaClass.simpleName}",
            )
        }

        val rawProfiles = linkedMapOf<String, List<String>>()
        for ((k, v) in propsMap) {
            if (k.startsWith("profile.")) {
                val pid = k.removePrefix("profile.").trim()
                if (pid.isNotEmpty()) {
                    rawProfiles[pid] = v.split(Regex("\\s+")).filter { it.isNotEmpty() }
                }
            }
        }
        val resolvedProfiles = rawProfiles.keys.map { pid ->
            val resolved = resolveProfileTokens(pid, rawProfiles, mutableSetOf())
            val label = langMap["profile.$pid"] ?: prettifyKey(pid)
            ShaderProfileDef(id = pid, label = label, overrides = resolved)
        }

        val screens = linkedMapOf<String, List<ShaderScreenEntry>>()
        val screenLabels = linkedMapOf<String, String>()
        screenLabels["root"] = title
        for ((k, v) in propsMap) {
            if (k == "screen" || (k.startsWith("screen.") && !k.endsWith(".columns"))) {
                val sid = if (k == "screen") "root" else k.removePrefix("screen.").trim()
                screenLabels[sid] = langMap["screen.$sid"] ?: if (sid == "root") title else prettifyKey(sid)
                val tokens = v.split(Regex("\\s+")).filter { it.isNotEmpty() }
                val entriesList = mutableListOf<ShaderScreenEntry>()
                for (tok in tokens) {
                    when {
                        tok == "<empty>" || tok == "*" -> {}
                        tok == "<profile>" -> entriesList.add(ShaderScreenEntry.ProfileSelector)
                        tok.startsWith("[") && tok.endsWith("]") && tok.length > 2 -> {
                            val subId = tok.substring(1, tok.length - 1)
                            val subLbl = langMap["screen.$subId"] ?: prettifyKey(subId)
                            screenLabels[subId] = subLbl
                            entriesList.add(ShaderScreenEntry.SubScreen(subId, subLbl))
                        }
                        else -> {
                            if (tok !in rawOptions) {
                                rawOptions[tok] = buildOptionDef(tok, true, "true", emptyList(), langMap)
                            }
                            entriesList.add(ShaderScreenEntry.Option(tok))
                        }
                    }
                }
                if (entriesList.isNotEmpty()) {
                    screens[sid] = entriesList
                }
            }
        }

        if ("root" !in screens && rawOptions.isNotEmpty()) {
            screens["root"] = rawOptions.keys.take(120).map { ShaderScreenEntry.Option(it) }
        }

        val currentValues = linkedMapOf<String, String>()
        for ((k, def) in rawOptions) {
            currentValues[k] = def.defaultValue
        }
        if (optionsTxtFile.isFile) {
            runCatching {
                optionsTxtFile.readLines(StandardCharsets.UTF_8).forEach { line ->
                    val trimmed = line.trim()
                    if (trimmed.isEmpty() || trimmed.startsWith("#")) return@forEach
                    val eq = trimmed.indexOf('=')
                    if (eq > 0) {
                        val k = trimmed.substring(0, eq).trim()
                        val v = trimmed.substring(eq + 1).trim()
                        currentValues[k] = v
                    }
                }
            }
        }

        return ShaderPackOptionsModel(
            packFileName = zipFile.name,
            packTitle = title,
            optionsTxtPath = optionsTxtFile.absolutePath,
            profiles = resolvedProfiles,
            screens = screens,
            screenLabels = screenLabels,
            options = rawOptions,
            currentValues = currentValues,
            parseNote = if (rawOptions.isEmpty() && resolvedProfiles.isEmpty()) {
                "This shaderpack does not declare configurable options in shaders.properties."
            } else {
                null
            },
        )
    }

    private fun buildOptionDef(
        key: String,
        isBool: Boolean,
        defaultValue: String,
        choices: List<String>,
        langMap: Map<String, String>,
    ): ShaderOptionDef {
        val label = langMap["option.$key"] ?: prettifyKey(key)
        val comment = langMap["option.$key.comment"].orEmpty()
        val valLabels = mutableMapOf<String, String>()
        val prefix = "value.$key."
        for ((lk, lv) in langMap) {
            if (lk.startsWith(prefix)) {
                valLabels[lk.removePrefix(prefix)] = lv
            }
        }
        val finalChoices = if (isBool) {
            listOf("false", "true")
        } else if (choices.isNotEmpty()) {
            if (defaultValue in choices) choices else listOf(defaultValue) + choices
        } else {
            listOf(defaultValue)
        }
        return ShaderOptionDef(
            key = key,
            label = label,
            comment = comment,
            isBoolean = isBool,
            defaultValue = defaultValue,
            allowedValues = finalChoices,
            valueLabels = valLabels,
        )
    }

    private fun resolveProfileTokens(
        profileId: String,
        allProfiles: Map<String, List<String>>,
        visiting: MutableSet<String>,
    ): Map<String, String> {
        if (!visiting.add(profileId)) return emptyMap()
        val out = linkedMapOf<String, String>()
        val tokens = allProfiles[profileId].orEmpty()
        for (tok in tokens) {
            when {
                tok.startsWith("profile.") -> {
                    val parent = tok.removePrefix("profile.")
                    out.putAll(resolveProfileTokens(parent, allProfiles, visiting))
                }
                tok.startsWith("!") && tok.length > 1 -> {
                    out[tok.substring(1)] = "false"
                }
                '=' in tok -> {
                    val eq = tok.indexOf('=')
                    val k = tok.substring(0, eq).trim()
                    val v = tok.substring(eq + 1).trim()
                    if (k.isNotEmpty()) out[k] = v
                }
                else -> {
                    out[tok] = "true"
                }
            }
        }
        visiting.remove(profileId)
        return out
    }

    fun saveShaderPackOptions(
        optionsTxtFile: File,
        values: Map<String, String>,
        defaults: Map<String, ShaderOptionDef>,
    ): Boolean {
        return runCatching {
            val targetFile = if (optionsTxtFile.name.equals("$GOOGLEF_SHADER_FILE_NAME.txt", ignoreCase = true)) {
                File(optionsTxtFile.parentFile ?: File("."), GOOGLEF_OPTIONS_FILE_NAME)
            } else {
                optionsTxtFile
            }
            targetFile.parentFile?.mkdirs()
            val lines = values.entries
                .filter { (k, v) ->
                    val def = defaults[k]
                    def == null || def.defaultValue != v
                }
                .sortedBy { it.key }
                .map { (k, v) -> "$k=$v" }
            val content = if (lines.isEmpty()) "" else lines.joinToString("\n") + "\n"
            targetFile.writeText(content, StandardCharsets.UTF_8)
            true
        }.getOrDefault(false)
    }
}
