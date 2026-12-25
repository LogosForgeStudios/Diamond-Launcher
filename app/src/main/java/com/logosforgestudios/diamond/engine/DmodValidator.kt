package com.logosforgestudios.diamond.engine

import androidx.compose.runtime.Immutable
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipFile
import java.util.zip.ZipOutputStream

enum class DmodValidationStatus {
    OK,
    WARN,
    ERROR,
}

@Immutable
data class DmodValidationReport(
    val status: DmodValidationStatus = DmodValidationStatus.OK,
    val errors: List<String> = emptyList(),
    val warnings: List<String> = emptyList(),
    val apiVersion: String = DmodValidator.CURRENT_API_VERSION_STR,
    val exportedHooks: List<String> = emptyList(),
    val importedHostFns: List<String> = emptyList(),
    val wasmBytesSize: Int = 0,
    val modId: String = "",
    val sha256: String = "",
)

@Immutable
data class DmodDiagnostic(
    val code: String,
    val severity: String = "ERROR",
    val message: String,
    val modId: String = "",
)

@Immutable
data class DmodResolutionReport(
    val ok: Boolean = true,
    val loadOrder: List<String> = emptyList(),
    val diagnostics: List<String> = emptyList(),
    val structuredDiagnostics: List<DmodDiagnostic> = emptyList(),
)

object DmodValidator {
    const val API_VERSION_STR = "1.0.1.00"
    const val CURRENT_API_VERSION_STR = "1.0.1.00"

    fun validateArchive(file: File): DmodValidationReport {
        if (!file.isFile) {
            return DmodValidationReport(
                status = DmodValidationStatus.ERROR,
                errors = listOf("Mod archive does not exist: ${file.name}"),
            )
        }
        val raw = HorizonNativeBridge.verifyDmodFile(file.absolutePath)
        if (raw.isNullOrBlank()) {
            return DmodValidationReport(
                status = DmodValidationStatus.ERROR,
                errors = listOf("Native dmod core verifier unavailable"),
            )
        }
        return parseReportJson(raw)
    }

    fun scanAndResolve(modsDir: File): DmodResolutionReport {
        val raw = HorizonNativeBridge.scanAndResolveModsDir(modsDir.absolutePath)
        if (raw.isNullOrBlank()) {
            return DmodResolutionReport(
                ok = false,
                diagnostics = listOf("Native dmod core resolver unavailable"),
            )
        }
        return runCatching {
            val obj = JSONObject(raw)
            val ok = obj.optBoolean("ok", false)
            val orderArr = obj.optJSONArray("load_order")
            val order = buildList {
                if (orderArr != null) {
                    for (i in 0 until orderArr.length()) {
                        val s = orderArr.optString(i, "")
                        if (s.isNotBlank()) add(s)
                    }
                }
            }
            val diagArr = obj.optJSONArray("diagnostics")
            val structured = buildList {
                if (diagArr != null) {
                    for (i in 0 until diagArr.length()) {
                        val d = diagArr.optJSONObject(i) ?: continue
                        val code = d.optString("code", "ERR")
                        val severity = d.optString("severity", "ERROR").uppercase()
                        val msg = d.optString("message", "")
                        val modId = d.optString("mod_id", "").takeIf { it != "null" } ?: ""
                        if (msg.isNotBlank()) {
                            add(DmodDiagnostic(code = code, severity = severity, message = msg, modId = modId))
                        }
                    }
                }
            }
            val diags = structured.map { d ->
                if (d.modId.isNotBlank()) "[${d.code}] (${d.modId}) ${d.message}" else "[${d.code}] ${d.message}"
            }
            DmodResolutionReport(
                ok = ok,
                loadOrder = order,
                diagnostics = diags,
                structuredDiagnostics = structured,
            )
        }.getOrElse {
            DmodResolutionReport(ok = false, diagnostics = listOf("Failed to parse dmod resolution report"))
        }
    }

