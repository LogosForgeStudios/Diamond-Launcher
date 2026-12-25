package com.logosforgestudios.diamond.engine

import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.zip.ZipFile
import kotlin.math.abs

enum class DmodSettingType {
    TOGGLE,
    INT_SLIDER,
    FLOAT_SLIDER,
    SELECT,
    TEXT,
    COLOR,
}

data class DmodSettingsPage(
    val id: String,
    val title: String,
    val icon: String = "",
    val category: String = "",
)

data class DmodDynamicPageEntry(
    val modId: String,
    val modName: String,
    val page: DmodSettingsPage,
)

data class DmodSettingField(
    val key: String,
    val label: String,
    val description: String = "",
    val type: DmodSettingType,
    val defaultValue: String,
    val min: Double = 0.0,
    val max: Double = 100.0,
    val step: Double = 1.0,
    val options: List<String> = emptyList(),
    val pageId: String = "",
)

data class DmodConfigSchema(
    val modId: String,
    val displayName: String,
    val fields: List<DmodSettingField>,
    val values: Map<String, String>,
    val pages: List<DmodSettingsPage> = emptyList(),
    val sourcePath: String = "",
)

object DmodSettingsEngine {

    fun resolveGameDirForMod(defaultGameDir: File, dmodFile: File): File {
        val parent = dmodFile.parentFile
        if (parent != null && parent.name.equals("mods", ignoreCase = true)) {
            val instanceRoot = parent.parentFile
            if (instanceRoot != null && instanceRoot.exists()) {
                return instanceRoot
            }
        }
        return defaultGameDir
    }

    fun loadSchema(gameDir: File, dmodFile: File): DmodConfigSchema {
        val effectiveGameDir = resolveGameDirForMod(gameDir, dmodFile)
        val fallback = dmodFile.nameWithoutExtension.ifBlank { "mod" }
        val manifestInfo = readManifestIdAndName(dmodFile)
        val fallbackId = manifestInfo?.first?.ifBlank { fallback } ?: fallback
        val fallbackName = manifestInfo?.second?.ifBlank { fallbackId } ?: fallbackId

        val raw = HorizonNativeBridge.loadModConfigSchema(effectiveGameDir.absolutePath, dmodFile.absolutePath)
        val baseSchema = if (raw.isNullOrBlank()) {
            DmodConfigSchema(
                modId = fallbackId,
                displayName = fallbackName,
                fields = emptyList(),
                values = emptyMap(),
                pages = emptyList(),
                sourcePath = dmodFile.absolutePath,
            )
        } else {
            parseSchemaJson(raw, fallbackId, fallbackName, dmodFile.absolutePath)
        }

        val resolvedModId = baseSchema.modId.ifBlank { fallbackId }
        val runtimeOverlay = loadRuntimeSchemaOverlay(effectiveGameDir, resolvedModId)
        val mergedFields = mergeFields(baseSchema.fields, runtimeOverlay.first)
        val mergedPages = mergePages(baseSchema.pages, runtimeOverlay.second)
        val persistedValues = loadAllPersistedValues(effectiveGameDir, resolvedModId)

        val mergedValues = linkedMapOf<String, String>()
        for (field in mergedFields) {
            val persisted = persistedValues[field.key]
                ?: baseSchema.values[field.key]
                ?: field.defaultValue
            mergedValues[field.key] = persisted
        }
        for ((k, v) in baseSchema.values) {
            mergedValues.putIfAbsent(k, v)
        }
        for ((k, v) in persistedValues) {
            mergedValues[k] = v
        }

        return baseSchema.copy(
            modId = resolvedModId,
            displayName = baseSchema.displayName.ifBlank { fallbackName },
            fields = mergedFields,
            values = mergedValues,
            pages = mergedPages,
            sourcePath = dmodFile.absolutePath,
        )
    }

    fun saveSetting(
        gameDir: File,
        modId: String,
        key: String,
        value: String,
        type: DmodSettingType = DmodSettingType.TEXT,
        dmodPath: String = "",
    ): String {
        val effectiveGameDir = if (dmodPath.isNotBlank()) {
            resolveGameDirForMod(gameDir, File(dmodPath))
        } else {
            gameDir
        }
        val raw = HorizonNativeBridge.saveModConfigValue(
            effectiveGameDir.absolutePath,
            dmodPath,
            modId,
            key,
            value,
        )
        val normalized = if (raw.isNullOrBlank()) {
            normalizeValueLocally(value, type)
        } else {
            runCatching {
                val obj = JSONObject(raw)
                if (obj.optBoolean("ok", false)) obj.optString("value", value) else normalizeValueLocally(value, type)
            }.getOrDefault(normalizeValueLocally(value, type))
        }
        persistValueToSyncedStores(effectiveGameDir, modId, key, normalized)
        HorizonNativeBridge.setModSettingSafe(modId, key, normalized)
        return normalized
    }

    fun resetDefaults(gameDir: File, schema: DmodConfigSchema): DmodConfigSchema {
        val effectiveGameDir = if (schema.sourcePath.isNotBlank()) {
            resolveGameDirForMod(gameDir, File(schema.sourcePath))
        } else {
            gameDir
        }
        if (schema.sourcePath.isNotBlank()) {
            HorizonNativeBridge.resetModConfig(effectiveGameDir.absolutePath, schema.sourcePath)
        }
        val defaults = linkedMapOf<String, String>()
        for (field in schema.fields) {
            val normalized = normalizeValueLocally(field.defaultValue, field.type)
            defaults[field.key] = normalized
            HorizonNativeBridge.saveModConfigValue(
                effectiveGameDir.absolutePath,
                schema.sourcePath,
                schema.modId,
                field.key,
                normalized,
            )
            HorizonNativeBridge.setModSettingSafe(schema.modId, field.key, normalized)
        }
        overwriteSyncedStores(effectiveGameDir, schema.modId, defaults)
        HorizonNativeBridge.reloadModConfigsSafe()
        return schema.copy(values = defaults)
    }

    fun listDynamicSettingsPages(modsDir: File): List<DmodDynamicPageEntry> {
        val result = linkedMapOf<String, DmodDynamicPageEntry>()
        val raw = HorizonNativeBridge.listDynamicSettingsPages(modsDir.absolutePath)
        if (!raw.isNullOrBlank()) {
            runCatching {
                val arr = JSONArray(raw)
                for (i in 0 until arr.length()) {
                    val obj = arr.optJSONObject(i) ?: continue
                    val pageObj = obj.optJSONObject("page") ?: continue
                    val id = pageObj.optString("id", "").trim()
                    val title = pageObj.optString("title", "").trim()
                    if (id.isEmpty() || title.isEmpty()) continue
                    val modId = obj.optString("mod_id", "")
                    val entry = DmodDynamicPageEntry(
                        modId = modId,
                        modName = obj.optString("mod_name", modId),
                        page = DmodSettingsPage(
                            id = id,
                            title = title,
                            icon = pageObj.optString("icon", ""),
                            category = pageObj.optString("category", ""),
                        ),
                    )
                    result["$modId::$id"] = entry
                }
            }
        }
        val gameDir = modsDir.parentFile
        if (gameDir != null && gameDir.isDirectory) {
            val schemaDirs = listOf(
                File(gameDir, "config"),
                File(gameDir, "diamond-mod-configs"),
                File(gameDir, "diamond-mod-kv"),
            )
            for (dir in schemaDirs) {
                val files = dir.listFiles() ?: continue
                for (f in files) {
                    if (!f.isFile || !f.name.endsWith("runtime_schema.json")) continue
                    runCatching {
                        val obj = JSONObject(f.readText())
                        val modId = obj.optString("mod_id", "").trim()
                        if (modId.isEmpty()) return@runCatching
                        val pagesArr = obj.optJSONArray("pages") ?: return@runCatching
                        for (i in 0 until pagesArr.length()) {
                            val p = pagesArr.optJSONObject(i) ?: continue
                            val id = p.optString("id", "").trim()
                            val title = p.optString("title", "").trim()
                            if (id.isEmpty() || title.isEmpty()) continue
                            result.putIfAbsent(
                                "$modId::$id",
                                DmodDynamicPageEntry(
                                    modId = modId,
                                    modName = obj.optString("display_name", modId).ifBlank { modId },
                                    page = DmodSettingsPage(
                                        id = id,
                                        title = title,
                                        icon = p.optString("icon", ""),
                                        category = p.optString("category", ""),
                                    ),
                                ),
                            )
                        }
                    }
                }
            }
        }
        return result.values.toList()
    }