    private fun parseReportJson(raw: String): DmodValidationReport {
        return runCatching {
            val obj = JSONObject(raw)
            if (obj.has("error") && !obj.has("status")) {
                return DmodValidationReport(
                    status = DmodValidationStatus.ERROR,
                    errors = listOf(obj.optString("error", "Verification failed")),
                )
            }
            val status = when (obj.optString("status", "ERROR").uppercase()) {
                "OK" -> DmodValidationStatus.OK
                "WARN" -> DmodValidationStatus.WARN
                else -> DmodValidationStatus.ERROR
            }
            val errors = jsonStringList(obj, "errors")
            val warnings = jsonStringList(obj, "warnings")
            val exportedHooks = jsonStringList(obj, "exported_hooks")
            val importedHostFns = jsonStringList(obj, "imported_host_fns")
            DmodValidationReport(
                status = status,
                errors = errors,
                warnings = warnings,
                apiVersion = obj.opt("api_version")?.toString()?.takeIf { it != "null" && it.isNotBlank() } ?: CURRENT_API_VERSION_STR,
                exportedHooks = exportedHooks,
                importedHostFns = importedHostFns,
                wasmBytesSize = obj.optInt("wasm_bytes_size", 0),
                modId = obj.optString("mod_id", ""),
                sha256 = obj.optString("sha256", ""),
            )
        }.getOrElse {
            DmodValidationReport(
                status = DmodValidationStatus.ERROR,
                errors = listOf("Failed to parse native dmod verification report"),
            )
        }
    }

    private fun jsonStringList(obj: JSONObject, key: String): List<String> {
        val arr = obj.optJSONArray(key) ?: return emptyList()
        return buildList(arr.length()) {
            for (i in 0 until arr.length()) {
                val s = arr.optString(i, "")
                if (s.isNotBlank()) add(s)
            }
        }
    }

    fun isOutdatedApiVersion(apiVersion: String?): Boolean {
        val cleaned = apiVersion?.trim().orEmpty()
        if (cleaned.isEmpty()) return true
        return !cleaned.equals(CURRENT_API_VERSION_STR, ignoreCase = true)
    }

    fun readManifestApiVersion(file: File): String? {
        if (!file.isFile) return null
        return runCatching {
            ZipFile(file).use { zf ->
                val entry = zf.getEntry("dmod.json")
                    ?: zf.getEntry("diamond.mod.json")
                    ?: zf.getEntry("mod.json")
                    ?: return@use null
                val raw = zf.getInputStream(entry).bufferedReader(Charsets.UTF_8).use { it.readText() }
                val obj = JSONObject(raw)
                obj.optString("api_version", "").takeIf { it.isNotBlank() }
                    ?: obj.optString("apiVersion", "").takeIf { it.isNotBlank() }
            }
        }.getOrNull()
    }

    fun migrateModArchive(file: File): Result<String> = runCatching {
        require(file.isFile) { "Mod archive not found: ${file.name}" }
        val backupFile = File(file.parentFile, "${file.name}.bak")
        if (!backupFile.exists()) {
            file.copyTo(backupFile, overwrite = false)
        }
        val tempFile = File(file.parentFile, "${file.name}.migrating.tmp")
        var updatedManifest = false
        ZipFile(file).use { zf ->
            ZipOutputStream(FileOutputStream(tempFile)).use { zos ->
                val entries = zf.entries()
                while (entries.hasMoreElements()) {
                    val entry = entries.nextElement()
                    val name = entry.name
                    if (name == "dmod.json" || name == "diamond.mod.json" || name == "mod.json") {
                        val raw = zf.getInputStream(entry).bufferedReader(Charsets.UTF_8).use { it.readText() }
                        val obj = JSONObject(raw)
                        obj.put("api_version", CURRENT_API_VERSION_STR)
                        if (!obj.has("schema_version")) {
                            obj.put("schema_version", 1)
                        }
                        if (!obj.has("wasm") && obj.has("entry")) {
                            obj.put("wasm", obj.optString("entry", "mod.wasm"))
                        }
                        val outBytes = obj.toString(2).toByteArray(Charsets.UTF_8)
                        zos.putNextEntry(ZipEntry(name))
                        zos.write(outBytes)
                        zos.closeEntry()
                        updatedManifest = true
                    } else {
                        zos.putNextEntry(ZipEntry(name))
                        if (!entry.isDirectory) {
                            zf.getInputStream(entry).use { it.copyTo(zos) }
                        }
                        zos.closeEntry()
                    }
                }
            }
        }
        require(updatedManifest) { "No dmod.json manifest found inside ${file.name}" }
        if (!tempFile.renameTo(file)) {
            tempFile.copyTo(file, overwrite = true)
            tempFile.delete()
        }
        CURRENT_API_VERSION_STR
    }
}