    private fun sanitizeModId(modId: String): String {
        val sb = StringBuilder(modId.length)
        for (ch in modId) {
            if (ch.isLetterOrDigit() || ch == '_' || ch == '-') {
                sb.append(ch)
            } else {
                sb.append('_')
            }
        }
        return sb.toString().ifBlank { "mod" }
    }

    private fun readManifestIdAndName(dmodFile: File): Pair<String, String>? {
        if (!dmodFile.isFile) return null
        return runCatching {
            ZipFile(dmodFile).use { zip ->
                val entry = zip.getEntry("dmod.json") ?: return null
                val text = zip.getInputStream(entry).bufferedReader().use { it.readText() }
                val obj = JSONObject(text)
                val id = obj.optString("id", "").trim()
                val name = obj.optString("name", id).trim()
                if (id.isBlank()) null else (id to name.ifBlank { id })
            }
        }.getOrNull()
    }

    private fun loadRuntimeSchemaOverlay(
        gameDir: File,
        modId: String,
    ): Pair<List<DmodSettingField>, List<DmodSettingsPage>> {
        val safeId = sanitizeModId(modId)
        val candidates = linkedSetOf(
            File(gameDir, "config/$safeId.runtime_schema.json"),
            File(gameDir, "config/$modId.runtime_schema.json"),
            File(gameDir, "diamond-mod-configs/$safeId.runtime_schema.json"),
            File(gameDir, "diamond-mod-configs/$modId.runtime_schema.json"),
            File(gameDir, "diamond-mod-kv/${safeId}_runtime_schema.json"),
            File(gameDir, "diamond-mod-kv/${modId}_runtime_schema.json"),
        )
        val collectedFields = linkedMapOf<String, DmodSettingField>()
        val collectedPages = linkedMapOf<String, DmodSettingsPage>()
        for (file in candidates) {
            if (!file.isFile) continue
            runCatching {
                val obj = JSONObject(file.readText())
                val pagesArr = obj.optJSONArray("pages")
                if (pagesArr != null) {
                    for (i in 0 until pagesArr.length()) {
                        val p = pagesArr.optJSONObject(i) ?: continue
                        val id = p.optString("id", "").trim()
                        val title = p.optString("title", "").trim()
                        if (id.isNotEmpty() && title.isNotEmpty()) {
                            collectedPages[id] = DmodSettingsPage(
                                id = id,
                                title = title,
                                icon = p.optString("icon", ""),
                                category = p.optString("category", ""),
                            )
                        }
                    }
                }
                val fieldsArr = obj.optJSONArray("fields")
                if (fieldsArr != null) {
                    for (i in 0 until fieldsArr.length()) {
                        val f = fieldsArr.optJSONObject(i) ?: continue
                        val parsed = parseSettingFieldObject(f) ?: continue
                        collectedFields[parsed.key] = parsed
                    }
                }
            }
        }
        return collectedFields.values.toList() to collectedPages.values.toList()
    }

    private fun parseSettingFieldObject(f: JSONObject): DmodSettingField? {
        val key = f.optString("key", "").trim().ifBlank {
            if (f.has("id")) "setting_${f.optInt("id")}" else ""
        }
        if (key.isEmpty()) return null
        val minVal = f.optDouble("min", 0.0)
        val maxVal = f.optDouble("max", 100.0)
        val stepVal = f.optDouble("step", 1.0)
        val rawType = f.optString("type", "").ifBlank { f.optString("field_type", "TEXT") }.trim().uppercase()
        val type = when (rawType) {
            "TOGGLE", "BOOL", "BOOLEAN" -> DmodSettingType.TOGGLE
            "INT_SLIDER", "INT", "INTEGER" -> DmodSettingType.INT_SLIDER
            "FLOAT_SLIDER", "FLOAT", "DOUBLE" -> DmodSettingType.FLOAT_SLIDER
            "SLIDER" -> {
                val isIntegral = stepVal >= 1.0 &&
                    abs(stepVal - stepVal.toLong().toDouble()) < 1e-6 &&
                    abs(minVal - minVal.toLong().toDouble()) < 1e-6 &&
                    abs(maxVal - maxVal.toLong().toDouble()) < 1e-6
                if (isIntegral) DmodSettingType.INT_SLIDER else DmodSettingType.FLOAT_SLIDER
            }
            "SELECT", "DROPDOWN", "ENUM", "CHOICE" -> DmodSettingType.SELECT
            "COLOR", "COLOUR" -> DmodSettingType.COLOR
            else -> DmodSettingType.TEXT
        }
        val optsArr = f.optJSONArray("options")
        val opts = buildList {
            if (optsArr != null) {
                for (j in 0 until optsArr.length()) {
                    val o = optsArr.optString(j, "")
                    if (o.isNotEmpty()) add(o)
                }
            }
        }
        val defaultVal = when {
            f.has("default_value") -> f.optString("default_value", "")
            f.has("default") -> f.optString("default", "")
            else -> ""
        }
        return DmodSettingField(
            key = key,
            label = f.optString("label", key).ifBlank { key },
            description = f.optString("description", ""),
            type = type,
            defaultValue = defaultVal,
            min = minVal,
            max = maxVal,
            step = stepVal,
            options = opts,
            pageId = f.optString("page_id", ""),
        )
    }

    private fun mergeFields(
        staticFields: List<DmodSettingField>,
        runtimeFields: List<DmodSettingField>,
    ): List<DmodSettingField> {
        if (runtimeFields.isEmpty()) return staticFields
        if (staticFields.isEmpty()) return runtimeFields
        val map = linkedMapOf<String, DmodSettingField>()
        for (f in staticFields) {
            map[f.key] = f
        }
        for (rf in runtimeFields) {
            val existing = map[rf.key]
            if (existing == null) {
                map[rf.key] = rf
            } else {
                map[rf.key] = existing.copy(
                    label = existing.label.ifBlank { rf.label },
                    description = existing.description.ifBlank { rf.description },
                    options = existing.options.ifEmpty { rf.options },
                    pageId = existing.pageId.ifBlank { rf.pageId },
                )
            }
        }
        return map.values.toList()
    }

    private fun mergePages(
        staticPages: List<DmodSettingsPage>,
        runtimePages: List<DmodSettingsPage>,
    ): List<DmodSettingsPage> {
        if (runtimePages.isEmpty()) return staticPages
        if (staticPages.isEmpty()) return runtimePages
        val map = linkedMapOf<String, DmodSettingsPage>()
        for (p in staticPages) map[p.id] = p
        for (p in runtimePages) map.putIfAbsent(p.id, p)
        return map.values.toList()
    }

    private fun loadAllPersistedValues(gameDir: File, modId: String): Map<String, String> {
        val safeId = sanitizeModId(modId)
        val candidates = listOf(
            File(gameDir, "diamond_mod_configs/$modId.json"),
            File(gameDir, "diamond_mod_configs/$safeId.json"),
            File(gameDir, "diamond-mod-configs/$modId.json"),
            File(gameDir, "diamond-mod-configs/$safeId.json"),
            File(gameDir, "diamond-mod-kv/$modId.json"),
            File(gameDir, "diamond-mod-kv/$safeId.json"),
            File(gameDir, "config/$modId.json"),
            File(gameDir, "config/$safeId.json"),
        )
        val out = linkedMapOf<String, String>()
        for (file in candidates) {
            if (!file.isFile) continue
            runCatching {
                val obj = JSONObject(file.readText())
                val keys = obj.keys()
                while (keys.hasNext()) {
                    val k = keys.next()
                    val v = obj.opt(k)
                    if (v != null && v !== JSONObject.NULL) {
                        out[k] = v.toString()
                    }
                }
            }
        }
        return out
    }

    private fun persistValueToSyncedStores(
        gameDir: File,
        modId: String,
        key: String,
        value: String,
    ) {
        val safeId = sanitizeModId(modId)
        val targets = mutableListOf(File(gameDir, "config/$safeId.json"))
        val legacyDir = File(gameDir, "diamond-mod-configs")
        if (legacyDir.isDirectory) {
            targets.add(File(legacyDir, "$safeId.json"))
        }
        val kvFile = File(gameDir, "diamond-mod-kv/$safeId.json")
        if (kvFile.isFile) {
            targets.add(kvFile)
        }
        for (target in targets) {
            runCatching {
                target.parentFile?.mkdirs()
                val obj = if (target.isFile) {
                    runCatching { JSONObject(target.readText()) }.getOrElse { JSONObject() }
                } else {
                    JSONObject()
                }
                obj.put(key, value)
                val tmp = File(target.parentFile, "${target.name}.tmp")
                tmp.writeText(obj.toString(2))
                if (!tmp.renameTo(target)) {
                    target.writeText(obj.toString(2))
                    tmp.delete()
                }
            }
        }
    }

    private fun overwriteSyncedStores(
        gameDir: File,
        modId: String,
        values: Map<String, String>,
    ) {
        val safeId = sanitizeModId(modId)
        val targets = mutableListOf(File(gameDir, "config/$safeId.json"))
        val legacyFile = File(gameDir, "diamond-mod-configs/$safeId.json")
        if (legacyFile.isFile) {
            targets.add(legacyFile)
        }
        val kvFile = File(gameDir, "diamond-mod-kv/$safeId.json")
        if (kvFile.isFile) {
            targets.add(kvFile)
        }
        val json = JSONObject()
        for ((k, v) in values) {
            json.put(k, v)
        }
        val serialized = json.toString(2)
        for (target in targets) {
            runCatching {
                target.parentFile?.mkdirs()
                val tmp = File(target.parentFile, "${target.name}.tmp")
                tmp.writeText(serialized)
                if (!tmp.renameTo(target)) {
                    target.writeText(serialized)
                    tmp.delete()
                }
            }
        }
    }

    private fun normalizeValueLocally(raw: String, type: DmodSettingType): String {
        val trimmed = raw.trim()
        return when (type) {
            DmodSettingType.TOGGLE -> when (trimmed.lowercase()) {
                "true", "1", "yes", "on" -> "true"
                else -> "false"
            }
            DmodSettingType.COLOR -> {
                val hex = trimmed.removePrefix("#")
                if ((hex.length == 6 || hex.length == 8) && hex.all { it.isDigit() || it.lowercaseChar() in 'a'..'f' }) {
                    "#${hex.uppercase()}"
                } else {
                    trimmed
                }
            }
            else -> raw
        }
    }

    private fun parseSchemaJson(
        raw: String,
        fallbackId: String,
        fallbackName: String,
        sourcePath: String,
    ): DmodConfigSchema {
        return runCatching {
            val obj = JSONObject(raw)
            if (obj.has("error") && !obj.has("mod_id")) {
                return DmodConfigSchema(
                    modId = fallbackId,
                    displayName = fallbackName,
                    fields = emptyList(),
                    values = emptyMap(),
                    pages = emptyList(),
                    sourcePath = sourcePath,
                )
            }
            val modId = obj.optString("mod_id", fallbackId).ifBlank { fallbackId }
            val displayName = obj.optString("display_name", fallbackName).ifBlank { modId }
            val pagesArr = obj.optJSONArray("pages")
            val pages = buildList {
                if (pagesArr != null) {
                    for (i in 0 until pagesArr.length()) {
                        val p = pagesArr.optJSONObject(i) ?: continue
                        val id = p.optString("id", "").trim()
                        val title = p.optString("title", "").trim()
                        if (id.isNotEmpty() && title.isNotEmpty()) {
                            add(
                                DmodSettingsPage(
                                    id = id,
                                    title = title,
                                    icon = p.optString("icon", ""),
                                    category = p.optString("category", ""),
                                ),
                            )
                        }
                    }
                }
            }
            val fieldsArr = obj.optJSONArray("fields")
            val fields = buildList {
                if (fieldsArr != null) {
                    for (i in 0 until fieldsArr.length()) {
                        val f = fieldsArr.optJSONObject(i) ?: continue
                        val parsed = parseSettingFieldObject(f) ?: continue
                        add(parsed)
                    }
                }
            }
            val valuesObj = obj.optJSONObject("values")
            val values = buildMap {
                if (valuesObj != null) {
                    val keys = valuesObj.keys()
                    while (keys.hasNext()) {
                        val k = keys.next()
                        put(k, valuesObj.optString(k, ""))
                    }
                }
            }
            DmodConfigSchema(
                modId = modId,
                displayName = displayName,
                fields = fields,
                values = values,
                pages = pages,
                sourcePath = sourcePath,
            )
        }.getOrElse {
            DmodConfigSchema(
                modId = fallbackId,
                displayName = fallbackName,
                fields = emptyList(),
                values = emptyMap(),
                pages = emptyList(),
                sourcePath = sourcePath,
            )
        }
    }
}
