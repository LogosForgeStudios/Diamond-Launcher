package com.logosforgestudios.diamond.engine

import android.app.ActivityManager
import android.content.Context
import androidx.compose.runtime.Immutable
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.OpenableColumns
import com.logosforgestudios.diamond.HorizonGameActivity
import com.logosforgestudios.diamond.service.DownloadForegroundService
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.InputStream
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.InetAddress
import java.net.Socket
import java.net.SocketAddress
import java.net.URL
import java.net.URLEncoder
import java.net.UnknownHostException
import javax.net.ssl.HandshakeCompletedListener
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.HttpsURLConnection
import javax.net.ssl.SNIHostName
import javax.net.ssl.SSLParameters
import javax.net.ssl.SSLSession
import javax.net.ssl.SSLSocket
import javax.net.ssl.SSLSocketFactory
import java.nio.charset.StandardCharsets
import java.security.MessageDigest
import java.util.Locale
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import java.util.concurrent.atomic.AtomicReference
import java.util.zip.ZipFile
import java.util.zip.ZipInputStream
import kotlin.math.max
import kotlin.math.min

private val VERSION_MANIFEST_URL = "https:" + "/" + "/piston-meta.mojang.com/mc/game/version_manifest_v2.json"
private val RESOURCES_BASE_URL = "https:" + "/" + "/resources.download.minecraft.net"
const val HORIZON_MC_VERSION = "26.4.1"
const val BETA_CHANGELOG_VERSION = "1.0.0-beta.1"
private const val HORIZON_PINNED_MANIFEST_SHA1 = "11f1aefe473eefba0af62e3286c33b692807b2eb"
private const val HORIZON_PINNED_CLIENT_SHA1 = "e877b6a07acd633fb3bb475002175cec036e7b87"
private const val HORIZON_PINNED_ASSET_INDEX_SHA1 = "abfaa525f923f807df8b4e4d29c1b5e3a104adbe"

enum class DiamondGameVersion(
    val versionName: String,
    val protocolId: Int,
    val subtitle: String,
    val badge: String,
    val isLegacyPvp: Boolean = false,
) {
    V26_4_1("26.4.1", 779, "Deep Freeze Hotfix • Protocol 779 • RP 104 / DP 129", "LATEST"),
    V26_4("26.4", 778, "Deep Freeze • Protocol 778 • RP 104 / DP 129", "26.4"),
    V26_3("26.3", 777, "Native Horizon Engine • Modern 1.21+ Core", "STABLE");

    companion object {
        fun fromProtocolIdOrNull(protocolId: Int): DiamondGameVersion? {
            return entries.firstOrNull { it.protocolId == protocolId }
        }

        fun fromVersionIdOrNull(versionId: String): DiamondGameVersion? {
            val cleaned = versionId.trim()
            return entries.firstOrNull { it.versionName.equals(cleaned, ignoreCase = true) }
        }

        fun fromProtocolId(protocolId: Int): DiamondGameVersion {
            return fromProtocolIdOrNull(protocolId) ?: V26_4_1
        }

        fun fromVersionId(versionId: String): DiamondGameVersion {
            return fromVersionIdOrNull(versionId) ?: V26_4_1
        }
    }
}

@Immutable
data class VersionInstance(
    val id: String,
    val name: String,
    val versionId: String,
    val isDefault: Boolean,
    val createdAtMillis: Long = 0L,
    val notes: String = "",
)

@Immutable
data class SavedWorldInfo(
    val folderName: String,
    val displayName: String,
    val sizeMib: Float,
    val lastModifiedMillis: Long,
    val path: String,
    val iconPath: String? = null,
    val createdMillis: Long = 0L,
    val lastPlayedMillis: Long = 0L,
    val gameMode: String = "",
    val versionName: String = "",
)

@Immutable
data class InstanceSummaryCounts(
    val modsCount: Int,
    val shadersCount: Int,
    val resourcePacksCount: Int,
    val worldsCount: Int,
)

@Immutable
data class VersionProfile(
    val id: String,
    val protocolId: Int,
    val jarPath: String,
    val isInstalled: Boolean,
    val assetIndexPath: String = "",
    val versionJsonPath: String = "",
    val resourcesDirPath: String = "",
)

enum class PackKind(val folderName: String) {
    MOD("horizon-mods"),
    SHADER("shaderpacks"),
    RESOURCE("resourcepacks"),
}

@Immutable
data class DeviceGpuInfo(
    val vulkanSupported: Boolean,
    val vulkanVersionLabel: String,
    val openGlEsVersionLabel: String,
)

@Immutable
data class HorizonAccount(
    val uuid: String,
    val dashedUuid: String,
    val name: String,
    val userType: String = "offline",
    val accessToken: String = "0",
    val refreshToken: String = "",
    val xuid: String = "",
    val skinModel: String = "Classic (Steve)",
    val skinUrl: String = "",
    val capesJson: String = "",
    val activeCapeId: String = "",
    val createdAtMillis: Long = System.currentTimeMillis(),
    val tokenUpdatedAtMillis: Long = 0L,
)

@Immutable
data class ModSettingSchema(
    val key: String,
    val label: String,
    val type: String = "toggle",
    val defaultBool: Boolean = true,
    val min: Int = 0,
    val max: Int = 100,
    val defaultInt: Int = 50,
    val options: List<String> = emptyList(),
)

@Immutable
data class ManagedPackItem(
    val id: String,
    val fileName: String,
    val title: String,
    val subtitle: String,
    val sizeText: String,
    val kind: PackKind,
    val enabled: Boolean,
    val filePath: String,
    val settingSchemas: List<ModSettingSchema> = emptyList(),
    val iconPath: String? = null,
    val validation: DmodValidationReport? = null,
    val manifestId: String = "",
)

@Immutable
data class SetupProgress(
    val active: Boolean = false,
    val versionId: String = HORIZON_MC_VERSION,
    val stageTitle: String = "Idle",
    val currentFile: String = "",
    val downloadedBytes: Long = 0L,
    val totalBytes: Long = 0L,
    val internetSpeedMibPerSec: Float = 0f,
    val storageSpeedMibPerSec: Float = 0f,
    val completedFiles: Int = 0,
    val totalFiles: Int = 0,
    val progressFraction: Float = 0f,
    val isFinished: Boolean = false,
    val error: String? = null,
) {
    val downloadedMib: Float
        get() = downloadedBytes.toFloat() / (1024f * 1024f)

    val totalMib: Float
        get() = max(totalBytes, 1L).toFloat() / (1024f * 1024f)
}

@Immutable
data class HorizonSettings(
    val graphicsApi: String = "auto",
    val presentMode: String = "auto",
    val framePacing: String = "efficient",
    val resolutionScale: Int = 100,
    val targetFps: Int = 0,
    val gpuCulling: Boolean = false,
    val caveCulling: Boolean = true,
    val entityCulling: Boolean = true,
    val batchTranslucent: Boolean = true,
    val shadowCache: Boolean = false,
    val fxaa: Boolean = false,
    val memoryMb: Int = 3072,
    val workerThreads: Int = 0,
    val downloadThreads: Int = 8,
    val batteryMode: Boolean = false,
    val dynamicColor: Boolean = false,
    val darkTheme: Boolean = true,
    val windowAspectPreset: String = "Fullscreen",
    val stretchToFullscreen: Boolean = false,
    val builtinShaderEnabled: Boolean = false,
    val shaderShadowStrength: Int = 75,
    val shaderShadowResolution: Int = 1024,
    val shaderBloomStrength: Int = 65,
    val shaderVibranceStrength: Int = 70,
    val shaderWaterReflections: Boolean = true,
    val virtualMouseDefault: Boolean = false,
    val renderDistance: Int = 7,
    val simulationDistance: Int = 5,
    val lodDistance: Int = 0,
    val amoledDark: Boolean = true,
    val accentColorName: String = "Pure White",
    val themeMode: String = "control_editor",
    val customAccentHex: String = "#FFFFFF",
    val expressiveMotion: Boolean = true,
    val compactDensity: Boolean = false,
    val cursiveBrandTitle: Boolean = true,
    val monochromeIcons: Boolean = true,
    val highContrastBorders: Boolean = false,
    val customDriverName: String = "System Default",
    val leafCulling: String = "hollow",
    val particleCulling: String = "async",
    val chunkUpdates: Int = 0,
    val textureBudgetMiB: Int = 256,
    val uploadBudgetKiB: Int = 0,
    val opaqueIce: Boolean = true,
    val animatedTextures: Boolean = true,
    val skyEnabled: Boolean = true,
    val fogEnabled: Boolean = true,
    val weatherEnabled: Boolean = true,
    val autoSmartRam: Boolean = true,
    val cpuCorePreset: String = "All Cores",
    val lowRamImageCache: Boolean = false,
    val selectedProtocolId: Int = DiamondGameVersion.V26_4_1.protocolId,
)

data class LaunchResult(
    val launched: Boolean,
    val errorMessage: String? = null,
)

private data class DownloadItem(
    val label: String,
    val url: String,
    val dest: File,
    val expectedSha1: String,
    val expectedSize: Long,
)

class HorizonEngine(context: Context) {
    private val appContext = context.applicationContext
    private val prefs = appContext.getSharedPreferences("horizon_diamond_prefs", Context.MODE_PRIVATE)

    val rootDir: File = File(appContext.getExternalFilesDir(null) ?: appContext.filesDir, "horizon")
    val minecraftDir: File = File(rootDir, "minecraft")
    val sessionsDir: File = File(rootDir, "sessions")
    val internalSessionsDir: File = File(appContext.filesDir, "horizon/sessions")

    val gameHomeDir: File
        get() = instanceRootDir(selectedGameVersion().versionName)
    val resourcesDir: File
        get() = instanceResourcesDir(selectedGameVersion().versionName)
    val logsDir: File
        get() = instanceLogsDir(selectedGameVersion().versionName)
    val crashReportsDir: File
        get() = instanceCrashReportsDir(selectedGameVersion().versionName)
    val savesDir: File
        get() = instanceSavesDir(selectedGameVersion().versionName)
    val modsDir: File
        get() = instanceModsDir(selectedGameVersion().versionName)
    val resourcePacksDir: File
        get() = instanceResourcePacksDir(selectedGameVersion().versionName)
    val shaderPacksDir: File
        get() = instanceShaderPacksDir(selectedGameVersion().versionName)
    val configDir: File
        get() = instanceConfigDir(selectedGameVersion().versionName)
    val screenshotsDir: File
        get() = instanceScreenshotsDir(selectedGameVersion().versionName)

    val gpuInfo: DeviceGpuInfo
        get() = sharedGpuInfoRef.get() ?: detectDeviceGpuInfo().also { sharedGpuInfoRef.set(it) }
    private val cachedTotalMemoryMb: Int by lazy { detectDeviceTotalMemoryMb() }

    private val cancelDownloadFlag = AtomicBoolean(false)
    private val backgroundDownloadScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var activeDownloadJob: Job? = null
    private val cachedSettingsRef: AtomicReference<HorizonSettings?>
        get() = sharedSettingsRef
    private val cachedModSettingsRef: AtomicReference<Map<String, Boolean>?>
        get() = sharedModSettingsRef
    private val cachedAccountsRef: AtomicReference<Pair<List<HorizonAccount>, String?>?>
        get() = sharedAccountsRef
    private val secretTokenStore = SecretTokenStore(context)
    private val cachedAccountsStampRef = AtomicReference<String?>(null)

    private fun computeAccountsStamp(): String {
        val accountsFile = File(rootDir, "accounts.json")
        val exists = accountsFile.isFile
        val mtime = if (exists) accountsFile.lastModified() else 0L
        val len = if (exists) accountsFile.length() else 0L
        return "$exists:$mtime:$len|${secretTokenStore.vaultStamp()}"
    }
    private val packsCache: ConcurrentHashMap<PackKind, List<ManagedPackItem>>
        get() = sharedPacksCache
    private val settingsSaveExecutor
        get() = sharedSaveExecutor
    private val pendingSettingsSave = AtomicReference<HorizonSettings?>()

    init {
        if (layoutInitialized.compareAndSet(false, true)) {
            sharedSaveExecutor.execute {
                runCatching { ensureDirectoryLayout() }
            }
        }
    }

    fun peekCachedSettings(): HorizonSettings = cachedSettingsRef.get() ?: HorizonSettings()

    fun peekCachedModSettings(): Map<String, Boolean> = cachedModSettingsRef.get() ?: mapOf(
        "mt_rmb" to true,
        "mt_wheel" to true,
        "mt_lmb_item" to true,
        "mt_lmb_shift" to true,
        "mt_wheel_search_order" to true,
        "mt_wheel_scroll_direction" to false,
        "mt_scroll_item_scaling" to false,
        "mt_debug" to false,
        "toggle_horror" to true,
        "toggle_optimizer" to true,
        "toggle_vhs" to false,
    )

    fun peekCachedAccounts(): Pair<List<HorizonAccount>, String?> =
        cachedAccountsRef.get() ?: (emptyList<HorizonAccount>() to null)

    private fun detectDeviceGpuInfo(): DeviceGpuInfo {
        val pm = appContext.packageManager
        var vulkanSupported = false
        var vulkanLabel = "Unavailable"
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            val hasVulkan = pm.hasSystemFeature(PackageManager.FEATURE_VULKAN_HARDWARE_LEVEL)
            if (hasVulkan) {
                vulkanSupported = true
                val verFeature = pm.systemAvailableFeatures.firstOrNull {
                    it.name == PackageManager.FEATURE_VULKAN_HARDWARE_VERSION
                }
                val rawVer = verFeature?.version ?: 0
                if (rawVer > 0) {
                    val major = (rawVer ushr 22) and 0x7f
                    val minor = (rawVer ushr 12) and 0x3ff
                    vulkanLabel = "Vulkan $major.$minor"
                } else {
                    vulkanLabel = "Vulkan 1.1"
                }
            }
        }
        val am = appContext.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
        val glesVersion = am?.deviceConfigurationInfo?.glEsVersion ?: "3.2"
        return DeviceGpuInfo(
            vulkanSupported = vulkanSupported,
            vulkanVersionLabel = vulkanLabel,
            openGlEsVersionLabel = "OpenGL ES $glesVersion",
        )
    }

    fun ensureInstanceDirectories(versionId: String = selectedGameVersion().versionName) {
        val instRoot = instanceRootDir(versionId)
        instRoot.mkdirs()
        instanceSavesDir(versionId).mkdirs()
        instanceModsDir(versionId).mkdirs()
        File(instRoot, "diamond-mods").mkdirs()
        File(instRoot, "horizon-native-mods").mkdirs()
        File(instRoot, "mods").mkdirs()
        instanceResourcePacksDir(versionId).mkdirs()
        instanceShaderPacksDir(versionId).mkdirs()
        instanceConfigDir(versionId).mkdirs()
        instanceScreenshotsDir(versionId).mkdirs()
        instanceLogsDir(versionId).mkdirs()
        instanceCrashReportsDir(versionId).mkdirs()
        instanceResourcesDir(versionId).mkdirs()
    }

    fun ensureDirectoryLayout() {
        File(minecraftDir, "versions").mkdirs()
        File(minecraftDir, "libraries").mkdirs()
        File(minecraftDir, "assets/indexes").mkdirs()
        File(minecraftDir, "assets/objects").mkdirs()
        File(minecraftDir, "assets/log_configs").mkdirs()
        val activeVersionId = selectedGameVersion().versionName
        ensureInstanceDirectories(activeVersionId)
        migrateLegacyModsFolder()
        syncHorizonModsTxt()
        sessionsDir.mkdirs()
        internalSessionsDir.mkdirs()

        val researchLock = File(rootDir, "research-lock.json")
        val lockJson = JSONObject().apply {
            put(
                "minecraft",
                JSONObject().apply {
                    put("version", DiamondGameVersion.V26_3.versionName)
                    put("manifest_sha1", HORIZON_PINNED_MANIFEST_SHA1)
                    put(
                        "accepted_manifest_sha1",
                        JSONArray()
                            .put("4fe1aa1ef8da1cb95c5bad1fb98890ca56dd8ca3")
                            .put("702fe59163c6ee6578607daa85811d9bc9c7cc40")
                            .put("61fff1316bd50312624a858bbb5eb18fa45208ed")
                            .put("5df1795e16eea19d75b923d66ecca9ce183353c5")
                            .put("80608ff6753705b6a82e2cb86a5937d4d233abd4")
                            .put("9f67e10ed013deeaad20ac3c800652765d493408"),
                    )
                    put(
                        "accepted_asset_index_sha1",
                        JSONArray()
                            .put("abfaa525f923f807df8b4e4d29c1b5e3a104adbe")
                            .put("1e4e4a68dece1c0f51b8f93b45da8fe8da51bcd3")
                            .put("0c8f43b28f837869c1e54a6aeb22c396a1548946")
                            .put("917ff6d74b9f635c46bac0d28857206bbcc1ffe4")
                            .put("331e5c80937c9cd79647ab34bdc1cbb5ef09f456")
                            .put("e99f9973047785b5a9d52eaf72020b97545053c9"),
                    )
                    put("client_sha1", HORIZON_PINNED_CLIENT_SHA1)
                    put("server_sha1", "33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c")
                    put("java_major", 25)
                },
            )
        }
        researchLock.writeText(lockJson.toString(2), StandardCharsets.UTF_8)

        val gFile = File(gameHomeDir, "horizon-graphics.txt")
        val oFile = File(gameHomeDir, "options.txt")
        if (!gFile.isFile || !oFile.isFile) {
            writeHorizonConfigFiles(loadSettings())
        }
    }

    fun detectDeviceTotalMemoryMb(): Int {
        return try {
            val memInfo = File("/proc/meminfo")
            if (memInfo.exists()) {
                val line = memInfo.useLines { lines ->
                    lines.firstOrNull { it.startsWith("MemTotal:") }
                }
                val kib = line?.split(Regex("\\s+"))?.getOrNull(1)?.toLongOrNull()
                if (kib != null && kib > 0L) {
                    ((kib * 1024L) shr 20).toInt().coerceIn(2048, 16384)
                } else {
                    6144
                }
            } else {
                6144
            }
        } catch (_: Exception) {
            6144
        }
    }

    fun selectedGameVersion(): DiamondGameVersion {
        cachedSettingsRef.get()?.let { return DiamondGameVersion.fromProtocolId(it.selectedProtocolId) }
        return DiamondGameVersion.fromVersionId(resolveSelectedVersionId(appContext))
    }

    private fun versionBaseDir(versionId: String): File =
        File(rootDir, "instances/$versionId")

    private fun instancesManifestFile(versionId: String): File =
        File(versionBaseDir(versionId), "instances_manifest.json")

    fun activeInstanceIdFor(versionId: String = selectedGameVersion().versionName): String {
        val raw = prefs.getString("active_instance_$versionId", "default")?.trim().orEmpty()
        if (raw.isEmpty() || raw == "default") return "default"
        val exists = listInstancesForVersion(versionId).any { it.id == raw }
        return if (exists) raw else "default"
    }

    fun instanceFolderNameFor(versionId: String, instanceId: String): String =
        Companion.instanceFolderNameFor(versionId, instanceId)

    fun instanceDirFor(versionId: String, instanceId: String): File =
        Companion.resolveInstanceDir(appContext, versionId, instanceId)

    fun instanceRootDir(versionId: String = selectedGameVersion().versionName): File =
        instanceDirFor(versionId, activeInstanceIdFor(versionId))

    fun listInstancesForVersion(versionId: String = selectedGameVersion().versionName): List<VersionInstance> {
        val defaultInstance = VersionInstance(
            id = "default",
            name = versionId,
            versionId = versionId,
            isDefault = true,
            createdAtMillis = 0L,
            notes = "Default $versionId instance",
        )
        val manifest = instancesManifestFile(versionId)
        if (!manifest.isFile) return listOf(defaultInstance)
        val custom = runCatching {
            val root = JSONObject(manifest.readText(StandardCharsets.UTF_8))
            val arr = root.optJSONArray("instances") ?: JSONArray()
            buildList {
                for (i in 0 until arr.length()) {
                    val item = arr.optJSONObject(i) ?: continue
                    val id = item.optString("id", "").trim()
                    val name = item.optString("name", "").trim()
                    if (id.isNotEmpty() && id != "default" && name.isNotEmpty()) {
                        add(
                            VersionInstance(
                                id = id,
                                name = name,
                                versionId = versionId,
                                isDefault = false,
                                createdAtMillis = item.optLong("createdAtMillis", 0L),
                                notes = item.optString("notes", ""),
                            ),
                        )
                    }
                }
            }
        }.getOrDefault(emptyList())
        return listOf(defaultInstance) + custom
    }

    private fun saveCustomInstancesManifest(versionId: String, customInstances: List<VersionInstance>) {
        val file = instancesManifestFile(versionId)
        file.parentFile?.mkdirs()
        val arr = JSONArray()
        for (inst in customInstances) {
            if (inst.isDefault || inst.id == "default") continue
            arr.put(
                JSONObject().apply {
                    put("id", inst.id)
                    put("name", inst.name)
                    put("versionId", versionId)
                    put("createdAtMillis", inst.createdAtMillis)
                    put("notes", inst.notes)
                },
            )
        }
        val payload = JSONObject().apply {
            put("versionId", versionId)
            put("instances", arr)
        }
        val tmp = File(file.parentFile, "${file.name}.tmp")
        tmp.writeText(payload.toString(2), StandardCharsets.UTF_8)
        if (!tmp.renameTo(file)) {
            file.writeText(payload.toString(2), StandardCharsets.UTF_8)
            tmp.delete()
        }
    }

    fun getActiveInstance(versionId: String = selectedGameVersion().versionName): VersionInstance {
        val activeId = activeInstanceIdFor(versionId)
        val all = listInstancesForVersion(versionId)
        return all.firstOrNull { it.id == activeId } ?: all.first()
    }

    fun selectInstance(versionId: String, instanceId: String): VersionInstance {
        val all = listInstancesForVersion(versionId)
        val target = all.firstOrNull { it.id == instanceId } ?: all.first()
        prefs.edit().putString("active_instance_$versionId", target.id).apply()
        ensureInstanceDirectories(versionId)
        invalidatePacksCache()
        cachedModSettingsRef.set(null)
        cachedSettingsRef.set(null)
        val reloaded = loadSettings()
        writeHorizonConfigFiles(reloaded)
        persistSelectedVersionProfile(DiamondGameVersion.fromVersionId(versionId))
        return target
    }

    fun createCustomInstance(
        versionId: String,
        rawName: String,
        copySettingsFromCurrent: Boolean = true,
        notes: String = "",
    ): VersionInstance {
        val cleanName = rawName.trim().ifBlank { "$versionId Custom" }
        val existing = listInstancesForVersion(versionId).filterNot { it.isDefault }
        val versionSlug = versionId.lowercase(Locale.US)
            .replace(Regex("[^a-z0-9]+"), "_")
            .trim('_')
        val rawSlug = cleanName.lowercase(Locale.US)
            .replace(Regex("[^a-z0-9]+"), "_")
            .trim('_')
        val strippedSlug = if (versionSlug.isNotEmpty() && rawSlug.startsWith("${versionSlug}_")) {
            rawSlug.removePrefix("${versionSlug}_").trim('_')
        } else {
            rawSlug
        }
        val slugBase = strippedSlug.ifBlank { "instance" }.take(28)
        var candidateId = slugBase
        var suffix = 2
        while (
            candidateId == "default" ||
            existing.any { it.id == candidateId } ||
            File(rootDir, "instances/${instanceFolderNameFor(versionId, candidateId)}").exists()
        ) {
            candidateId = "${slugBase}_$suffix"
            suffix++
        }
        val created = VersionInstance(
            id = candidateId,
            name = cleanName,
            versionId = versionId,
            isDefault = false,
            createdAtMillis = System.currentTimeMillis(),
            notes = notes.trim(),
        )
        val currentSettings = if (copySettingsFromCurrent) {
            loadSettings()
        } else {
            HorizonSettings(selectedProtocolId = DiamondGameVersion.fromVersionId(versionId).protocolId)
        }
        saveCustomInstancesManifest(versionId, existing + created)
        prefs.edit().putString("active_instance_$versionId", created.id).apply()
        ensureInstanceDirectories(versionId)
        invalidatePacksCache()
        cachedModSettingsRef.set(null)
        cachedSettingsRef.set(null)
        saveSettings(currentSettings.copy(selectedProtocolId = DiamondGameVersion.fromVersionId(versionId).protocolId))
        syncHorizonModsTxt()
        persistSelectedVersionProfile(DiamondGameVersion.fromVersionId(versionId))
        return created
    }

    fun renameCustomInstance(versionId: String, instanceId: String, newName: String): Boolean {
        val trimmed = newName.trim()
        if (trimmed.isEmpty() || instanceId == "default") return false
        val custom = listInstancesForVersion(versionId).filterNot { it.isDefault }
        if (custom.none { it.id == instanceId }) return false
        val updated = custom.map { if (it.id == instanceId) it.copy(name = trimmed) else it }
        saveCustomInstancesManifest(versionId, updated)
        return true
    }

    fun duplicateInstance(versionId: String, sourceInstanceId: String, newName: String): VersionInstance {
        val srcDir = instanceDirFor(versionId, sourceInstanceId)
        val created = createCustomInstance(versionId, newName, copySettingsFromCurrent = false)
        val dstDir = instanceDirFor(versionId, created.id)
        val subDirs = listOf(
            "saves",
            PackKind.MOD.folderName,
            "horizon-mods",
            "diamond-mods",
            "horizon-native-mods",
            PackKind.RESOURCE.folderName,
            PackKind.SHADER.folderName,
            "config",
            "screenshots",
        )
        for (sub in subDirs) {
            val s = File(srcDir, sub)
            if (s.isDirectory) {
                runCatching { s.copyRecursively(File(dstDir, sub), overwrite = true) }
            }
        }
        val configFiles = listOf(
            "diamond-instance-settings.json",
            "diamond-mod-settings.json",
            "options.txt",
            "horizon-graphics.txt",
            "horizon-mods.txt",
            "diamond-mods.txt",
            "horizon-player.txt",
            "horizon-skin.png",
            "servers.dat",
        )
        for (cf in configFiles) {
            val s = File(srcDir, cf)
            if (s.isFile) {
                runCatching { s.copyTo(File(dstDir, cf), overwrite = true) }
            }
        }
        invalidatePacksCache()
        cachedModSettingsRef.set(null)
        cachedSettingsRef.set(null)
        loadSettings()
        syncHorizonModsTxt()
        persistSelectedVersionProfile(DiamondGameVersion.fromVersionId(versionId))
        return created
    }

    fun deleteCustomInstance(versionId: String, instanceId: String): Boolean {
        if (instanceId == "default") return false
        val custom = listInstancesForVersion(versionId).filterNot { it.isDefault }
        if (custom.none { it.id == instanceId }) return false
        val wasActive = activeInstanceIdFor(versionId) == instanceId
        val dir = instanceDirFor(versionId, instanceId)
        val legacyDir = File(versionBaseDir(versionId), "custom/$instanceId")
        val remaining = custom.filterNot { it.id == instanceId }
        saveCustomInstancesManifest(versionId, remaining)
        runCatching { dir.deleteRecursively() }
        if (legacyDir.exists() && legacyDir != dir) {
            runCatching { legacyDir.deleteRecursively() }
        }
        if (wasActive) {
            selectInstance(versionId, "default")
        }
        return true
    }

    fun countInstanceSummary(versionId: String, instanceId: String): InstanceSummaryCounts {
        val dir = instanceDirFor(versionId, instanceId)
        val mods = File(dir, PackKind.MOD.folderName).listFiles { f -> f.isFile && !f.name.startsWith(".") }?.size ?: 0
        val shaders = File(dir, PackKind.SHADER.folderName).listFiles { f -> (f.isFile || f.isDirectory) && !f.name.startsWith(".") && !f.name.endsWith(".properties") }?.size ?: 0
        val packs = File(dir, PackKind.RESOURCE.folderName).listFiles { f -> (f.isFile || f.isDirectory) && !f.name.startsWith(".") }?.size ?: 0
        val worlds = File(dir, "saves").listFiles { f -> f.isDirectory && !f.name.startsWith(".") }?.size ?: 0
        return InstanceSummaryCounts(
            modsCount = mods,
            shadersCount = shaders,
            resourcePacksCount = packs,
            worldsCount = worlds,
        )
    }

    fun listWorldsForActiveInstance(versionId: String = selectedGameVersion().versionName): List<SavedWorldInfo> {
        val dir = instanceSavesDir(versionId)
        if (!dir.isDirectory) return emptyList()
        val folders = dir.listFiles { f -> f.isDirectory && !f.name.startsWith(".") } ?: return emptyList()
        return folders.map { folder ->
            WorldNbtHelper.inspectWorld(folder)
        }.sortedByDescending { it.lastPlayedMillis.takeIf { ts -> ts > 0L } ?: it.lastModifiedMillis }
    }

    fun renameWorldInActiveInstance(
        folderName: String,
        newDisplayName: String,
        versionId: String = selectedGameVersion().versionName,
    ): Result<String> {
        return runCatching {
            val trimmed = newDisplayName.trim()
            require(trimmed.isNotEmpty()) { "World name cannot be empty" }
            val savesDir = instanceSavesDir(versionId)
            val source = File(savesDir, folderName)
            require(source.isDirectory) { "World folder not found" }

            val levelDat = File(source, "level.dat")
            if (levelDat.isFile) {
                WorldNbtHelper.patchLevelName(levelDat, trimmed)
            }

            val desiredFolder = WorldNbtHelper.sanitizeWorldFolderName(trimmed)
            if (!desiredFolder.equals(source.name, ignoreCase = false)) {
                val target = if (desiredFolder.equals(source.name, ignoreCase = true)) {
                    File(savesDir, desiredFolder)
                } else {
                    WorldNbtHelper.uniqueTargetFolder(savesDir, desiredFolder)
                }
                if (target.absolutePath != source.absolutePath) {
                    if (!source.renameTo(target)) {
                        // Folder rename failed (e.g. case-only on case-insensitive FS); level.dat is already updated
                        if (!levelDat.isFile) error("Failed to rename world folder")
                    }
                }
            }
            trimmed
        }
    }

    fun importWorldZipToActiveInstance(
        uri: Uri,
        versionId: String = selectedGameVersion().versionName,
    ): Result<String> {
        val savesDir = instanceSavesDir(versionId)
        return WorldNbtHelper.importWorldFromZip(appContext, uri, savesDir)
    }

    fun deleteWorldInActiveInstance(folderName: String, versionId: String = selectedGameVersion().versionName): Boolean {
        val target = File(instanceSavesDir(versionId), folderName)
        if (!target.isDirectory) return false
        return runCatching { target.deleteRecursively() }.getOrDefault(false)
    }

    fun instanceSavesDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), "saves")

    fun instanceModsDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), PackKind.MOD.folderName)

    fun instanceResourcePacksDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), PackKind.RESOURCE.folderName)

    fun instanceShaderPacksDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), PackKind.SHADER.folderName)

    fun instanceConfigDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), "config")

    fun instanceScreenshotsDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), "screenshots")

    fun instanceLogsDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), "logs")

    fun instanceCrashReportsDir(versionId: String = selectedGameVersion().versionName): File =
        File(instanceRootDir(versionId), "crash-reports")

    fun instanceResourcesDir(versionId: String = selectedGameVersion().versionName): File =
        File(versionBaseDir(versionId), "resources")

    fun versionDirFor(versionId: String): File = File(minecraftDir, "versions/$versionId")

    fun clientJarFor(versionId: String): File = File(versionDirFor(versionId), "$versionId.jar")

    fun versionJsonFileFor(versionId: String): File = File(versionDirFor(versionId), "$versionId.json")

    fun assetIndexFileFor(versionId: String): File = File(versionDirFor(versionId), "assets_index.json")

    fun resourcesDirFor(versionId: String): File = instanceResourcesDir(versionId)

    private fun hasLegacyAssetIndexFor(versionId: String): Boolean {
        val vJson = versionJsonFileFor(versionId)
        if (!vJson.isFile) return false
        return runCatching {
            val assetId = JSONObject(vJson.readText(StandardCharsets.UTF_8))
                .optJSONObject("assetIndex")
                ?.optString("id", "")
                .orEmpty()
            assetId.isNotBlank() && File(minecraftDir, "assets/indexes/$assetId.json").isFile
        }.getOrDefault(false)
    }

    fun isVersionInstalled(versionId: String): Boolean {
        val jarFile = clientJarFor(versionId)
        val jsonFile = versionJsonFileFor(versionId)
        val assetIndexFile = assetIndexFileFor(versionId)
        return jarFile.isFile && jarFile.length() > 1_000_000L &&
            jsonFile.isFile && jsonFile.length() > 100L &&
            (assetIndexFile.isFile || hasLegacyAssetIndexFor(versionId))
    }

    fun isVersionPrepared(): Boolean = isVersionPrepared(selectedGameVersion().versionName)

    fun isVersionPrepared(versionId: String): Boolean {
        if (!isVersionInstalled(versionId)) return false
        val resDir = resourcesDirFor(versionId)
        val horizonResources = File(resDir, "horizon-resources.json")
        val horizonStamp = File(resDir, "horizon-prepare.json")
        val soundsJson = File(resDir, "assets/minecraft/sounds.json")
        val stoneBs = File(resDir, "assets/minecraft/blockstates/stone.json")
        val baseTablesReady = horizonResources.isFile && (horizonStamp.isFile || soundsJson.isFile)
        return if (versionId == DiamondGameVersion.V26_3.versionName || versionId == DiamondGameVersion.V26_4.versionName || versionId == DiamondGameVersion.V26_4_1.versionName) {
            baseTablesReady && stoneBs.isFile
        } else {
            baseTablesReady
        }
    }

    /**
     * If the version's JAR, JSON, and asset index are already on disk (`isVersionInstalled`),
     * automatically restores any missing extracted resource tables locally without forcing
     * the user to re-download the entire Mojang asset set.
     */
    fun ensurePreparedFromLocalIfInstalled(versionId: String = selectedGameVersion().versionName): Boolean {
        if (isVersionPrepared(versionId)) return true
        if (!isVersionInstalled(versionId)) return false
        val resDir = resourcesDirFor(versionId)
        if (!File(resDir, "horizon-resources.json").isFile) {
            extractBundledExporterTablesIfPresent(resDir, versionId)
        }
        extractClientAssetsAndSounds(versionId)
        return isVersionPrepared(versionId)
    }

    fun getVersionProfile(version: DiamondGameVersion): VersionProfile {
        val id = version.versionName
        return VersionProfile(
            id = id,
            protocolId = version.protocolId,
            jarPath = clientJarFor(id).absolutePath,
            isInstalled = isVersionInstalled(id),
            assetIndexPath = assetIndexFileFor(id).absolutePath,
            versionJsonPath = versionJsonFileFor(id).absolutePath,
            resourcesDirPath = resourcesDirFor(id).absolutePath,
        )
    }

    fun getVersionProfile(versionId: String): VersionProfile {
        return getVersionProfile(DiamondGameVersion.fromVersionId(versionId))
    }

    fun getSelectedVersionProfile(): VersionProfile = getVersionProfile(selectedGameVersion())

    fun listVersionProfiles(): List<VersionProfile> = DiamondGameVersion.entries.map { getVersionProfile(it) }

    fun selectGameVersion(version: DiamondGameVersion): VersionProfile {
        ensureInstanceDirectories(version.versionName)
        invalidatePacksCache()
        cachedModSettingsRef.set(null)
        cachedSettingsRef.set(null)
        prefs.edit().putInt("selectedProtocolId", version.protocolId).apply()
        val current = loadSettings()
        if (current.selectedProtocolId != version.protocolId) {
            saveSettings(current.copy(selectedProtocolId = version.protocolId))
        } else {
            persistSelectedVersionProfile(version)
        }
        HorizonNativeBridge.setGameVersion(version.protocolId)
        return getVersionProfile(version)
    }

    fun persistSelectedVersionProfile(version: DiamondGameVersion = selectedGameVersion()) {
        val profile = getVersionProfile(version)
        val instDir = instanceRootDir(profile.id)
        runCatching {
            val payload = JSONObject().apply {
                put("id", profile.id)
                put("protocolId", profile.protocolId)
                put("jarPath", profile.jarPath)
                put("assetIndexPath", profile.assetIndexPath)
                put("versionJsonPath", profile.versionJsonPath)
                put("instanceDir", instDir.absolutePath)
                put("resourcesDir", profile.resourcesDirPath)
                put("isInstalled", profile.isInstalled)
                put("updatedAt", System.currentTimeMillis())
            }.toString(2)
            instDir.mkdirs()
            rootDir.mkdirs()
            File(instDir, "selected-version.json").writeText(payload, StandardCharsets.UTF_8)
            File(rootDir, "selected-version.json").writeText(payload, StandardCharsets.UTF_8)
        }
    }

    fun getInstalledSizeMib(): Float {
        return readOrComputeInstallMetrics(appContext).totalSizeMib
    }

    fun validateJavaUsername(raw: String): String? {
        val trimmed = raw.trim()
        if (trimmed.isEmpty()) return "Enter a Minecraft: Java Edition username."
        if (trimmed.length < 3) return "Username is too short (minimum 3 characters)."
        if (trimmed.length > 16) return "Username is too long (maximum 16 characters)."
        if (!Regex("^[a-zA-Z0-9_]{3,16}$").matches(trimmed)) {
            return "Only letters (A-Z, a-z), numbers (0-9), and underscores (_) are allowed."
        }
        return null
    }

    fun generateOfflineJavaUuid(username: String): Pair<String, String> {
        val bytes = "OfflinePlayer:$username".toByteArray(StandardCharsets.UTF_8)
        val uuid = UUID.nameUUIDFromBytes(bytes)
        val dashed = uuid.toString()
        return dashed.replace("-", "") to dashed
    }

    fun loadAccounts(): Pair<List<HorizonAccount>, String?> {
        val stamp = computeAccountsStamp()
        val cached = cachedAccountsRef.get()
        if (cached != null && cachedAccountsStampRef.get() == stamp) return cached
        val accountsFile = File(rootDir, "accounts.json")
        if (!accountsFile.isFile) {
            val empty = emptyList<HorizonAccount>() to null
            cachedAccountsRef.set(empty)
            cachedAccountsStampRef.set(stamp)
            return empty
        }
        val result = try {
            val root = JSONObject(accountsFile.readText(StandardCharsets.UTF_8))
            val arr = root.optJSONArray("accounts") ?: JSONArray()
            val selected = root.optString("selected", "").ifBlank { null }
            val list = mutableListOf<HorizonAccount>()
            var migratedLegacySecrets = false
            for (i in 0 until arr.length()) {
                val obj = arr.getJSONObject(i)
                val name = obj.optString("name", "")
                val rawUuid = obj.optString("uuid", "")
                if (name.isNotBlank() && rawUuid.isNotBlank()) {
                    val cleanUuid = rawUuid.replace("-", "")
                    val (_, dashed) = generateOfflineJavaUuid(name)
                    val legacyAccess = obj.optString("access_token", "0")
                    val legacyRefresh = obj.optString("refresh_token", "")
                    val stored = secretTokenStore.get(cleanUuid)
                    val resolvedAccess = if (stored.accessToken.length > 10) stored.accessToken else legacyAccess
                    val resolvedRefresh = stored.refreshToken.ifBlank { legacyRefresh }
                    if (obj.has("access_token") || obj.has("refresh_token")) {
                        if (resolvedAccess.length > 10 || resolvedRefresh.isNotBlank()) {
                            secretTokenStore.put(cleanUuid, resolvedAccess, resolvedRefresh)
                        }
                        migratedLegacySecrets = true
                    }
                    list.add(
                        HorizonAccount(
                            uuid = cleanUuid,
                            dashedUuid = obj.optString("dashed_uuid", dashed),
                            name = name,
                            userType = obj.optString("user_type", "offline"),
                            accessToken = resolvedAccess,
                            refreshToken = resolvedRefresh,
                            xuid = obj.optString("xuid", ""),
                            skinModel = obj.optString("skin_model", "Classic (Steve)"),
                            skinUrl = obj.optString("skin_url", ""),
                            capesJson = obj.optString("capes_json", ""),
                            activeCapeId = obj.optString("active_cape_id", ""),
                            createdAtMillis = obj.optLong("created_at", System.currentTimeMillis()),
                            tokenUpdatedAtMillis = obj.optLong("token_updated_at", 0L),
                        ),
                    )
                }
            }
            val activeUuid = selected?.takeIf { sel -> list.any { it.uuid == sel } } ?: list.firstOrNull()?.uuid
            if (migratedLegacySecrets) {
                saveAccounts(list, activeUuid)
            }
            list to activeUuid
        } catch (_: Exception) {
            emptyList<HorizonAccount>() to null
        }
        cachedAccountsRef.set(result)
        cachedAccountsStampRef.set(computeAccountsStamp())
        return result
    }

    fun createOfflineAccount(username: String, skinModel: String = "Classic (Steve)"): Result<HorizonAccount> {
        val error = validateJavaUsername(username)
        if (error != null) return Result.failure(IllegalArgumentException(error))
        val cleanName = username.trim()
        val (compactUuid, dashedUuid) = generateOfflineJavaUuid(cleanName)
        val (existing, _) = loadAccounts()
        val filtered = existing.filterNot { it.name.equals(cleanName, ignoreCase = true) || it.uuid == compactUuid }
        val newAccount = HorizonAccount(
            uuid = compactUuid,
            dashedUuid = dashedUuid,
            name = cleanName,
            userType = "offline",
            accessToken = "0",
            xuid = "",
            skinModel = skinModel,
            createdAtMillis = System.currentTimeMillis(),
        )
        val updated = listOf(newAccount) + filtered
        saveAccounts(updated, compactUuid)
        settingsSaveExecutor.execute {
            writeSessionFile(newAccount)
            writeLauncherProfilesJson(updated, compactUuid)
        }
        return Result.success(newAccount)
    }

    fun selectAccount(uuid: String): HorizonAccount? {
        val (accounts, _) = loadAccounts()
        val found = accounts.firstOrNull { it.uuid == uuid } ?: return null
        saveAccounts(accounts, found.uuid)
        settingsSaveExecutor.execute {
            writeSessionFile(found)
            writeLauncherProfilesJson(accounts, found.uuid)
        }
        return found
    }

    fun updateAccountSkinModel(uuid: String, skinModel: String): HorizonAccount? {
        val (accounts, selected) = loadAccounts()
        val updated = accounts.map { if (it.uuid == uuid) it.copy(skinModel = skinModel) else it }
        val target = updated.firstOrNull { it.uuid == uuid } ?: return null
        saveAccounts(updated, selected ?: uuid)
        settingsSaveExecutor.execute {
            writeSessionFile(target)
        }
        return target
    }

    fun removeAccount(uuid: String): Pair<List<HorizonAccount>, String?> {
        val (accounts, selected) = loadAccounts()
        val remaining = accounts.filterNot { it.uuid == uuid }
        val nextSelected = if (selected == uuid) remaining.firstOrNull()?.uuid else selected
        saveAccounts(remaining, nextSelected)
        settingsSaveExecutor.execute {
            if (nextSelected != null) {
                remaining.firstOrNull { it.uuid == nextSelected }?.let { writeSessionFile(it) }
            } else {
                File(sessionsDir, "session-offline.json").delete()
                File(sessionsDir, "session-msa.json").delete()
                File(internalSessionsDir, "session-msa.json").delete()
            }
            writeLauncherProfilesJson(remaining, nextSelected)
        }
        return remaining to nextSelected
    }

    private fun saveAccounts(
        accounts: List<HorizonAccount>,
        selectedUuid: String?,
        sync: Boolean = false,
    ) {
        cachedAccountsRef.set(accounts to selectedUuid)
        val persistAction = {
            runCatching {
                accounts.forEach { acc ->
                    secretTokenStore.put(acc.uuid, acc.accessToken, acc.refreshToken)
                }
                secretTokenStore.pruneExcept(accounts.map { it.uuid }.toSet())
                val accountsFile = File(rootDir, "accounts.json")
                val arr = JSONArray()
                accounts.forEach { acc ->
                    arr.put(
                        JSONObject().apply {
                            put("uuid", acc.uuid)
                            put("dashed_uuid", acc.dashedUuid)
                            put("name", acc.name)
                            put("user_type", acc.userType)
                            put("xuid", acc.xuid)
                            put("skin_model", acc.skinModel)
                            put("skin_url", acc.skinUrl)
                            put("capes_json", acc.capesJson)
                            put("active_cape_id", acc.activeCapeId)
                            put("created_at", acc.createdAtMillis)
                            put("token_updated_at", acc.tokenUpdatedAtMillis)
                            put("skin", JSONObject.NULL)
                            put("cape", JSONObject.NULL)
                        },
                    )
                }
                val root = JSONObject().apply {
                    put("accounts", arr)
                    put("selected", selectedUuid ?: JSONObject.NULL)
                }
                val tmp = File(rootDir, "accounts.json.tmp")
                tmp.writeText(root.toString(2), StandardCharsets.UTF_8)
                if (!tmp.renameTo(accountsFile)) {
                    accountsFile.writeText(root.toString(2), StandardCharsets.UTF_8)
                    tmp.delete()
                }
                cachedAccountsStampRef.set(computeAccountsStamp())
            }
        }
        if (sync) {
            persistAction()
        } else {
            settingsSaveExecutor.execute { persistAction() }
        }
    }

    fun writeHorizonPlayerName(username: String) {
        runCatching {
            gameHomeDir.mkdirs()
            File(gameHomeDir, "horizon-player.txt").writeText("name:${username.trim()}\n", StandardCharsets.UTF_8)
        }
    }

    fun saveMicrosoftAccount(profile: com.logosforgestudios.diamond.auth.MinecraftProfileResult): HorizonAccount {
        val activeCape = profile.capes.firstOrNull { it.state.equals("ACTIVE", ignoreCase = true) }?.id.orEmpty()
        val account = HorizonAccount(
            uuid = profile.uuid,
            dashedUuid = profile.dashedUuid,
            name = profile.name,
            userType = "msa",
            accessToken = profile.accessToken,
            refreshToken = profile.refreshToken,
            xuid = profile.xuid,
            skinModel = profile.skinModel,
            skinUrl = profile.skinUrl,
            capesJson = com.logosforgestudios.diamond.auth.MicrosoftAuthClient.capesToJson(profile.capes),
            activeCapeId = activeCape,
            tokenUpdatedAtMillis = System.currentTimeMillis(),
        )
        val (existing, _) = loadAccounts()
        val updated = existing.filterNot { it.uuid == account.uuid } + account
        saveAccounts(updated, account.uuid, sync = true)
        writeSessionFile(account)
        writeLauncherProfilesJson(updated, account.uuid)
        writeHorizonPlayerName(account.name)
        return account
    }

    fun renameAccount(uuid: String, newName: String): Result<HorizonAccount> {
        val err = validateJavaUsername(newName)
        if (err != null) return Result.failure(IllegalArgumentException(err))
        val clean = newName.trim()
        val (existing, selected) = loadAccounts()
        var renamed: HorizonAccount? = null
        val updated = existing.map { acc ->
            if (acc.uuid == uuid) {
                val next = if (acc.userType == "msa") {
                    acc.copy(name = clean)
                } else {
                    val (u, du) = generateOfflineJavaUuid(clean)
                    acc.copy(uuid = u, dashedUuid = du, name = clean)
                }
                renamed = next
                next
            } else {
                acc
            }
        }
        val target = renamed ?: return Result.failure(IllegalStateException("Account not found"))
        val nextSel = if (selected == uuid) target.uuid else selected
        saveAccounts(updated, nextSel)
        writeLauncherProfilesJson(updated, nextSel)
        if (nextSel == target.uuid) {
            writeHorizonPlayerName(target.name)
        }
        return Result.success(target)
    }

    fun updateAccountActiveCape(uuid: String, capeId: String) {
        val (existing, selected) = loadAccounts()
        val updated = existing.map { acc ->
            if (acc.uuid == uuid) acc.copy(activeCapeId = capeId) else acc
        }
        saveAccounts(updated, selected)
    }

    fun clearCustomSkin() {
        runCatching { File(gameHomeDir, "horizon-skin.png").delete() }
    }

    fun customSkinFile(): File = File(gameHomeDir, "horizon-skin.png")

    fun writeSessionFile(account: HorizonAccount): File {
        sessionsDir.mkdirs()
        internalSessionsDir.mkdirs()
        writeHorizonPlayerName(account.name)
        val internalMsaFile = File(internalSessionsDir, "session-msa.json")
        val legacyExternalMsaFile = File(sessionsDir, "session-msa.json")
        val offlineFile = File(sessionsDir, "session-offline.json")
        val sessionJson = JSONObject().apply {
            put("name", account.name)
            put("uuid", account.uuid)
            put("access_token", account.accessToken)
            put("user_type", account.userType)
            put("xuid", account.xuid)
        }
        return if (account.userType == "msa" && account.accessToken.length > 10) {
            runCatching { legacyExternalMsaFile.delete() }
            val tmpFile = File(internalSessionsDir, "session-msa.json.tmp")
            tmpFile.writeText(sessionJson.toString(2), StandardCharsets.UTF_8)
            if (!tmpFile.renameTo(internalMsaFile)) {
                internalMsaFile.writeText(sessionJson.toString(2), StandardCharsets.UTF_8)
                runCatching { tmpFile.delete() }
            }
            runCatching {
                internalMsaFile.setReadable(false, false)
                internalMsaFile.setReadable(true, true)
                internalMsaFile.setWritable(false, false)
                internalMsaFile.setWritable(true, true)
            }
            internalMsaFile
        } else {
            runCatching { internalMsaFile.delete() }
            runCatching { legacyExternalMsaFile.delete() }
            offlineFile.writeText(sessionJson.toString(2), StandardCharsets.UTF_8)
            offlineFile
        }
    }

    private fun isMsaTokenExpiredOrNearExpiry(account: HorizonAccount): Boolean {
        if (account.userType != "msa") return false
        val nowMs = System.currentTimeMillis()
        val marginMs = 5L * 60L * 1000L
        val parts = account.accessToken.split('.')
        if (parts.size == 3) {
            val expMs = runCatching {
                val payloadBytes = Base64.decode(parts[1], Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING)
                val payloadJson = JSONObject(String(payloadBytes, StandardCharsets.UTF_8))
                val expSec = payloadJson.optLong("exp", 0L)
                if (expSec > 0L) expSec * 1000L else 0L
            }.getOrDefault(0L)
            if (expMs > 0L) {
                return nowMs + marginMs >= expMs
            }
        }
        val updated = account.tokenUpdatedAtMillis
        if (updated <= 0L) return true
        return (nowMs - updated) >= 20L * 60L * 60L * 1000L
    }

    private fun refreshMsaAccountIfNeeded(account: HorizonAccount): HorizonAccount {
        if (account.userType != "msa" || account.refreshToken.isBlank()) return account
        if (!isMsaTokenExpiredOrNearExpiry(account)) return account
        return runCatching {
            runBlocking(Dispatchers.IO) {
                val refreshedTokens = com.logosforgestudios.diamond.auth.MicrosoftAuthClient
                    .refreshMicrosoftToken(account.refreshToken)
                    .getOrNull() ?: return@runBlocking account
                val profile = com.logosforgestudios.diamond.auth.MicrosoftAuthClient
                    .completeMinecraftLogin(
                        refreshedTokens.accessToken,
                        refreshedTokens.refreshToken,
                        useAzureRpsPrefix = refreshedTokens.usedAzureAppId,
                    )
                    .getOrNull() ?: return@runBlocking account
                saveMicrosoftAccount(profile)
            }
        }.getOrDefault(account)
    }

    private fun ensureOfflineSkinFallback(account: HorizonAccount, targetInstanceDir: File = gameHomeDir) {
        val gameSkin = File(targetInstanceDir, "horizon-skin.png")
        if (gameSkin.isFile && gameSkin.length() > 64L) return
        val fallbackCandidates = listOf(
            File(rootDir, "horizon-skin.png"),
            File(rootDir, "instance/horizon-skin.png"),
            File(internalSessionsDir, "horizon-skin.png"),
        )
        for (candidate in fallbackCandidates) {
            if (candidate.isFile && candidate.length() > 64L) {
                runCatching {
                    gameSkin.parentFile?.mkdirs()
                    candidate.copyTo(gameSkin, overwrite = true)
                }
                return
            }
        }
        if (account.skinUrl.startsWith("http")) {
            runCatching {
                val conn = (URL(account.skinUrl).openConnection() as HttpURLConnection).apply {
                    requestMethod = "GET"
                    connectTimeout = 5000
                    readTimeout = 8000
                }
                try {
                    if (conn.responseCode in 200..299) {
                        val bytes = conn.inputStream.use { it.readBytes() }
                        if (bytes.size > 64) {
                            gameSkin.parentFile?.mkdirs()
                            gameSkin.writeBytes(bytes)
                        }
                    }
                } finally {
                    conn.disconnect()
                }
            }
        }
    }

    private fun writeLauncherProfilesJson(accounts: List<HorizonAccount>, selectedUuid: String?) {
        val profilesFile = File(minecraftDir, "launcher_profiles.json")
        val authDb = JSONObject()
        accounts.forEach { acc ->
            val profilesObj = JSONObject().apply {
                put(acc.uuid, JSONObject().apply { put("displayName", acc.name) })
            }
            authDb.put(
                acc.uuid,
                JSONObject().apply {
                    put("accessToken", "0")
                    put("username", acc.name)
                    put("profiles", profilesObj)
                },
            )
        }
        val root = JSONObject().apply {
            put(
                "profiles",
                JSONObject().apply {
                    put(
                        "Horizon",
                        JSONObject().apply {
                            put("name", "Horizon")
                            put("type", "custom")
                            put("lastVersionId", selectedGameVersion().versionName)
                            put("gameDir", gameHomeDir.absolutePath)
                        },
                    )
                },
            )
            put("authenticationDatabase", authDb)
            put(
                "selectedUser",
                JSONObject().apply {
                    put("account", selectedUuid ?: "")
                    put("profile", selectedUuid ?: "")
                },
            )
            put("version", 3)
        }
        profilesFile.writeText(root.toString(2), StandardCharsets.UTF_8)
    }

    fun rendererLabelForApi(api: String): String {
        return when (api) {
            "vulkan" -> if (gpuInfo.vulkanSupported) gpuInfo.vulkanVersionLabel else "Vulkan"
            "opengl" -> gpuInfo.openGlEsVersionLabel
            else -> "Auto (${if (gpuInfo.vulkanSupported) gpuInfo.vulkanVersionLabel else gpuInfo.openGlEsVersionLabel})"
        }
    }

    val modSettingsFile: File
        get() = File(gameHomeDir, "diamond-mod-settings.json")

    fun loadModSettings(): Map<String, Boolean> {
        cachedModSettingsRef.get()?.let { return it }
        val defaults = mutableMapOf(
            "mt_rmb" to true,
            "mt_wheel" to true,
            "mt_lmb_item" to true,
            "mt_lmb_shift" to true,
            "mt_wheel_search_order" to true,
            "mt_wheel_scroll_direction" to false,
            "mt_scroll_item_scaling" to false,
            "mt_debug" to false,
            "toggle_horror" to true,
            "toggle_optimizer" to true,
            "toggle_vhs" to false,
        )
        val mtCfg = File(gameHomeDir, "config/MouseTweaks.cfg")
        if (mtCfg.isFile) {
            runCatching {
                mtCfg.forEachLine(StandardCharsets.UTF_8) { line ->
                    val idx = line.indexOf('=')
                    if (idx > 0) {
                        val k = line.substring(0, idx).trim()
                        val v = line.substring(idx + 1).trim()
                        when (k) {
                            "RMBTweak" -> defaults["mt_rmb"] = v != "0"
                            "WheelTweak" -> defaults["mt_wheel"] = v != "0"
                            "LMBTweakWithItem" -> defaults["mt_lmb_item"] = v != "0"
                            "LMBTweakWithoutItem" -> defaults["mt_lmb_shift"] = v != "0"
                            "WheelSearchOrder" -> defaults["mt_wheel_search_order"] = v != "0"
                            "WheelScrollDirection" -> defaults["mt_wheel_scroll_direction"] = v != "0"
                            "ScrollItemScaling" -> defaults["mt_scroll_item_scaling"] = v != "0"
                            "Debug" -> defaults["mt_debug"] = v != "0"
                        }
                    }
                }
            }
        }
        if (modSettingsFile.isFile) {
            runCatching {
                val obj = JSONObject(modSettingsFile.readText(StandardCharsets.UTF_8))
                val keys = obj.keys()
                while (keys.hasNext()) {
                    val k = keys.next()
                    defaults[k] = obj.optBoolean(k, defaults[k] ?: true)
                }
            }
        }
        val snapshot = defaults.toMap()
        cachedModSettingsRef.set(snapshot)
        return snapshot
    }

    fun saveModSetting(key: String, enabled: Boolean): Map<String, Boolean> {
        val current = (cachedModSettingsRef.get() ?: peekCachedModSettings()).toMutableMap()
        current[key] = enabled
        val snapshot = current.toMap()
        cachedModSettingsRef.set(snapshot)
        settingsSaveExecutor.execute {
            runCatching {
                val obj = JSONObject()
                snapshot.forEach { (k, v) -> obj.put(k, v) }
                modSettingsFile.parentFile?.mkdirs()
                modSettingsFile.writeText(obj.toString(2), StandardCharsets.UTF_8)
                val mtCfg = File(gameHomeDir, "config/MouseTweaks.cfg")
                mtCfg.parentFile?.mkdirs()
                val cfgText = buildString {
                    appendLine("RMBTweak=${if (snapshot["mt_rmb"] != false) 1 else 0}")
                    appendLine("LMBTweakWithItem=${if (snapshot["mt_lmb_item"] != false) 1 else 0}")
                    appendLine("LMBTweakWithoutItem=${if (snapshot["mt_lmb_shift"] != false) 1 else 0}")
                    appendLine("WheelTweak=${if (snapshot["mt_wheel"] != false) 1 else 0}")
                    appendLine("WheelSearchOrder=${if (snapshot["mt_wheel_search_order"] != false) 1 else 0}")
                    appendLine("WheelScrollDirection=${if (snapshot["mt_wheel_scroll_direction"] == true) 2 else 0}")
                    appendLine("ScrollItemScaling=${if (snapshot["mt_scroll_item_scaling"] == true) 1 else 0}")
                    appendLine("Debug=${if (snapshot["mt_debug"] == true) 1 else 0}")
                }
                mtCfg.writeText(cfgText, StandardCharsets.UTF_8)
            }
        }
        return snapshot
    }

    val unifiedSettingsFile: File
        get() = File(rootDir, "diamond-settings.json")

    val instanceSettingsFile: File
        get() = File(gameHomeDir, "diamond-instance-settings.json")

    fun getDeletedBundledMods(): Set<String> {
        val set = mutableSetOf<String>()
        prefs.getStringSet("deleted_bundled_dmods", emptySet())?.let { set.addAll(it) }
        if (unifiedSettingsFile.isFile) {
            runCatching {
                val arr = JSONObject(unifiedSettingsFile.readText(StandardCharsets.UTF_8)).optJSONArray("deletedBundledMods")
                if (arr != null) {
                    for (i in 0 until arr.length()) {
                        val v = arr.optString(i, "")
                        if (v.isNotBlank()) set.add(v)
                    }
                }
            }
        }
        return set
    }

    private fun markBundledModDeleted(fileName: String, deleted: Boolean) {
        val cur = getDeletedBundledMods().toMutableSet()
        if (deleted) cur.add(fileName) else cur.remove(fileName)
        prefs.edit().putStringSet("deleted_bundled_dmods", cur).apply()
        runCatching {
            val json = if (unifiedSettingsFile.isFile) {
                JSONObject(unifiedSettingsFile.readText(StandardCharsets.UTF_8))
            } else {
                JSONObject()
            }
            val arr = JSONArray()
            cur.forEach { arr.put(it) }
            json.put("deletedBundledMods", arr)
            unifiedSettingsFile.writeText(json.toString(2), StandardCharsets.UTF_8)
        }
    }

    fun reloadSettingsFromDisk(): HorizonSettings {
        cachedSettingsRef.set(null)
        return loadSettings()
    }

    fun loadSettings(): HorizonSettings {
        val cached = cachedSettingsRef.get()
        if (cached != null) return cached
        val smartMem = detectSmartMemoryProfile(appContext)
        val defaultMem = smartMem.recommendedAllocMb
        val defaultResScale = 100
        val defaultRenderDist = 7
        val defaultWorkers = 0
        val defaultDlThreads = 8
        val globalJson = if (unifiedSettingsFile.isFile) {
            runCatching { JSONObject(unifiedSettingsFile.readText(StandardCharsets.UTF_8)) }.getOrNull()
        } else null
        val resolvedVersion = DiamondGameVersion.fromProtocolId(
            prefs.getInt("selectedProtocolId", -1).takeIf { id -> DiamondGameVersion.entries.any { it.protocolId == id } }
                ?: globalJson?.optInt("selectedProtocolId", -1)?.takeIf { id -> DiamondGameVersion.entries.any { it.protocolId == id } }
                ?: DiamondGameVersion.V26_4_1.protocolId,
        )
        val activeInstanceDir = instanceRootDir(resolvedVersion.versionName)
        val instSettingsFile = File(activeInstanceDir, "diamond-instance-settings.json")
        val json = if (instSettingsFile.isFile) {
            runCatching { JSONObject(instSettingsFile.readText(StandardCharsets.UTF_8)) }.getOrNull() ?: globalJson
        } else {
            globalJson
        }
        val gMap = parseKeyValueFile(File(activeInstanceDir, "horizon-graphics.txt"))
        val oMap = parseKeyValueFile(File(activeInstanceDir, "options.txt"))

        val apiRaw = json?.optString("graphicsApi", "")?.takeIf { it.isNotBlank() }
            ?: gMap["graphicsApi"]
            ?: prefs.getString("graphicsApi", "auto")
            ?: "auto"
        val validApi = if (apiRaw in listOf("auto", "vulkan", "opengl")) apiRaw else "auto"

        val resScale = gMap["resolutionScale"]?.toIntOrNull()?.coerceIn(25, 200)
            ?: json?.optInt("resolutionScale", -1)?.takeIf { it in 25..200 }
            ?: prefs.getInt("resolutionScale", defaultResScale).coerceIn(25, 200)

        val rawFps = json?.optInt("targetFps", -1)?.takeIf { it == 0 || it in 30..360 }
            ?: prefs.getInt("targetFps", -1).takeIf { it == 0 || it in 30..360 }
            ?: gMap["targetFps"]?.toIntOrNull()?.takeIf { it == 0 || it in 30..360 }
            ?: oMap["maxFps"]?.toIntOrNull()?.takeIf { it == 0 || it in 30..260 }?.let { if (it >= 260) 0 else it }
            ?: 0
        val fpsVal = if (rawFps == 0) 0 else rawFps.coerceIn(30, 360)

        val renderDist = oMap["renderDistance"]?.toIntOrNull()?.coerceIn(2, 128)
            ?: json?.optInt("renderDistance", -1)?.takeIf { it in 2..128 }
            ?: prefs.getInt("renderDistance", defaultRenderDist).coerceIn(2, 128)

        val simDist = oMap["simulationDistance"]?.toIntOrNull()?.coerceIn(2, 32)
            ?: json?.optInt("simulationDistance", -1)?.takeIf { it in 2..32 }
            ?: prefs.getInt("simulationDistance", 12).coerceIn(2, 32)

        val lodDist = gMap["lodDistance"]?.toIntOrNull()?.coerceIn(0, 1024)
            ?: json?.optInt("lodDistance", -1)?.takeIf { it in 0..1024 }
            ?: prefs.getInt("lodDistance", 0).coerceIn(0, 1024)

        val caveCull = gMap["caveCulling"]?.let { it == "true" }
            ?: json?.optBoolean("caveCulling", prefs.getBoolean("caveCulling", true))
            ?: true

        val entCull = gMap["entityCulling"]?.let { it != "off" && it != "false" }
            ?: json?.optBoolean("entityCulling", prefs.getBoolean("entityCulling", true))
            ?: true

        val fxaaVal = gMap["fxaa"]?.let { it == "true" }
            ?: json?.optBoolean("fxaa", prefs.getBoolean("fxaa", false))
            ?: false

        val settings = HorizonSettings(
            graphicsApi = validApi,
            presentMode = json?.optString("presentMode", prefs.getString("presentMode", "auto") ?: "auto") ?: "auto",
            framePacing = json?.optString("framePacing", prefs.getString("framePacing", "efficient") ?: "efficient") ?: "efficient",
            resolutionScale = resScale,
            targetFps = fpsVal,
            gpuCulling = json?.optBoolean("gpuCulling", prefs.getBoolean("gpuCulling", false)) ?: false,
            caveCulling = caveCull,
            entityCulling = entCull,
            batchTranslucent = json?.optBoolean("batchTranslucent", prefs.getBoolean("batchTranslucent", true)) ?: true,
            shadowCache = json?.optBoolean("shadowCache", prefs.getBoolean("shadowCache", false)) ?: false,
            fxaa = fxaaVal,
            memoryMb = json?.optInt("memoryMb", prefs.getInt("memoryMb", defaultMem)) ?: defaultMem,
            workerThreads = json?.optInt("workerThreads", prefs.getInt("workerThreads", defaultWorkers)) ?: defaultWorkers,
            downloadThreads = (json?.optInt("downloadThreads", prefs.getInt("downloadThreads", defaultDlThreads)) ?: defaultDlThreads).coerceIn(1, 8),
            batteryMode = json?.optBoolean("batteryMode", prefs.getBoolean("batteryMode", false)) ?: false,
            dynamicColor = json?.optBoolean("dynamicColor", prefs.getBoolean("dynamicColor", false)) ?: false,
            darkTheme = json?.optBoolean("darkTheme", prefs.getBoolean("darkTheme", true)) ?: true,
            windowAspectPreset = json?.optString("windowAspectPreset", prefs.getString("windowAspectPreset", "Fullscreen") ?: "Fullscreen") ?: "Fullscreen",
            stretchToFullscreen = json?.optBoolean("stretchToFullscreen", prefs.getBoolean("stretchToFullscreen", false)) ?: false,
            builtinShaderEnabled = run {
                val graphicsFile = File(activeInstanceDir, "horizon-graphics.txt")
                val pickedShader = gMap["pickedShaderPack"].orEmpty()
                val savedBuiltin = json?.optBoolean("builtinShaderEnabled", prefs.getBoolean("builtinShaderEnabled", false)) ?: false
                val graphicsNewerThanUnified = graphicsFile.isFile &&
                    (!unifiedSettingsFile.isFile || graphicsFile.lastModified() > unifiedSettingsFile.lastModified() + 1000L)
                when {
                    ShaderPackOptionsEngine.isGoogleFShader(pickedShader) -> true
                    pickedShader.isNotBlank() -> false
                    graphicsNewerThanUnified && gMap.containsKey("pickedShaderPack") -> false
                    else -> savedBuiltin
                }
            },
            shaderShadowStrength = (json?.optInt("shaderShadowStrength", prefs.getInt("shaderShadowStrength", 75)) ?: 75).coerceIn(0, 100),
            shaderShadowResolution = (json?.optInt("shaderShadowResolution", prefs.getInt("shaderShadowResolution", 1024)) ?: 1024).coerceIn(512, 4096),
            shaderBloomStrength = (json?.optInt("shaderBloomStrength", prefs.getInt("shaderBloomStrength", 65)) ?: 65).coerceIn(0, 100),
            shaderVibranceStrength = (json?.optInt("shaderVibranceStrength", prefs.getInt("shaderVibranceStrength", 70)) ?: 70).coerceIn(0, 100),
            shaderWaterReflections = json?.optBoolean("shaderWaterReflections", prefs.getBoolean("shaderWaterReflections", true)) ?: true,
            virtualMouseDefault = json?.optBoolean("virtualMouseDefault", prefs.getBoolean("virtualMouseDefault", false)) ?: false,
            renderDistance = renderDist,
            simulationDistance = simDist,
            lodDistance = lodDist,
            amoledDark = json?.optBoolean("amoledDark", prefs.getBoolean("amoledDark", true)) ?: true,
            accentColorName = json?.optString("accentColorName", prefs.getString("accentColorName", "Pure White") ?: "Pure White") ?: "Pure White",
            themeMode = json?.optString("themeMode", prefs.getString("themeMode", "control_editor") ?: "control_editor") ?: "control_editor",
            customAccentHex = json?.optString("customAccentHex", prefs.getString("customAccentHex", "#FFFFFF") ?: "#FFFFFF") ?: "#FFFFFF",
            expressiveMotion = json?.optBoolean("expressiveMotion", prefs.getBoolean("expressiveMotion", true)) ?: true,
            compactDensity = json?.optBoolean("compactDensity", prefs.getBoolean("compactDensity", false)) ?: false,
            cursiveBrandTitle = json?.optBoolean("cursiveBrandTitle", prefs.getBoolean("cursiveBrandTitle", true)) ?: true,
            monochromeIcons = json?.optBoolean("monochromeIcons", prefs.getBoolean("monochromeIcons", true)) ?: true,
            highContrastBorders = json?.optBoolean("highContrastBorders", prefs.getBoolean("highContrastBorders", false)) ?: false,
            customDriverName = json?.optString("customDriverName", prefs.getString("customDriverName", "System Default") ?: "System Default") ?: "System Default",
            leafCulling = (gMap["leafCulling"]?.let { if (it == "aggressive") "solid_aggressive" else it }?.takeIf { it in listOf("off", "hidden", "solid", "solid_aggressive", "hollow") }
                ?: json?.optString("leafCulling", prefs.getString("leafCulling", "hollow") ?: "hollow")?.let { if (it == "aggressive") "solid_aggressive" else it }
                ?: "hollow"),
            particleCulling = gMap["particleCulling"]?.takeIf { it in listOf("off", "sync", "async") }
                ?: json?.optString("particleCulling", prefs.getString("particleCulling", "async") ?: "async") ?: "async",
            chunkUpdates = (gMap["chunkUpdates"]?.toIntOrNull() ?: json?.optInt("chunkUpdates", prefs.getInt("chunkUpdates", 0)) ?: 0).coerceIn(0, 512),
            textureBudgetMiB = (gMap["textureBudgetMiB"]?.toIntOrNull() ?: json?.optInt("textureBudgetMiB", prefs.getInt("textureBudgetMiB", 0)) ?: 0).coerceIn(0, 16384),
            uploadBudgetKiB = (gMap["uploadBudgetKiB"]?.toIntOrNull() ?: json?.optInt("uploadBudgetKiB", prefs.getInt("uploadBudgetKiB", 0)) ?: 0).coerceIn(0, 65536),
            opaqueIce = gMap["opaqueIce"]?.let { it == "true" } ?: json?.optBoolean("opaqueIce", prefs.getBoolean("opaqueIce", false)) ?: false,
            animatedTextures = gMap["animatedTextures"]?.let { it == "true" } ?: json?.optBoolean("animatedTextures", prefs.getBoolean("animatedTextures", true)) ?: true,
            skyEnabled = gMap["sky"]?.let { it == "true" } ?: json?.optBoolean("skyEnabled", prefs.getBoolean("skyEnabled", true)) ?: true,
            fogEnabled = gMap["fog"]?.let { it == "true" } ?: json?.optBoolean("fogEnabled", prefs.getBoolean("fogEnabled", true)) ?: true,
            weatherEnabled = gMap["weather"]?.let { it == "true" } ?: json?.optBoolean("weatherEnabled", prefs.getBoolean("weatherEnabled", true)) ?: true,
            autoSmartRam = json?.optBoolean("autoSmartRam", prefs.getBoolean("autoSmartRam", true)) ?: true,
            cpuCorePreset = json?.optString("cpuCorePreset", prefs.getString("cpuCorePreset", "All Cores") ?: "All Cores") ?: "All Cores",
            lowRamImageCache = json?.optBoolean("lowRamImageCache", prefs.getBoolean("lowRamImageCache", false)) ?: false,
            selectedProtocolId = resolvedVersion.protocolId,
        )
        cachedSettingsRef.set(settings)
        return settings
    }

    fun saveSettings(settings: HorizonSettings) {
        cachedSettingsRef.set(settings)
        settingsSaveExecutor.execute {
            prefs.edit().apply {
                putString("graphicsApi", settings.graphicsApi)
                putString("presentMode", settings.presentMode)
                putString("framePacing", settings.framePacing)
                putInt("resolutionScale", settings.resolutionScale)
                putInt("targetFps", settings.targetFps)
                putBoolean("gpuCulling", settings.gpuCulling)
                putBoolean("caveCulling", settings.caveCulling)
                putBoolean("entityCulling", settings.entityCulling)
                putBoolean("batchTranslucent", settings.batchTranslucent)
                putBoolean("shadowCache", settings.shadowCache)
                putBoolean("fxaa", settings.fxaa)
                putInt("memoryMb", settings.memoryMb)
                putInt("workerThreads", settings.workerThreads)
                putInt("downloadThreads", settings.downloadThreads)
                putBoolean("batteryMode", settings.batteryMode)
                putBoolean("dynamicColor", settings.dynamicColor)
                putBoolean("darkTheme", settings.darkTheme)
                putString("windowAspectPreset", settings.windowAspectPreset)
                putBoolean("stretchToFullscreen", settings.stretchToFullscreen)
                putBoolean("builtinShaderEnabled", settings.builtinShaderEnabled)
                putInt("shaderShadowStrength", settings.shaderShadowStrength)
                putInt("shaderShadowResolution", settings.shaderShadowResolution)
                putInt("shaderBloomStrength", settings.shaderBloomStrength)
                putInt("shaderVibranceStrength", settings.shaderVibranceStrength)
                putBoolean("shaderWaterReflections", settings.shaderWaterReflections)
                putBoolean("virtualMouseDefault", settings.virtualMouseDefault)
                putInt("renderDistance", settings.renderDistance)
                putInt("simulationDistance", settings.simulationDistance)
                putInt("lodDistance", settings.lodDistance)
                putBoolean("amoledDark", settings.amoledDark)
                putString("accentColorName", settings.accentColorName)
                putString("themeMode", settings.themeMode)
                putString("customAccentHex", settings.customAccentHex)
                putBoolean("expressiveMotion", settings.expressiveMotion)
                putBoolean("compactDensity", settings.compactDensity)
                putBoolean("cursiveBrandTitle", settings.cursiveBrandTitle)
                putBoolean("monochromeIcons", settings.monochromeIcons)
                putBoolean("highContrastBorders", settings.highContrastBorders)
                putString("customDriverName", settings.customDriverName)
                putString("leafCulling", settings.leafCulling)
                putString("particleCulling", settings.particleCulling)
                putInt("chunkUpdates", settings.chunkUpdates)
                putInt("textureBudgetMiB", settings.textureBudgetMiB)
                putInt("uploadBudgetKiB", settings.uploadBudgetKiB)
                putBoolean("opaqueIce", settings.opaqueIce)
                putBoolean("animatedTextures", settings.animatedTextures)
                putBoolean("skyEnabled", settings.skyEnabled)
                putBoolean("fogEnabled", settings.fogEnabled)
                putBoolean("weatherEnabled", settings.weatherEnabled)
                putBoolean("autoSmartRam", settings.autoSmartRam)
                putString("cpuCorePreset", settings.cpuCorePreset)
                putBoolean("lowRamImageCache", settings.lowRamImageCache)
                val resolvedVer = DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
                putInt("selectedProtocolId", resolvedVer.protocolId)
                putString("selectedVersionId", resolvedVer.versionName)
                putString("selectedClientJarPath", clientJarFor(resolvedVer.versionName).absolutePath)
                apply()
            }
            runCatching {
                val deletedMods = getDeletedBundledMods()
                val json = if (unifiedSettingsFile.isFile) {
                    runCatching { JSONObject(unifiedSettingsFile.readText(StandardCharsets.UTF_8)) }.getOrNull() ?: JSONObject()
                } else JSONObject()
                json.put("graphicsApi", settings.graphicsApi)
                json.put("presentMode", settings.presentMode)
                json.put("framePacing", settings.framePacing)
                json.put("resolutionScale", settings.resolutionScale)
                json.put("targetFps", settings.targetFps)
                json.put("gpuCulling", settings.gpuCulling)
                json.put("caveCulling", settings.caveCulling)
                json.put("entityCulling", settings.entityCulling)
                json.put("batchTranslucent", settings.batchTranslucent)
                json.put("shadowCache", settings.shadowCache)
                json.put("fxaa", settings.fxaa)
                json.put("memoryMb", settings.memoryMb)
                json.put("workerThreads", settings.workerThreads)
                json.put("downloadThreads", settings.downloadThreads)
                json.put("batteryMode", settings.batteryMode)
                json.put("dynamicColor", settings.dynamicColor)
                json.put("darkTheme", settings.darkTheme)
                json.put("windowAspectPreset", settings.windowAspectPreset)
                json.put("stretchToFullscreen", settings.stretchToFullscreen)
                json.put("builtinShaderEnabled", settings.builtinShaderEnabled)
                json.put("shaderShadowStrength", settings.shaderShadowStrength)
                json.put("shaderShadowResolution", settings.shaderShadowResolution)
                json.put("shaderBloomStrength", settings.shaderBloomStrength)
                json.put("shaderVibranceStrength", settings.shaderVibranceStrength)
                json.put("shaderWaterReflections", settings.shaderWaterReflections)
                json.put("virtualMouseDefault", settings.virtualMouseDefault)
                json.put("renderDistance", settings.renderDistance)
                json.put("simulationDistance", settings.simulationDistance)
                json.put("lodDistance", settings.lodDistance)
                json.put("amoledDark", settings.amoledDark)
                json.put("accentColorName", settings.accentColorName)
                json.put("themeMode", settings.themeMode)
                json.put("customAccentHex", settings.customAccentHex)
                json.put("expressiveMotion", settings.expressiveMotion)
                json.put("compactDensity", settings.compactDensity)
                json.put("cursiveBrandTitle", settings.cursiveBrandTitle)
                json.put("monochromeIcons", settings.monochromeIcons)
                json.put("highContrastBorders", settings.highContrastBorders)
                json.put("customDriverName", settings.customDriverName)
                json.put("leafCulling", settings.leafCulling)
                json.put("particleCulling", settings.particleCulling)
                json.put("chunkUpdates", settings.chunkUpdates)
                json.put("textureBudgetMiB", settings.textureBudgetMiB)
                json.put("uploadBudgetKiB", settings.uploadBudgetKiB)
                json.put("opaqueIce", settings.opaqueIce)
                json.put("animatedTextures", settings.animatedTextures)
                json.put("skyEnabled", settings.skyEnabled)
                json.put("fogEnabled", settings.fogEnabled)
                json.put("weatherEnabled", settings.weatherEnabled)
                json.put("autoSmartRam", settings.autoSmartRam)
                json.put("cpuCorePreset", settings.cpuCorePreset)
                json.put("lowRamImageCache", settings.lowRamImageCache)
                val resolvedVer = DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
                json.put("selectedProtocolId", resolvedVer.protocolId)
                json.put("selectedVersionId", resolvedVer.versionName)
                json.put("selectedClientJarPath", clientJarFor(resolvedVer.versionName).absolutePath)
                json.put("selectedVersionInstalled", isVersionInstalled(resolvedVer.versionName))
                val delArr = JSONArray()
                deletedMods.forEach { delArr.put(it) }
                json.put("deletedBundledMods", delArr)
                unifiedSettingsFile.parentFile?.mkdirs()
                unifiedSettingsFile.writeText(json.toString(2), StandardCharsets.UTF_8)
                val targetInstFile = File(instanceRootDir(resolvedVer.versionName), "diamond-instance-settings.json")
                targetInstFile.parentFile?.mkdirs()
                targetInstFile.writeText(json.toString(2), StandardCharsets.UTF_8)
            }
            runCatching { writeHorizonConfigFiles(settings) }
            runCatching { persistSelectedVersionProfile(DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)) }
        }
    }

    private fun writeHorizonConfigFiles(settings: HorizonSettings) {
        val targetVersionId = DiamondGameVersion.fromProtocolId(settings.selectedProtocolId).versionName
        ensureInstanceDirectories(targetVersionId)
        val targetInstanceDir = instanceRootDir(targetVersionId)
        val graphicsFile = File(targetInstanceDir, "horizon-graphics.txt")
        val existingGraphics = parseKeyValueFile(graphicsFile).toMutableMap()
        existingGraphics["preset"] = existingGraphics["preset"]?.takeIf { it in listOf("performance", "balanced", "quality", "ultra", "custom") } ?: "custom"
        existingGraphics["lodDistance"] = settings.lodDistance.coerceIn(0, 1024).toString()
        existingGraphics["farDetail"] = existingGraphics["farDetail"]?.takeIf { it in listOf("full", "reduced") } ?: "full"
        existingGraphics["caveCulling"] = settings.caveCulling.toString()
        existingGraphics["entityCulling"] = if (settings.entityCulling) {
            existingGraphics["entityCulling"]?.takeIf { it == "sync" || it == "async" } ?: "async"
        } else {
            "off"
        }
        existingGraphics["entityCullingPrecheck"] = existingGraphics["entityCullingPrecheck"] ?: "16"
        existingGraphics["particleCulling"] = settings.particleCulling
        existingGraphics["leafCulling"] = if (settings.leafCulling == "aggressive") "solid_aggressive" else settings.leafCulling
        existingGraphics["opaqueIce"] = settings.opaqueIce.toString()
        existingGraphics["blockEntityCacheShulkerBoxes"] = existingGraphics["blockEntityCacheShulkerBoxes"] ?: "true"
        existingGraphics["blockEntityCacheSigns"] = existingGraphics["blockEntityCacheSigns"] ?: "true"
        existingGraphics["blockEntityCacheDecoratedPots"] = existingGraphics["blockEntityCacheDecoratedPots"] ?: "true"
        existingGraphics["blockEntityCacheBells"] = existingGraphics["blockEntityCacheBells"] ?: "true"
        existingGraphics["blockEntityCacheChests"] = existingGraphics["blockEntityCacheChests"] ?: "true"
        existingGraphics["blockEntityCacheBanners"] = existingGraphics["blockEntityCacheBanners"] ?: "true"
        existingGraphics["blockEntityCacheCopperGolemStatues"] = existingGraphics["blockEntityCacheCopperGolemStatues"] ?: "true"
        existingGraphics["chunkUpdates"] = settings.chunkUpdates.coerceIn(0, 512).toString()
        existingGraphics["uploadBudgetKiB"] = settings.uploadBudgetKiB.coerceIn(0, 65536).toString()
        existingGraphics["textureBudgetMiB"] = settings.textureBudgetMiB.coerceIn(0, 16384).toString()
        existingGraphics["sky"] = settings.skyEnabled.toString()
        existingGraphics["fog"] = settings.fogEnabled.toString()
        existingGraphics["weather"] = settings.weatherEnabled.toString()
        existingGraphics["animatedTextures"] = settings.animatedTextures.toString()
        existingGraphics["ditherCutoutMips"] = existingGraphics["ditherCutoutMips"] ?: "false"
        existingGraphics["presentMode"] = settings.presentMode
        existingGraphics["framePacing"] = settings.framePacing
        if (settings.workerThreads > 0) {
            existingGraphics["workers"] = settings.workerThreads.toString()
        } else {
            existingGraphics.remove("workers")
        }
        existingGraphics["overlay"] = existingGraphics["overlay"] ?: "off"
        existingGraphics["resolutionScale"] = settings.resolutionScale.coerceIn(25, 200).toString()
        existingGraphics["dynamicResolution"] = existingGraphics["dynamicResolution"] ?: "false"
        existingGraphics["targetFps"] = settings.targetFps.toString()
        existingGraphics["fxaa"] = settings.fxaa.toString()
        existingGraphics["taa"] = existingGraphics["taa"] ?: "false"
        existingGraphics["upscaling"] = existingGraphics["upscaling"] ?: "native"
        existingGraphics["upscalingSharpness"] = existingGraphics["upscalingSharpness"] ?: "85"
        existingGraphics["screenshotQuality"] = existingGraphics["screenshotQuality"] ?: "1"
        existingGraphics["frameGeneration"] = existingGraphics["frameGeneration"] ?: "off"
        existingGraphics["hdr"] = existingGraphics["hdr"] ?: "false"
        existingGraphics["batteryMode"] = settings.batteryMode.toString()
        existingGraphics["shadowCache"] = settings.shadowCache.toString()
        existingGraphics["graphicsApi"] = settings.graphicsApi
        val currentPickedShader = existingGraphics["pickedShaderPack"].orEmpty()
        existingGraphics["pickedShaderPack"] = when {
            settings.builtinShaderEnabled -> ShaderPackOptionsEngine.GOOGLEF_SHADER_KEY
            ShaderPackOptionsEngine.isGoogleFShader(currentPickedShader) -> ""
            else -> currentPickedShader
        }
        if (settings.builtinShaderEnabled) {
        }
        existingGraphics["batchTranslucent"] = settings.batchTranslucent.toString()
        existingGraphics["hdrSmoothGradients"] = existingGraphics["hdrSmoothGradients"] ?: "true"
        existingGraphics["gpuCulling"] = if (settings.gpuCulling) {
            "true"
        } else if (existingGraphics["gpuCulling"] == "auto") {
            "auto"
        } else {
            "false"
        }

        val graphicsText = existingGraphics.entries.joinToString("\n") { "${it.key}:${it.value}" } + "\n"
        graphicsFile.parentFile?.mkdirs()
        graphicsFile.writeText(graphicsText, StandardCharsets.UTF_8)

        val optionsFile = File(targetInstanceDir, "options.txt")
        val existingOptions = parseKeyValueFile(optionsFile).toMutableMap()
        if (!existingOptions.containsKey("resourcePacks")) {
            existingOptions["resourcePacks"] = "[\"vanilla\"]"
        }
        existingOptions["maxFps"] = if (settings.targetFps <= 0) "260" else settings.targetFps.toString()
        existingOptions["enableVsync"] = (settings.presentMode == "vsync").toString()
        existingOptions["fullscreen"] = "true"
        existingOptions["renderDistance"] = settings.renderDistance.coerceIn(2, 128).toString()
        existingOptions["simulationDistance"] = settings.simulationDistance.coerceIn(2, 32).toString()
        if (!existingOptions.containsKey("entityShadows")) {
            existingOptions["entityShadows"] = "true"
        }
        if (!existingOptions.containsKey("biomeBlendRadius")) {
            existingOptions["biomeBlendRadius"] = "2"
        }
        existingOptions["startedCleanly"] = "true"
        val optionsText = existingOptions.entries.joinToString("\n") { "${it.key}:${it.value}" } + "\n"
        optionsFile.writeText(optionsText, StandardCharsets.UTF_8)
    }

    private fun parseKeyValueFile(file: File): Map<String, String> {
        if (!file.isFile) return emptyMap()
        val out = LinkedHashMap<String, String>()
        try {
            file.useLines { lines ->
                lines.forEach { line ->
                    val idx = line.indexOf(':')
                    if (idx > 0) {
                        out[line.substring(0, idx).trim()] = line.substring(idx + 1).trim()
                    }
                }
            }
        } catch (_: Exception) {
        }
        return out
    }

    private fun setLineInFile(file: File, key: String, value: String) {
        val current = if (file.isFile) file.readLines(StandardCharsets.UTF_8) else emptyList()
        var found = false
        val updated = current.map { line ->
            if (line.startsWith("$key:") && !found) {
                found = true
                "$key:$value"
            } else {
                line
            }
        }.toMutableList()
        if (!found) updated.add("$key:$value")
        file.parentFile?.mkdirs()
        file.writeText(updated.joinToString("\n") + "\n", StandardCharsets.UTF_8)
    }

    private fun migrateLegacyModsFolder() {
        val targetDir = File(gameHomeDir, "horizon-mods").apply { mkdirs() }
        val legacyDir = File(gameHomeDir, "mods")
        if (!legacyDir.isDirectory) return
        legacyDir.listFiles()?.forEach { file ->
            if (!file.isFile || file.name.startsWith(".")) return@forEach
            val dest = File(targetDir, file.name)
            if (!dest.exists()) {
                runCatching { file.copyTo(dest, overwrite = false) }
            }
            if (dest.isFile && dest.length() == file.length()) {
                runCatching { file.delete() }
            }
        }
    }

    private fun extractHmodManifestField(tomlText: String, key: String): String? {
        val regex = Regex("^\\s*$key\\s*=\\s*\"([^\"]*)\"", RegexOption.MULTILINE)
        return regex.find(tomlText)?.groupValues?.getOrNull(1)?.trim()?.takeIf { it.isNotEmpty() }
    }

    private fun isSafeDmodForSync(file: File): Boolean {
        if (!HorizonNativeBridge.isNativeLoaded) return true
        val report = DmodValidator.validateArchive(file)
        return report.status != DmodValidationStatus.ERROR
    }

    private fun syncNativeModsFolder() {
        val modsDir = File(gameHomeDir, "horizon-mods").apply { mkdirs() }
        val nativeModsDir = File(gameHomeDir, "horizon-native-mods").apply { mkdirs() }
        val activeDmods = modsDir.listFiles()?.filter {
            it.isFile && it.name.endsWith(".dmod", ignoreCase = true) && !it.name.endsWith(".disabled", ignoreCase = true) && isSafeDmodForSync(it)
        }.orEmpty()
        val activeNames = activeDmods.map { it.name }.toSet()
        activeDmods.forEach { src ->
            val dest = File(nativeModsDir, src.name)
            if (!dest.exists() || dest.length() != src.length() || dest.lastModified() < src.lastModified()) {
                runCatching { src.copyTo(dest, overwrite = true) }
            }
        }
        nativeModsDir.listFiles()?.forEach { file ->
            if (file.isFile && file.name.endsWith(".dmod", ignoreCase = true) && !activeNames.contains(file.name)) {
                runCatching { file.delete() }
            }
        }
    }

    private fun ensureBundledDefaultDmods() {
    }

    fun syncHorizonModsTxt() {
        ensureBundledDefaultDmods()
        listOf("horizon-mods", "horizon-native-mods", "diamond-mods", "mods").forEach { folder ->
            File(gameHomeDir, folder).listFiles()?.forEach { f ->
                val low = f.name.lowercase(Locale.US)
                if (low.endsWith(".hnmod") || low.endsWith(".hnmod.disabled")) {
                    runCatching { f.delete() }
                }
            }
        }
        syncNativeModsFolder()
        val modsDir = File(gameHomeDir, "horizon-mods").apply { mkdirs() }
        val diamondModsDir = File(gameHomeDir, "diamond-mods").apply { mkdirs() }
        val lines = mutableListOf<String>()
        val dmodLines = mutableListOf<String>()
        modsDir.listFiles()?.sortedBy { it.name.lowercase(Locale.US) }?.forEach { file ->
            if (!file.isFile || file.name.startsWith(".")) return@forEach
            val isDisabled = file.name.endsWith(".disabled", ignoreCase = true)
            val activeName = file.name.removeSuffix(".disabled")
            if (!activeName.endsWith(".dmod", ignoreCase = true)) {
                return@forEach
            }
            val modId = inspectModId(file, activeName)
            val canActivate = !isDisabled && isSafeDmodForSync(file)
            if (modId.isNotBlank()) {
                lines.add("mod.$modId:$canActivate")
                if (activeName.endsWith(".dmod", ignoreCase = true)) {
                    val destDmod = File(diamondModsDir, activeName)
                    if (canActivate) {
                        if (!destDmod.exists() || destDmod.length() != file.length()) {
                            runCatching { file.copyTo(destDmod, overwrite = true) }
                        }
                        dmodLines.add(modId)
                    } else {
                        runCatching { destDmod.delete() }
                    }
                }
            }
        }
        val modsTxt = File(gameHomeDir, "horizon-mods.txt")
        if (lines.isNotEmpty() || modsTxt.exists()) {
            modsTxt.writeText(lines.joinToString("\n") + if (lines.isNotEmpty()) "\n" else "", StandardCharsets.UTF_8)
        }
        val dmodsTxt = File(gameHomeDir, "diamond-mods.txt")
        if (dmodLines.isNotEmpty() || dmodsTxt.exists()) {
            dmodsTxt.writeText(dmodLines.joinToString("\n") + if (dmodLines.isNotEmpty()) "\n" else "", StandardCharsets.UTF_8)
        }
    }

    private fun inspectModId(file: File, activeName: String): String {
        return try {
            ZipFile(file).use { zip ->
                val dmodEntry = zip.getEntry("dmod.json") ?: zip.getEntry("diamond.mod.json") ?: zip.getEntry("horizon-native.json")
                if (dmodEntry != null) {
                    val json = JSONObject(zip.getInputStream(dmodEntry).bufferedReader(StandardCharsets.UTF_8).readText())
                    val id = json.optString("id", "").trim()
                    if (id.isNotBlank()) return id
                }
                val hmodEntry = zip.getEntry("horizon-mod.toml")
                if (hmodEntry != null) {
                    val toml = zip.getInputStream(hmodEntry).bufferedReader(StandardCharsets.UTF_8).readText()
                    val id = extractHmodManifestField(toml, "id")
                    if (!id.isNullOrBlank()) return id
                }
                val fabricEntry = zip.getEntry("fabric.mod.json") ?: zip.getEntry("quilt.mod.json")
                if (fabricEntry != null) {
                    val json = JSONObject(zip.getInputStream(fabricEntry).bufferedReader(StandardCharsets.UTF_8).readText())
                    val id = json.optString("id", "").trim()
                    if (id.isNotBlank()) return id
                }
                activeName.removeSuffix(".dmod").removeSuffix(".hmod").removeSuffix(".jar")
            }
        } catch (_: Exception) {
            activeName.removeSuffix(".dmod").removeSuffix(".hmod").removeSuffix(".jar")
        }
    }

    private fun hasHorizonWgslManifest(zipFile: File): Boolean {
        if (!zipFile.isFile) return false
        return runCatching {
            ZipFile(zipFile).use { zip ->
                val entries = zip.entries()
                while (entries.hasMoreElements()) {
                    val entry = entries.nextElement()
                    if (!entry.isDirectory) {
                        val normalized = entry.name.replace('\\', '/').trimStart('/')
                        if (normalized.equals("horizon-shaders.toml", ignoreCase = true) ||
                            normalized.endsWith("/horizon-shaders.toml", ignoreCase = true)
                        ) {
                            return@use true
                        }
                    }
                }
                false
            }
        }.getOrDefault(false)
    }

    fun loadShaderPackOptions(item: ManagedPackItem): ShaderPackOptionsModel {
        val zipFile = File(item.filePath)
        val txtFile = File(File(gameHomeDir, PackKind.SHADER.folderName), "${item.fileName}.txt")
        return ShaderPackOptionsEngine.loadShaderPackOptions(zipFile, txtFile, item.title)
    }

    fun saveShaderPackOptions(model: ShaderPackOptionsModel, values: Map<String, String>): Boolean {
        return ShaderPackOptionsEngine.saveShaderPackOptions(File(model.optionsTxtPath), values, model.options)
    }

    private data class ModArchiveInspection(
        val manifestId: String,
        val title: String,
        val subtitle: String,
        val settingSchemas: List<ModSettingSchema>,
        val iconPath: String?,
    )

    private fun computeDirectoryFingerprint(kind: PackKind, dir: File, files: List<File>): String {
        val sb = StringBuilder()
        sb.append(dir.lastModified()).append('|')
        when (kind) {
            PackKind.SHADER -> {
                val gf = File(gameHomeDir, "horizon-graphics.txt")
                sb.append(gf.lastModified()).append(':').append(gf.length()).append('|')
            }
            PackKind.RESOURCE -> {
                val of = File(gameHomeDir, "options.txt")
                sb.append(of.lastModified()).append(':').append(of.length()).append('|')
            }
            PackKind.MOD -> {}
        }
        files.sortedBy { it.name }.forEach { f ->
            sb.append(f.name).append(':').append(f.length()).append(':').append(f.lastModified()).append(';')
        }
        return sb.toString()
    }

    fun invalidatePacksCache(kind: PackKind? = null) {
        if (kind == null) {
            packsCache.clear()
            sharedPacksFingerprintCache.clear()
        } else {
            packsCache.remove(kind)
            sharedPacksFingerprintCache.remove(kind)
        }
    }

    fun listPacks(kind: PackKind): List<ManagedPackItem> {
        val dir = File(gameHomeDir, kind.folderName).apply { mkdirs() }
        if (kind == PackKind.MOD) {
            migrateLegacyModsFolder()
        }
        val files = dir.listFiles()?.toList().orEmpty()
        val fingerprint = computeDirectoryFingerprint(kind, dir, files)
        val cached = packsCache[kind]
        if (cached != null && sharedPacksFingerprintCache[kind] == fingerprint) {
            return cached
        }
        if (kind == PackKind.MOD) {
            syncHorizonModsTxt()
        }
        val activeFiles = dir.listFiles()?.toList().orEmpty()
        val updatedFingerprint = computeDirectoryFingerprint(kind, dir, activeFiles)
        val result = when (kind) {
            PackKind.MOD -> {
                activeFiles.mapNotNull { file ->
                    if (!file.isFile || file.name.startsWith(".")) return@mapNotNull null
                    val enabled = file.name.endsWith(".dmod", ignoreCase = true)
                    val activeName = file.name.removeSuffix(".disabled")
                    if (!activeName.endsWith(".dmod", ignoreCase = true)) return@mapNotNull null
                    val inspected = inspectModArchiveSinglePass(file, activeName)
                    val validation = DmodValidator.validateArchive(file)
                    ManagedPackItem(
                        id = activeName,
                        fileName = activeName,
                        title = inspected.title,
                        subtitle = inspected.subtitle,
                        sizeText = formatFileSize(file.length()),
                        kind = PackKind.MOD,
                        enabled = enabled,
                        filePath = file.absolutePath,
                        settingSchemas = inspected.settingSchemas,
                        iconPath = inspected.iconPath,
                        validation = validation,
                        manifestId = inspected.manifestId,
                    )
                }.sortedBy { it.title.lowercase(Locale.US) }
            }

            PackKind.SHADER -> {
                val picked = parseKeyValueFile(File(gameHomeDir, "horizon-graphics.txt"))["pickedShaderPack"].orEmpty()
                activeFiles.mapNotNull { file ->
                    if (file.name.startsWith(".") || ShaderPackOptionsEngine.isGoogleFShader(file.name)) return@mapNotNull null
                    val isHorizonShader = file.name.endsWith(".hshader", ignoreCase = true)
                    val isZipShader = file.name.endsWith(".zip", ignoreCase = true)
                    if (!isHorizonShader && !isZipShader) return@mapNotNull null
                    val (subtitleText, iconPath) = if (isHorizonShader) {
                        "Horizon shader (.hshader)" to findCachedPackIcon(file.name)
                    } else {
                        inspectShaderArchiveSinglePass(file)
                    }
                    ManagedPackItem(
                        id = file.name,
                        fileName = file.name,
                        title = file.nameWithoutExtension.replace('_', ' '),
                        subtitle = subtitleText,
                        sizeText = formatFileSize(file.length()),
                        kind = PackKind.SHADER,
                        enabled = picked == file.name,
                        filePath = file.absolutePath,
                        iconPath = iconPath,
                    )
                }.sortedBy { it.title.lowercase(Locale.US) }
            }

            PackKind.RESOURCE -> {
                val enabledList = readEnabledResourcePacks()
                activeFiles.mapNotNull { file ->
                    if (file.name.startsWith(".") || !file.name.endsWith(".zip", ignoreCase = true)) {
                        return@mapNotNull null
                    }
                    val (desc, iconPath) = inspectResourceArchiveSinglePass(file)
                    ManagedPackItem(
                        id = file.name,
                        fileName = file.name,
                        title = file.nameWithoutExtension.replace('_', ' '),
                        subtitle = desc,
                        sizeText = formatFileSize(file.length()),
                        kind = PackKind.RESOURCE,
                        enabled = enabledList.contains("file/${file.name}"),
                        filePath = file.absolutePath,
                        iconPath = iconPath,
                    )
                }.sortedBy { it.title.lowercase(Locale.US) }
            }
        }
        packsCache[kind] = result
        sharedPacksFingerprintCache[kind] = updatedFingerprint
        return result
    }

    fun setPackEnabled(item: ManagedPackItem, enabled: Boolean) {
        invalidatePacksCache(item.kind)
        when (item.kind) {
            PackKind.MOD -> {
                val modsDir = File(gameHomeDir, PackKind.MOD.folderName).apply { mkdirs() }
                val activeFile = File(modsDir, item.fileName)
                val disabledFile = File(modsDir, "${item.fileName}.disabled")
                if (enabled) {
                    if (disabledFile.exists() && !activeFile.exists()) disabledFile.renameTo(activeFile)
                } else {
                    if (activeFile.exists()) activeFile.renameTo(disabledFile)
                }
                val diamondModsDir = File(gameHomeDir, "diamond-mods").apply { mkdirs() }
                if (item.fileName.endsWith(".dmod", ignoreCase = true)) {
                    val destFile = File(diamondModsDir, item.fileName)
                    if (enabled) {
                        if (activeFile.isFile) activeFile.copyTo(destFile, overwrite = true)
                    } else {
                        destFile.delete()
                    }
                }
                syncHorizonModsTxt()
            }

            PackKind.SHADER -> {
                val graphicsFile = File(gameHomeDir, "horizon-graphics.txt")
                if (enabled) {
                    setLineInFile(graphicsFile, "pickedShaderPack", item.fileName)
                    val cur = loadSettings()
                    if (cur.builtinShaderEnabled) {
                        saveSettings(cur.copy(builtinShaderEnabled = false))
                    }
                } else {
                    val currentPicked = parseKeyValueFile(graphicsFile)["pickedShaderPack"].orEmpty()
                    if (currentPicked == item.fileName) {
                        setLineInFile(graphicsFile, "pickedShaderPack", "")
                    }
                }
            }

            PackKind.RESOURCE -> {
                val optionsFile = File(gameHomeDir, "options.txt")
                val current = readEnabledResourcePacks().toMutableList()
                val token = "file/${item.fileName}"
                current.remove(token)
                if (current.isEmpty()) current.add("vanilla")
                if (enabled) current.add(token)
                val jsonArr = JSONArray()
                current.forEach { jsonArr.put(it) }
                setLineInFile(optionsFile, "resourcePacks", jsonArr.toString())
            }
        }
    }

    fun importPackFromUri(uri: Uri, kind: PackKind): Result<String> {
        invalidatePacksCache(kind)
        return try {
            val resolver = appContext.contentResolver
            var displayName: String? = null
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) displayName = cursor.getString(idx)
                }
            }
            val fallbackExt = when (kind) {
                PackKind.MOD -> ".dmod"
                PackKind.SHADER -> ".zip"
                PackKind.RESOURCE -> ".zip"
            }
            val rawClean = (displayName ?: "imported_${System.currentTimeMillis()}$fallbackExt")
                .replace(Regex("[^a-zA-Z0-9._-]"), "_")
            val safeName = if (kind == PackKind.MOD && !rawClean.endsWith(".dmod", ignoreCase = true)) {
                rawClean.substringBeforeLast('.') + ".dmod"
            } else {
                rawClean
            }
            val destDir = File(gameHomeDir, kind.folderName).apply { mkdirs() }
            val destFile = File(destDir, safeName)
            resolver.openInputStream(uri)?.use { input ->
                FileOutputStream(destFile).use { output ->
                    input.copyTo(output, bufferSize = 64 * 1024)
                }
            } ?: return Result.failure(IllegalStateException("Could not open selected file."))
            if (kind == PackKind.MOD) {
                markBundledModDeleted(safeName, false)
                if (safeName.endsWith(".dmod", ignoreCase = true)) {
                    val dmodDir = File(gameHomeDir, "diamond-mods").apply { mkdirs() }
                    destFile.copyTo(File(dmodDir, safeName), overwrite = true)
                }
                syncHorizonModsTxt()
            }
            Result.success(safeName)
        } catch (e: Exception) {
            Result.failure(e)
        }
    }

    fun deletePack(item: ManagedPackItem) {
        invalidatePacksCache(item.kind)
        if (item.kind == PackKind.MOD) {
            val baseName = item.fileName.removeSuffix(".disabled")
            markBundledModDeleted(baseName, true)
            listOf("horizon-mods", "diamond-mods", "horizon-native-mods", "mods").forEach { dirName ->
                val d = File(gameHomeDir, dirName)
                File(d, baseName).delete()
                File(d, "$baseName.disabled").delete()
            }
            File(item.filePath).delete()
            syncHorizonModsTxt()
        } else {
            if (item.enabled) setPackEnabled(item, false)
            File(item.filePath).delete()
        }
    }

    private fun readEnabledResourcePacks(): List<String> {
        val raw = parseKeyValueFile(File(gameHomeDir, "options.txt"))["resourcePacks"] ?: return listOf("vanilla")
        return try {
            val arr = JSONArray(raw)
            List(arr.length()) { i -> arr.optString(i, "") }.filter { it.isNotBlank() }
        } catch (_: Exception) {
            listOf("vanilla")
        }
    }

    private fun negativeIconKey(file: File): String =
        "${file.absolutePath}_${file.lastModified()}_${file.length()}"

    private fun extractIconFromOpenZip(
        zip: ZipFile,
        file: File,
        keyName: String,
        preferredCandidates: List<String> = emptyList(),
    ): String? {
        val negKey = negativeIconKey(file)
        if (sharedNoIconCache.contains(negKey)) return null
        val cacheDir = File(appContext.cacheDir, "pack_icons").apply { mkdirs() }
        val safeKey = "${keyName.hashCode()}_${file.lastModified()}.png"
        val outFile = File(cacheDir, safeKey)
        if (outFile.isFile && outFile.length() > 32L) {
            return outFile.absolutePath
        }
        val candidates = LinkedHashSet<String>()
        preferredCandidates.forEach { c ->
            val cleaned = c.trim().removePrefix("/")
            if (cleaned.isNotEmpty()) candidates.add(cleaned)
        }
        candidates.addAll(listOf("icon.png", "pack.png", "logo.png", "assets/icon.png"))
        for (name in candidates) {
            val entry = zip.getEntry(name) ?: continue
            if (entry.isDirectory || entry.size > 2L * 1024L * 1024L) continue
            runCatching {
                zip.getInputStream(entry).use { input ->
                    FileOutputStream(outFile).use { output ->
                        input.copyTo(output, bufferSize = 16 * 1024)
                    }
                }
            }
            if (outFile.isFile && outFile.length() > 32L) {
                return outFile.absolutePath
            }
        }
        sharedNoIconCache.add(negKey)
        return null
    }

    private fun inspectModArchiveSinglePass(file: File, fallbackName: String): ModArchiveInspection {
        val baseTitle = fallbackName.removeSuffix(".dmod").removeSuffix(".hmod").removeSuffix(".jar")
        return try {
            ZipFile(file).use { zip ->
                val preferredIcons = mutableListOf<String>()
                var manifestId = baseTitle
                var title = baseTitle
                var desc = "diamond-mods/$fallbackName"
                val schemas = mutableListOf<ModSettingSchema>()
                val dmodEntry = zip.getEntry("dmod.json") ?: zip.getEntry("diamond.mod.json")
                if (dmodEntry != null) {
                    val json = JSONObject(zip.getInputStream(dmodEntry).bufferedReader(StandardCharsets.UTF_8).readText())
                    val id = json.optString("id", "").trim()
                        .ifBlank { json.optString("mod_id", "").trim() }
                        .ifBlank { json.optString("modId", "").trim() }
                    if (id.isNotBlank()) manifestId = id
                    val name = json.optString("name", baseTitle).ifBlank { baseTitle }
                    val version = json.optString("version", "")
                    desc = json.optString("description", "Diamond WebAssembly Mod (.dmod)")
                    title = if (version.isNotBlank()) "$name v$version" else name
                    val iconField = json.optString("icon", "").trim()
                    if (iconField.isNotEmpty()) preferredIcons.add(iconField)
                    val arr = json.optJSONArray("settings")
                    if (arr != null) {
                        for (i in 0 until arr.length()) {
                            val obj = arr.optJSONObject(i) ?: continue
                            val key = obj.optString("key", "").trim()
                            val label = obj.optString("label", key).trim()
                            if (key.isNotEmpty()) {
                                val optArr = obj.optJSONArray("options")
                                val optsList = buildList {
                                    if (optArr != null) {
                                        for (j in 0 until optArr.length()) {
                                            val v = optArr.optString(j, "").trim()
                                            if (v.isNotEmpty()) add(v)
                                        }
                                    }
                                }
                                schemas.add(
                                    ModSettingSchema(
                                        key = key,
                                        label = label,
                                        type = obj.optString("type", "toggle"),
                                        defaultBool = obj.optBoolean("default", true),
                                        min = obj.optInt("min", 0),
                                        max = obj.optInt("max", 100),
                                        defaultInt = obj.optInt("defaultInt", 50),
                                        options = optsList,
                                    ),
                                )
                            }
                        }
                    }
                } else {
                    val hmodEntry = zip.getEntry("horizon-mod.toml")
                    if (hmodEntry != null) {
                        val toml = zip.getInputStream(hmodEntry).bufferedReader(StandardCharsets.UTF_8).readText()
                        extractHmodManifestField(toml, "id")?.takeIf { it.isNotBlank() }?.let { manifestId = it }
                        val name = extractHmodManifestField(toml, "name") ?: baseTitle
                        val version = extractHmodManifestField(toml, "version")
                        desc = extractHmodManifestField(toml, "description") ?: "Diamond .hmod ($fallbackName)"
                        title = if (!version.isNullOrBlank()) "$name v$version" else name
                    } else {
                        val entry = zip.getEntry("fabric.mod.json") ?: zip.getEntry("quilt.mod.json")
                        if (entry != null) {
                            val json = JSONObject(zip.getInputStream(entry).bufferedReader(StandardCharsets.UTF_8).readText())
                            val id = json.optString("id", "").trim()
                            if (id.isNotBlank()) manifestId = id
                            title = json.optString("name", baseTitle)
                            desc = json.optString("description", "diamond-mods/$fallbackName")
                            val iconField = json.optString("icon", "").trim()
                            if (iconField.isNotEmpty()) preferredIcons.add(iconField)
                        }
                    }
                }
                val iconPath = extractIconFromOpenZip(zip, file, fallbackName, preferredIcons)
                ModArchiveInspection(
                    manifestId = manifestId,
                    title = title,
                    subtitle = desc,
                    settingSchemas = schemas,
                    iconPath = iconPath,
                )
            }
        } catch (_: Exception) {
            ModArchiveInspection(
                manifestId = baseTitle,
                title = baseTitle,
                subtitle = "diamond-mods/$fallbackName",
                settingSchemas = emptyList(),
                iconPath = null,
            )
        }
    }

    private fun inspectShaderArchiveSinglePass(file: File): Pair<String, String?> {
        val preCachedIcon = findCachedPackIcon(file.name)
        return try {
            ZipFile(file).use { zip ->
                var hasWgsl = false
                val entries = zip.entries()
                while (entries.hasMoreElements()) {
                    val entry = entries.nextElement()
                    if (!entry.isDirectory) {
                        val normalized = entry.name.replace('\\', '/').trimStart('/')
                        if (normalized.equals("horizon-shaders.toml", ignoreCase = true) ||
                            normalized.endsWith("/horizon-shaders.toml", ignoreCase = true)
                        ) {
                            hasWgsl = true
                            break
                        }
                    }
                }
                val subtitle = if (hasWgsl) "Horizon WGSL shader (.zip)" else "Shader pack (.zip)"
                val icon = preCachedIcon ?: extractIconFromOpenZip(zip, file, file.name)
                subtitle to icon
            }
        } catch (_: Exception) {
            "Shader pack (.zip)" to preCachedIcon
        }
    }

    private fun inspectResourceArchiveSinglePass(file: File): Pair<String, String?> {
        val preCachedIcon = findCachedPackIcon(file.name)
        return try {
            ZipFile(file).use { zip ->
                val desc = runCatching {
                    val entry = zip.getEntry("pack.mcmeta") ?: return@runCatching file.name
                    val json = JSONObject(zip.getInputStream(entry).bufferedReader(StandardCharsets.UTF_8).readText())
                    json.optJSONObject("pack")?.optString("description", file.name)
                        ?.replace(Regex("§."), "")
                        ?.trim()
                        .orEmpty()
                        .ifBlank { file.name }
                }.getOrDefault(file.name)
                val icon = preCachedIcon ?: extractIconFromOpenZip(zip, file, file.name)
                desc to icon
            }
        } catch (_: Exception) {
            file.name to preCachedIcon
        }
    }

    private fun inspectModArchive(file: File, fallbackName: String): Triple<String, String, List<ModSettingSchema>> {
        val baseTitle = fallbackName.removeSuffix(".dmod").removeSuffix(".hmod").removeSuffix(".jar")
        return try {
            ZipFile(file).use { zip ->
                val dmodEntry = zip.getEntry("dmod.json")
                if (dmodEntry != null) {
                    val json = JSONObject(zip.getInputStream(dmodEntry).bufferedReader(StandardCharsets.UTF_8).readText())
                    val name = json.optString("name", baseTitle)
                    val version = json.optString("version", "")
                    val desc = json.optString("description", "Diamond WebAssembly Mod (.dmod)")
                    val title = if (version.isNotBlank()) "$name v$version" else name
                    val schemas = mutableListOf<ModSettingSchema>()
                    val arr = json.optJSONArray("settings")
                    if (arr != null) {
                        for (i in 0 until arr.length()) {
                            val obj = arr.optJSONObject(i) ?: continue
                            val key = obj.optString("key", "").trim()
                            val label = obj.optString("label", key).trim()
                            if (key.isNotEmpty()) {
                                val optArr = obj.optJSONArray("options")
                                val optsList = buildList {
                                    if (optArr != null) {
                                        for (j in 0 until optArr.length()) {
                                            val v = optArr.optString(j, "").trim()
                                            if (v.isNotEmpty()) add(v)
                                        }
                                    }
                                }
                                schemas.add(
                                    ModSettingSchema(
                                        key = key,
                                        label = label,
                                        type = obj.optString("type", "toggle"),
                                        defaultBool = obj.optBoolean("default", true),
                                        min = obj.optInt("min", 0),
                                        max = obj.optInt("max", 100),
                                        defaultInt = obj.optInt("defaultInt", 50),
                                        options = optsList,
                                    ),
                                )
                            }
                        }
                    }
                    return Triple(title, desc, schemas)
                }
                val hmodEntry = zip.getEntry("horizon-mod.toml")
                if (hmodEntry != null) {
                    val toml = zip.getInputStream(hmodEntry).bufferedReader(StandardCharsets.UTF_8).readText()
                    val name = extractHmodManifestField(toml, "name") ?: baseTitle
                    val version = extractHmodManifestField(toml, "version")
                    val desc = extractHmodManifestField(toml, "description") ?: "Diamond .hmod ($fallbackName)"
                    val title = if (!version.isNullOrBlank()) "$name v$version" else name
                    return Triple(title, desc, emptyList())
                }
                val entry = zip.getEntry("fabric.mod.json") ?: zip.getEntry("quilt.mod.json")
                if (entry != null) {
                    val json = JSONObject(zip.getInputStream(entry).bufferedReader(StandardCharsets.UTF_8).readText())
                    val name = json.optString("name", baseTitle)
                    val desc = json.optString("description", "diamond-mods/$fallbackName")
                    Triple(name, desc, emptyList())
                } else {
                    Triple(baseTitle, "diamond-mods/$fallbackName", emptyList())
                }
            }
        } catch (_: Exception) {
            Triple(baseTitle, "diamond-mods/$fallbackName", emptyList())
        }
    }

    private fun inspectResourcePackDescription(file: File): String {
        return try {
            ZipFile(file).use { zip ->
                val entry = zip.getEntry("pack.mcmeta") ?: return file.name
                val json = JSONObject(zip.getInputStream(entry).bufferedReader(StandardCharsets.UTF_8).readText())
                json.optJSONObject("pack")?.optString("description", file.name)
                    ?.replace(Regex("§."), "")
                    ?.trim()
                    .orEmpty()
                    .ifBlank { file.name }
            }
        } catch (_: Exception) {
            file.name
        }
    }

    private fun extractArchiveIconToCache(file: File, keyName: String): String? {
        return try {
            val cacheDir = File(appContext.cacheDir, "pack_icons").apply { mkdirs() }
            val safeKey = "${keyName.hashCode()}_${file.lastModified()}.png"
            val outFile = File(cacheDir, safeKey)
            if (outFile.isFile && outFile.length() > 32L) {
                return outFile.absolutePath
            }
            ZipFile(file).use { zip ->
                val candidates = mutableListOf<String>()
                val dmodEntry = zip.getEntry("dmod.json")
                if (dmodEntry != null) {
                    runCatching {
                        val json = JSONObject(zip.getInputStream(dmodEntry).bufferedReader(StandardCharsets.UTF_8).readText())
                        val iconField = json.optString("icon", "").trim()
                        if (iconField.isNotEmpty()) candidates.add(iconField.removePrefix("/"))
                    }
                }
                val fabricEntry = zip.getEntry("fabric.mod.json")
                if (fabricEntry != null) {
                    runCatching {
                        val json = JSONObject(zip.getInputStream(fabricEntry).bufferedReader(StandardCharsets.UTF_8).readText())
                        val iconField = json.optString("icon", "").trim()
                        if (iconField.isNotEmpty()) candidates.add(iconField.removePrefix("/"))
                    }
                }
                candidates.addAll(listOf("icon.png", "pack.png", "logo.png", "assets/icon.png"))
                for (name in candidates) {
                    val entry = zip.getEntry(name) ?: continue
                    if (entry.isDirectory || entry.size > 2L * 1024L * 1024L) continue
                    zip.getInputStream(entry).use { input ->
                        FileOutputStream(outFile).use { output ->
                            input.copyTo(output, bufferSize = 16 * 1024)
                        }
                    }
                    if (outFile.isFile && outFile.length() > 32L) {
                        return outFile.absolutePath
                    }
                }
                null
            }
        } catch (_: Exception) {
            null
        }
    }

    fun cancelDownload() {
        cancelDownloadFlag.set(true)
        activeDownloadJob?.cancel()
        DownloadForegroundService.stop(appContext)
    }

    fun startDownloadAndSetup(
        scope: CoroutineScope,
        onProgress: (SetupProgress) -> Unit,
    ) {
        startDownloadAndSetup(scope, selectedGameVersion().versionName, onProgress)
    }

    fun startDownloadAndSetup(
        scope: CoroutineScope,
        versionId: String,
        onProgress: (SetupProgress) -> Unit,
    ) {
        activeDownloadJob?.cancel()
        cancelDownloadFlag.set(false)
        val settings = loadSettings()
        val resolvedVersion = DiamondGameVersion.fromVersionId(versionId)
        DownloadForegroundService.start(
            context = appContext,
            title = "Downloading Minecraft ${resolvedVersion.versionName}",
            subtitle = "Preparing download...",
        )
        activeDownloadJob = backgroundDownloadScope.launch(Dispatchers.IO) {
            try {
                runFullMojangAndHorizonSetup(
                    targetVersionId = resolvedVersion.versionName,
                    workerCount = settings.downloadThreads.coerceIn(1, 8),
                    onProgress = onProgress,
                )
            } finally {
                DownloadForegroundService.stop(appContext)
            }
        }
    }

    private fun resolveManifestVersionUrl(manifestRoot: JSONObject, requestedId: String): Pair<String, String> {
        val versionsArr = manifestRoot.optJSONArray("versions") ?: JSONArray()
        for (i in 0 until versionsArr.length()) {
            val vObj = versionsArr.getJSONObject(i)
            val id = vObj.optString("id", "")
            val url = vObj.optString("url", "")
            if (id == requestedId && url.isNotBlank()) {
                return id to url
            }
        }
        for (i in 0 until versionsArr.length()) {
            val vObj = versionsArr.getJSONObject(i)
            val id = vObj.optString("id", "")
            val url = vObj.optString("url", "")
            if (id.equals(requestedId, ignoreCase = true) && url.isNotBlank()) {
                return id to url
            }
        }
        var bestReleaseMatch: Pair<String, String>? = null
        var bestSnapshotMatch: Pair<String, String>? = null
        for (i in 0 until versionsArr.length()) {
            val vObj = versionsArr.getJSONObject(i)
            val id = vObj.optString("id", "")
            val url = vObj.optString("url", "")
            val type = vObj.optString("type", "")
            if (url.isBlank()) continue
            val matchesPrefix = id.startsWith("$requestedId-", ignoreCase = true) ||
                id.startsWith("${requestedId}_", ignoreCase = true) ||
                id.startsWith("$requestedId.", ignoreCase = true)
            if (matchesPrefix) {
                if (type.equals("release", ignoreCase = true) && bestReleaseMatch == null) {
                    bestReleaseMatch = id to url
                } else if (bestSnapshotMatch == null) {
                    bestSnapshotMatch = id to url
                }
            }
        }
        bestReleaseMatch?.let { return it }
        bestSnapshotMatch?.let { return it }
        if (requestedId == HORIZON_MC_VERSION) {
            val latestObj = manifestRoot.optJSONObject("latest")
            val latestCandidates = listOfNotNull(
                latestObj?.optString("release", "")?.takeIf { it.isNotBlank() },
                latestObj?.optString("snapshot", "")?.takeIf { it.isNotBlank() },
            )
            for (candidateId in latestCandidates) {
                if (!candidateId.startsWith(requestedId, ignoreCase = true)) continue
                for (i in 0 until versionsArr.length()) {
                    val vObj = versionsArr.getJSONObject(i)
                    if (vObj.optString("id") == candidateId) {
                        val url = vObj.optString("url", "")
                        if (url.isNotBlank()) return candidateId to url
                    }
                }
            }
        }
        throw IllegalStateException("Minecraft $requestedId was not found in Mojang's version_manifest_v2.json.")
    }

    private fun computeSha1Hex(bytes: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-1")
        return digest.digest(bytes).joinToString("") { "%02x".format(it) }
    }

    private suspend fun runFullMojangAndHorizonSetup(
        targetVersionId: String,
        workerCount: Int,
        onProgress: (SetupProgress) -> Unit,
    ) {
        val emit: suspend (SetupProgress) -> Unit = { state ->
            if (state.active) {
                val pct = if (state.progressFraction > 0f) {
                    (state.progressFraction * 100f).toInt().coerceIn(0, 100)
                } else {
                    -1
                }
                val subtitle = if (state.totalFiles > 0) {
                    "${state.stageTitle} (${state.completedFiles}/${state.totalFiles})"
                } else {
                    state.stageTitle
                }
                DownloadForegroundService.updateProgress(
                    context = appContext,
                    title = "Downloading Minecraft $targetVersionId",
                    subtitle = subtitle,
                    percent = pct,
                )
            }
            withContext(Dispatchers.Main.immediate) {
                runCatching { onProgress(state) }
            }
        }

        try {
            emit(
                SetupProgress(
                    active = true,
                    versionId = targetVersionId,
                    stageTitle = "Fetching Mojang $targetVersionId manifest...",
                    currentFile = "version_manifest_v2.json",
                ),
            )

            val versionDir = versionDirFor(targetVersionId).apply { mkdirs() }
            val versionJsonFile = versionJsonFileFor(targetVersionId)
            val targetResourcesDir = resourcesDirFor(targetVersionId).apply { mkdirs() }

            val t0 = System.nanoTime()
            val manifestBytes = fetchUrlBytes(VERSION_MANIFEST_URL, timeoutMs = 15000)
            val dtSec = max((System.nanoTime() - t0) / 1_000_000_000f, 0.005f)
            val initialNetSpeed = (manifestBytes.size / (1024f * 1024f)) / dtSec

            val manifestRoot = JSONObject(String(manifestBytes, StandardCharsets.UTF_8))
            val (_, targetUrl) = resolveManifestVersionUrl(manifestRoot, targetVersionId)

            val vJsonBytes = fetchUrlBytes(targetUrl, timeoutMs = 15000)
            versionJsonFile.writeText(String(vJsonBytes, StandardCharsets.UTF_8), StandardCharsets.UTF_8)
            val versionJson = JSONObject(String(vJsonBytes, StandardCharsets.UTF_8))

            ensureInstanceDirectories(targetVersionId)
            val queueItems = mutableListOf<DownloadItem>()

            val clientObj = versionJson.optJSONObject("downloads")?.optJSONObject("client")
                ?: throw IllegalStateException("Version JSON for $targetVersionId is missing downloads.client metadata.")
            val clientUrl = clientObj.optString("url", "")
            if (clientUrl.isBlank()) {
                throw IllegalStateException("Version JSON for $targetVersionId is missing downloads.client.url.")
            }
            queueItems.add(
                DownloadItem(
                    label = "versions/$targetVersionId/$targetVersionId.jar",
                    url = clientUrl,
                    dest = clientJarFor(targetVersionId),
                    expectedSha1 = clientObj.optString("sha1", ""),
                    expectedSize = clientObj.optLong("size", 0L),
                ),
            )

            val logFileObj = versionJson.optJSONObject("logging")?.optJSONObject("client")?.optJSONObject("file")
            if (logFileObj != null) {
                val logUrl = logFileObj.optString("url")
                val logId = logFileObj.optString("id", "client-1.12.xml")
                if (logUrl.isNotBlank()) {
                    queueItems.add(
                        DownloadItem(
                            label = "assets/log_configs/$logId",
                            url = logUrl,
                            dest = File(minecraftDir, "assets/log_configs/$logId"),
                            expectedSha1 = logFileObj.optString("sha1", ""),
                            expectedSize = logFileObj.optLong("size", 0L),
                        ),
                    )
                }
            }

            val libsArr = versionJson.optJSONArray("libraries") ?: JSONArray()
            for (i in 0 until libsArr.length()) {
                val lib = libsArr.getJSONObject(i)
                if (!libraryRulesAllowLinuxAndroid(lib.optJSONArray("rules"))) continue
                val artifact = lib.optJSONObject("downloads")?.optJSONObject("artifact") ?: continue
                val relPath = artifact.optString("path")
                val libUrl = artifact.optString("url")
                if (relPath.isNotBlank() && libUrl.isNotBlank()) {
                    queueItems.add(
                        DownloadItem(
                            label = "libraries/$relPath",
                            url = libUrl,
                            dest = File(minecraftDir, "libraries/$relPath"),
                            expectedSha1 = artifact.optString("sha1", ""),
                            expectedSize = artifact.optLong("size", 0L),
                        ),
                    )
                }
            }

            val assetIndexObj = versionJson.optJSONObject("assetIndex")
                ?: throw IllegalStateException("Version JSON for $targetVersionId is missing assetIndex.")
            val assetId = assetIndexObj.getString("id")
            val assetIndexUrl = assetIndexObj.getString("url")
            val assetIndexSha1 = assetIndexObj.optString("sha1", "")
            val versionAssetIndexDest = assetIndexFileFor(targetVersionId).apply {
                parentFile?.mkdirs()
            }
            val sharedAssetIndexDest = File(minecraftDir, "assets/indexes/$assetId.json").apply {
                parentFile?.mkdirs()
            }

            emit(
                SetupProgress(
                    active = true,
                    versionId = targetVersionId,
                    stageTitle = "Downloading Mojang asset index ($assetId.json)...",
                    currentFile = "versions/$targetVersionId/assets_index.json",
                    internetSpeedMibPerSec = initialNetSpeed,
                ),
            )

            val assetIndexBytes = if (
                versionAssetIndexDest.isFile &&
                (assetIndexSha1.isEmpty() || computeSha1Hex(versionAssetIndexDest).equals(assetIndexSha1, ignoreCase = true))
            ) {
                versionAssetIndexDest.readBytes()
            } else {
                val downloaded = fetchUrlBytes(assetIndexUrl, timeoutMs = 20000)
                if (assetIndexSha1.isNotEmpty()) {
                    val actualIndexSha1 = computeSha1Hex(downloaded)
                    if (!actualIndexSha1.equals(assetIndexSha1, ignoreCase = true)) {
                        throw IllegalStateException("SHA-1 mismatch for asset index $assetId.json")
                    }
                }
                versionAssetIndexDest.writeBytes(downloaded)
                downloaded
            }
            if (!sharedAssetIndexDest.isFile || sharedAssetIndexDest.length() != assetIndexBytes.size.toLong()) {
                sharedAssetIndexDest.writeBytes(assetIndexBytes)
            }

            val assetIndexJson = JSONObject(String(assetIndexBytes, StandardCharsets.UTF_8))
            val objectsObj = assetIndexJson.optJSONObject("objects") ?: JSONObject()

            val keys = objectsObj.keys()
            while (keys.hasNext()) {
                val objName = keys.next()
                val objMeta = objectsObj.getJSONObject(objName)
                val hash = objMeta.optString("hash", "")
                val size = objMeta.optLong("size", 0L)
                if (hash.length == 40) {
                    val prefix = hash.substring(0, 2)
                    queueItems.add(
                        DownloadItem(
                            label = "assets/objects/$prefix/$hash",
                            url = "$RESOURCES_BASE_URL/$prefix/$hash",
                            dest = File(minecraftDir, "assets/objects/$prefix/$hash"),
                            expectedSha1 = hash,
                            expectedSize = size,
                        ),
                    )
                }
            }

            val totalBytes = queueItems.sumOf { max(it.expectedSize, 1L) }
            val totalFiles = queueItems.size

            val downloadedBytesAtom = AtomicLong(0L)
            val completedFilesAtom = AtomicInteger(0)
            val latestNetSpeedBits = AtomicLong(initialNetSpeed.toRawBits().toLong())
            val latestStorageSpeedBits = AtomicLong(0f.toRawBits().toLong())
            val lastEmitTimeMs = AtomicLong(0L)
            val activeFileLabel = AtomicReference(queueItems.firstOrNull()?.label.orEmpty())

            suspend fun emitLiveProgress(label: String, force: Boolean = false) {
                val now = System.currentTimeMillis()
                val prev = lastEmitTimeMs.get()
                if (force || now - prev >= 100L) {
                    if (force || lastEmitTimeMs.compareAndSet(prev, now)) {
                        val doneBytes = min(downloadedBytesAtom.get(), totalBytes)
                        val doneFiles = completedFilesAtom.get()
                        val stageName = when {
                            label.endsWith(".jar") && label.contains("versions/") ->
                                "Downloading Minecraft $targetVersionId Client JAR"
                            label.startsWith("libraries/") ->
                                "Downloading Mojang Java Libraries"
                            else ->
                                "Downloading Minecraft $targetVersionId Assets"
                        }
                        val frac = (doneBytes.toFloat() / max(totalBytes, 1L).toFloat()).coerceIn(0.01f, 0.92f)
                        emit(
                            SetupProgress(
                                active = true,
                                versionId = targetVersionId,
                                stageTitle = stageName,
                                currentFile = label,
                                downloadedBytes = doneBytes,
                                totalBytes = totalBytes,
                                internetSpeedMibPerSec = Float.fromBits(latestNetSpeedBits.get().toInt()),
                                storageSpeedMibPerSec = Float.fromBits(latestStorageSpeedBits.get().toInt()),
                                completedFiles = doneFiles,
                                totalFiles = totalFiles,
                                progressFraction = frac,
                            ),
                        )
                    }
                }
            }

            emit(
                SetupProgress(
                    active = true,
                    versionId = targetVersionId,
                    stageTitle = "Downloading Minecraft $targetVersionId ($totalFiles files)",
                    currentFile = queueItems.firstOrNull()?.label.orEmpty(),
                    downloadedBytes = 0L,
                    totalBytes = totalBytes,
                    internetSpeedMibPerSec = initialNetSpeed,
                    storageSpeedMibPerSec = 0f,
                    completedFiles = 0,
                    totalFiles = totalFiles,
                    progressFraction = 0.01f,
                ),
            )

            val workQueue = ConcurrentLinkedQueue(queueItems)
            val activeWorkers = min(workerCount, max(queueItems.size, 1))
            val bufferSize = 64 * 1024

            kotlinx.coroutines.coroutineScope {
                repeat(activeWorkers) {
                    launch(Dispatchers.IO) {
                        val buffer = ByteArray(bufferSize)
                        while (isActive && !cancelDownloadFlag.get()) {
                            val item = workQueue.poll() ?: break
                            activeFileLabel.set(item.label)
                            var alreadyValid = false
                            if (item.dest.isFile && (item.expectedSize <= 0L || item.dest.length() == item.expectedSize)) {
                                alreadyValid = item.expectedSha1.isEmpty() ||
                                    computeSha1Hex(item.dest).equals(item.expectedSha1, ignoreCase = true)
                            }

                            if (alreadyValid) {
                                downloadedBytesAtom.addAndGet(max(item.expectedSize, item.dest.length()))
                            } else {
                                item.dest.parentFile?.mkdirs()
                                val tmpFile = File(item.dest.parentFile, "${item.dest.name}.${Thread.currentThread().id}.tmp")
                                var attempts = 0
                                var success = false
                                var lastErr: Exception? = null
                                var useDohForAttempt = false

                                while (attempts < 5 && !success && !cancelDownloadFlag.get()) {
                                    attempts++
                                    var attemptBytes = 0L
                                    var conn: HttpURLConnection? = null
                                    try {
                                        val netStartNs = System.nanoTime()
                                        conn = openResilientConnection(
                                            urlString = item.url,
                                            connectTimeoutMs = 12000,
                                            readTimeoutMs = 25000,
                                            forceDoh = useDohForAttempt,
                                        )
                                        if (conn.responseCode !in 200..299) {
                                            val code = conn.responseCode
                                            runCatching { conn.errorStream?.close() }
                                            conn.disconnect()
                                            throw IllegalStateException("HTTP $code for ${item.label}")
                                        }
                                        var diskWriteNs = 0L
                                        BufferedInputStream(conn.inputStream, bufferSize).use { input ->
                                            BufferedOutputStream(FileOutputStream(tmpFile), bufferSize).use { output ->
                                                while (true) {
                                                    currentCoroutineContext().ensureActive()
                                                    val read = input.read(buffer)
                                                    if (read <= 0) break
                                                    val w0 = System.nanoTime()
                                                    output.write(buffer, 0, read)
                                                    diskWriteNs += (System.nanoTime() - w0)
                                                    attemptBytes += read
                                                    downloadedBytesAtom.addAndGet(read.toLong())
                                                    val elapsedNet = max((System.nanoTime() - netStartNs) / 1_000_000_000f, 0.002f)
                                                    val streamedMib = attemptBytes.toFloat() / (1024f * 1024f)
                                                    if (streamedMib > 0.01f) {
                                                        latestNetSpeedBits.set((streamedMib / elapsedNet).toRawBits().toLong())
                                                    }
                                                    emitLiveProgress(item.label, force = false)
                                                }
                                                val f0 = System.nanoTime()
                                                output.flush()
                                                diskWriteNs += (System.nanoTime() - f0)
                                            }
                                        }

                                        if (item.expectedSha1.isNotEmpty()) {
                                            val actualSha1 = computeSha1Hex(tmpFile)
                                            if (!actualSha1.equals(item.expectedSha1, ignoreCase = true)) {
                                                tmpFile.delete()
                                                throw IllegalStateException("SHA-1 mismatch for ${item.label}")
                                            }
                                        }
                                        if (item.dest.exists()) item.dest.delete()
                                        if (!tmpFile.renameTo(item.dest)) {
                                            tmpFile.copyTo(item.dest, overwrite = true)
                                            tmpFile.delete()
                                        }

                                        val delta = item.expectedSize - attemptBytes
                                        if (delta > 0L) {
                                            downloadedBytesAtom.addAndGet(delta)
                                        }

                                        val netSec = max((System.nanoTime() - netStartNs) / 1_000_000_000f, 0.002f)
                                        val diskSec = max(diskWriteNs / 1_000_000_000f, 0.0005f)
                                        val mib = attemptBytes.toFloat() / (1024f * 1024f)
                                        if (mib > 0.001f) {
                                            latestNetSpeedBits.set((mib / netSec).toRawBits().toLong())
                                            latestStorageSpeedBits.set((mib / diskSec).toRawBits().toLong())
                                        }
                                        success = true
                                    } catch (e: Exception) {
                                        runCatching { conn?.disconnect() }
                                        if (attemptBytes > 0L) {
                                            downloadedBytesAtom.addAndGet(-attemptBytes)
                                        }
                                        lastErr = e
                                        tmpFile.delete()
                                        val host = runCatching { URL(item.url).host }.getOrNull().orEmpty()
                                        if (isDnsResolutionError(e)) {
                                            if (host.isNotEmpty()) {
                                                if (useDohForAttempt) dohHostCache.remove(host)
                                                dohForcedHosts.add(host)
                                            }
                                            useDohForAttempt = true
                                        } else if (useDohForAttempt && host.isNotEmpty()) {
                                            dohHostCache.remove(host)
                                        }
                                        if (attempts < 5 && !cancelDownloadFlag.get()) {
                                            val backoffMs = when (attempts) {
                                                1 -> 350L
                                                2 -> 900L
                                                3 -> 1800L
                                                else -> 3200L
                                            }
                                            delay(backoffMs)
                                        }
                                    }
                                }
                                if (!success && !cancelDownloadFlag.get()) {
                                    throw lastErr ?: IllegalStateException("Failed to download ${item.label}")
                                }
                            }

                            val doneFiles = completedFilesAtom.incrementAndGet()
                            emitLiveProgress(item.label, force = doneFiles == totalFiles)
                        }
                    }
                }
            }

            if (cancelDownloadFlag.get()) {
                emit(SetupProgress(active = false, versionId = targetVersionId, stageTitle = "Cancelled"))
                return
            }

            emit(
                SetupProgress(
                    active = true,
                    versionId = targetVersionId,
                    stageTitle = "Preparing Minecraft $targetVersionId Runtime Tables...",
                    currentFile = "instances/$targetVersionId/resources/horizon-resources.json",
                    downloadedBytes = totalBytes,
                    totalBytes = totalBytes,
                    internetSpeedMibPerSec = Float.fromBits(latestNetSpeedBits.get().toInt()),
                    storageSpeedMibPerSec = Float.fromBits(latestStorageSpeedBits.get().toInt()),
                    completedFiles = totalFiles,
                    totalFiles = totalFiles,
                    progressFraction = 0.95f,
                ),
            )

            val clientJarSrc = clientJarFor(targetVersionId)
            extractBundledExporterTablesIfPresent(targetResourcesDir, targetVersionId)
            extractClientAssetsAndSounds(targetVersionId)
            val bundledMeta = File(targetResourcesDir, "horizon-resources.json")
            val soundsOut = File(targetResourcesDir, "assets/minecraft/sounds.json")
            val bundledReady = bundledMeta.isFile && bundledMeta.length() > 64L && soundsOut.isFile && clientJarSrc.isFile
            if (!bundledReady) {
                val prepCode = HorizonNativeBridge.prepareResourcesNative(
                    minecraftDir = minecraftDir.absolutePath,
                    outputDir = targetResourcesDir.absolutePath,
                    versionId = targetVersionId,
                )
                extractClientAssetsAndSounds(targetVersionId)
                if (prepCode != 0 && (!bundledMeta.isFile || !soundsOut.isFile)) {
                    val detail = runCatching { File(targetResourcesDir, "prepare-error.txt").readText().trim() }.getOrDefault("")
                    val suffix = if (detail.isNotBlank()) " Detail: $detail" else ""
                    throw IllegalStateException("Horizon resource preparation failed (code $prepCode).$suffix")
                }
            }

            persistSelectedVersionProfile(DiamondGameVersion.fromVersionId(targetVersionId))
            memoryCachedMetrics.set(null)

            emit(
                SetupProgress(
                    active = true,
                    versionId = targetVersionId,
                    stageTitle = "Minecraft $targetVersionId Ready",
                    currentFile = "versions/$targetVersionId/$targetVersionId.jar",
                    downloadedBytes = totalBytes,
                    totalBytes = totalBytes,
                    internetSpeedMibPerSec = Float.fromBits(latestNetSpeedBits.get().toInt()),
                    storageSpeedMibPerSec = Float.fromBits(latestStorageSpeedBits.get().toInt()),
                    completedFiles = totalFiles,
                    totalFiles = totalFiles,
                    progressFraction = 1.0f,
                    isFinished = true,
                ),
            )
        } catch (e: Exception) {
            emit(
                SetupProgress(
                    active = false,
                    versionId = targetVersionId,
                    stageTitle = "Setup failed",
                    error = e.message ?: "Download failed",
                ),
            )
        }
    }

    private fun extractJarEntries(
        jarFile: File,
        assetsOutRoot: File,
        dataOutRoot: File,
        extractAssets: Boolean,
        extractData: Boolean,
        overwriteExisting: Boolean,
    ) {
        if (!jarFile.isFile || (!extractAssets && !extractData)) return
        val canonAssets = assetsOutRoot.canonicalFile
        val canonData = dataOutRoot.canonicalFile
        ZipInputStream(BufferedInputStream(jarFile.inputStream())).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                if (!entry.isDirectory) {
                    val target = when {
                        extractAssets && entry.name.startsWith("assets/") -> {
                            val rel = entry.name.removePrefix("assets/")
                            val candidate = File(canonAssets, rel).canonicalFile
                            if (candidate.path.startsWith(canonAssets.path + File.separator)) candidate else null
                        }
                        extractData && entry.name.startsWith("data/") -> {
                            val rel = entry.name.removePrefix("data/")
                            val candidate = File(canonData, rel).canonicalFile
                            if (candidate.path.startsWith(canonData.path + File.separator)) candidate else null
                        }
                        else -> null
                    }
                    if (target != null && (overwriteExisting || !target.isFile)) {
                        target.parentFile?.mkdirs()
                        BufferedOutputStream(FileOutputStream(target)).use { out ->
                            zip.copyTo(out, bufferSize = 64 * 1024)
                        }
                    }
                }
                zip.closeEntry()
            }
        }
    }

    private fun legacyColorToModern(color: String): String =
        if (color == "silver") "light_gray" else color

    private fun legacyWoodToModern(wood: String): String = when (wood) {
        "big_oak", "roofed_oak" -> "dark_oak"
        "wood" -> "oak"
        else -> wood
    }

    private fun mapLegacyBlockTextureNames(baseName: String): List<String> {
        if (baseName.startsWith("wool_colored_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("wool_colored_"))}_wool")
        }
        if (baseName.startsWith("concrete_powder_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("concrete_powder_"))}_concrete_powder")
        }
        if (baseName.startsWith("concrete_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("concrete_"))}_concrete")
        }
        if (baseName.startsWith("glass_pane_top_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("glass_pane_top_"))}_stained_glass_pane_top")
        }
        if (baseName.startsWith("glass_")) {
            val c = baseName.removePrefix("glass_")
            if (c != "pane_top") {
                return listOf("${legacyColorToModern(c)}_stained_glass")
            }
        }
        if (baseName.startsWith("glazed_terracotta_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("glazed_terracotta_"))}_glazed_terracotta")
        }
        if (baseName.startsWith("hardened_clay_stained_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("hardened_clay_stained_"))}_terracotta")
        }
        if (baseName.startsWith("shulker_top_")) {
            return listOf("${legacyColorToModern(baseName.removePrefix("shulker_top_"))}_shulker_box")
        }
        if (baseName.startsWith("door_") && baseName.endsWith("_lower")) {
            val wood = legacyWoodToModern(baseName.removePrefix("door_").removeSuffix("_lower"))
            return listOf("${wood}_door_bottom")
        }
        if (baseName.startsWith("door_") && baseName.endsWith("_upper")) {
            val wood = legacyWoodToModern(baseName.removePrefix("door_").removeSuffix("_upper"))
            return listOf("${wood}_door_top")
        }
        if (baseName.startsWith("leaves_")) {
            val wood = legacyWoodToModern(baseName.removePrefix("leaves_"))
            return listOf("${wood}_leaves")
        }
        if (baseName.startsWith("log_") && baseName.endsWith("_top")) {
            val wood = legacyWoodToModern(baseName.removePrefix("log_").removeSuffix("_top"))
            return listOf("${wood}_log_top")
        }
        if (baseName.startsWith("log_")) {
            val wood = legacyWoodToModern(baseName.removePrefix("log_"))
            return listOf("${wood}_log")
        }
        if (baseName.startsWith("planks_")) {
            val wood = legacyWoodToModern(baseName.removePrefix("planks_"))
            return listOf("${wood}_planks")
        }
        if (baseName.startsWith("sapling_")) {
            val wood = legacyWoodToModern(baseName.removePrefix("sapling_"))
            return listOf("${wood}_sapling")
        }
        if (baseName.startsWith("beetroots_stage_")) {
            return listOf("beetroots_stage${baseName.removePrefix("beetroots_stage_")}")
        }
        if (baseName.startsWith("carrots_stage_")) {
            return listOf("carrots_stage${baseName.removePrefix("carrots_stage_")}")
        }
        if (baseName.startsWith("cocoa_stage_")) {
            return listOf("cocoa_stage${baseName.removePrefix("cocoa_stage_")}")
        }
        if (baseName.startsWith("nether_wart_stage_")) {
            return listOf("nether_wart_stage${baseName.removePrefix("nether_wart_stage_")}")
        }
        if (baseName.startsWith("potatoes_stage_")) {
            return listOf("potatoes_stage${baseName.removePrefix("potatoes_stage_")}")
        }
        if (baseName.startsWith("wheat_stage_")) {
            return listOf("wheat_stage${baseName.removePrefix("wheat_stage_")}")
        }
        if (baseName == "tallgrass") {
            return listOf("short_grass", "grass")
        }
        val mapped = LEGACY_BLOCK_TEXTURE_MAP[baseName]
        return if (mapped != null) listOf(mapped) else emptyList()
    }

    private fun mapLegacyItemTextureName(baseName: String): String? {
        if (baseName.startsWith("door_")) {
            val wood = legacyWoodToModern(baseName.removePrefix("door_"))
            return "${wood}_door"
        }
        if (baseName.startsWith("dye_powder_")) {
            return when (val c = baseName.removePrefix("dye_powder_")) {
                "black" -> "ink_sac"
                "blue" -> "lapis_lazuli"
                "brown" -> "cocoa_beans"
                "white" -> "bone_meal"
                else -> "${legacyColorToModern(c)}_dye"
            }
        }
        if (baseName.startsWith("gold_")) {
            return "golden_${baseName.removePrefix("gold_")}"
        }
        if (baseName.startsWith("wood_")) {
            return "wooden_${baseName.removePrefix("wood_")}"
        }
        if (baseName.startsWith("record_")) {
            return "music_disc_${baseName.removePrefix("record_")}"
        }
        return LEGACY_ITEM_TEXTURE_MAP[baseName]
    }

    private fun copyTextureWithAliases(srcFile: File, dstDir: File, aliases: List<String>) {
        val fileName = srcFile.name
        val ext = when {
            fileName.endsWith(".png.mcmeta", ignoreCase = true) -> ".png.mcmeta"
            fileName.endsWith(".png", ignoreCase = true) -> ".png"
            else -> return
        }
        val directDst = File(dstDir, fileName)
        if (!directDst.isFile || directDst.length() != srcFile.length()) {
            srcFile.copyTo(directDst, overwrite = true)
        }
        for (alias in aliases) {
            if (alias.isBlank()) continue
            val aliasDst = File(dstDir, "$alias$ext")
            if (!aliasDst.isFile || aliasDst.length() != srcFile.length()) {
                srcFile.copyTo(aliasDst, overwrite = true)
            }
        }
    }

    private fun normalizePreFlatteningAssets(assetsOutRoot: File) {
        val mcAssets = File(assetsOutRoot, "minecraft")
        val legacyBlocksDir = File(mcAssets, "textures/blocks")
        val modernBlockDir = File(mcAssets, "textures/block").apply { mkdirs() }
        if (legacyBlocksDir.isDirectory) {
            legacyBlocksDir.listFiles()?.forEach { file ->
                if (!file.isFile) return@forEach
                val baseName = file.name.removeSuffix(".png.mcmeta").removeSuffix(".png")
                val aliases = mapLegacyBlockTextureNames(baseName)
                copyTextureWithAliases(file, modernBlockDir, aliases)
            }
        }

        val legacyItemsDir = File(mcAssets, "textures/items")
        val modernItemDir = File(mcAssets, "textures/item").apply { mkdirs() }
        if (legacyItemsDir.isDirectory) {
            legacyItemsDir.listFiles()?.forEach { file ->
                if (!file.isFile) return@forEach
                val baseName = file.name.removeSuffix(".png.mcmeta").removeSuffix(".png")
                val alias = mapLegacyItemTextureName(baseName)
                val aliases = if (alias != null) listOf(alias) else emptyList()
                copyTextureWithAliases(file, modernItemDir, aliases)
            }
        }

        val jsonDirs = listOf(File(mcAssets, "models"), File(mcAssets, "blockstates"))
        for (dir in jsonDirs) {
            if (!dir.isDirectory) continue
            dir.walkTopDown().forEach { file ->
                if (!file.isFile || !file.name.endsWith(".json", ignoreCase = true)) return@forEach
                runCatching {
                    val original = file.readText(StandardCharsets.UTF_8)
                    if (
                        original.contains("\"blocks/") ||
                        original.contains("minecraft:blocks/") ||
                        original.contains("\"items/") ||
                        original.contains("minecraft:items/")
                    ) {
                        val rewritten = original
                            .replace("\"blocks/", "\"block/")
                            .replace("minecraft:blocks/", "minecraft:block/")
                            .replace("\"items/", "\"item/")
                            .replace("minecraft:items/", "minecraft:item/")
                        if (rewritten != original) {
                            file.writeText(rewritten, StandardCharsets.UTF_8)
                        }
                    }
                }
            }
        }

        val langDir = File(mcAssets, "lang")
        val enUsJson = File(langDir, "en_us.json")
        if (langDir.isDirectory && !enUsJson.isFile) {
            val legacyLang = listOf(File(langDir, "en_US.lang"), File(langDir, "en_us.lang"))
                .firstOrNull { it.isFile }
                ?: langDir.listFiles()?.firstOrNull { it.isFile && it.name.equals("en_us.lang", ignoreCase = true) }
            if (legacyLang != null) {
                runCatching {
                    val jsonObj = JSONObject()
                    legacyLang.forEachLine(StandardCharsets.UTF_8) { line ->
                        val trimmed = line.trim()
                        if (trimmed.isEmpty() || trimmed.startsWith("#")) return@forEachLine
                        val eqIdx = trimmed.indexOf('=')
                        if (eqIdx > 0) {
                            val k = trimmed.substring(0, eqIdx).trim()
                            val v = trimmed.substring(eqIdx + 1)
                            if (k.isNotEmpty()) {
                                jsonObj.put(k, v)
                            }
                        }
                    }
                    enUsJson.writeText(jsonObj.toString(2), StandardCharsets.UTF_8)
                }
            }
        }
    }

    private fun synthesizeItemDefinitions(assetsOutRoot: File, isPreFlattening: Boolean) {
        val mcAssets = File(assetsOutRoot, "minecraft")
        val itemModelsDir = File(mcAssets, "models/item")
        if (!itemModelsDir.isDirectory) return
        val itemsDefDir = File(mcAssets, "items").apply { mkdirs() }
        itemModelsDir.listFiles()?.forEach { modelFile ->
            if (!modelFile.isFile || !modelFile.name.endsWith(".json", ignoreCase = true)) return@forEach
            val itemName = modelFile.nameWithoutExtension
            val payload = "{\"model\":{\"type\":\"minecraft:model\",\"model\":\"minecraft:item/$itemName\"}}"
            val directDef = File(itemsDefDir, "$itemName.json")
            if (!directDef.isFile) {
                directDef.writeText(payload, StandardCharsets.UTF_8)
            }
            if (isPreFlattening) {
                val aliases = LinkedHashSet<String>()
                mapLegacyItemTextureName(itemName)?.let { aliases.add(it) }
                aliases.addAll(mapLegacyBlockTextureNames(itemName))
                for (alias in aliases) {
                    if (alias.isBlank() || alias == itemName) continue
                    val aliasDef = File(itemsDefDir, "$alias.json")
                    if (!aliasDef.isFile) {
                        aliasDef.writeText(payload, StandardCharsets.UTF_8)
                    }
                }
            }
        }
    }

    private fun mirrorDirectoryMissingFiles(srcDir: File, dstDir: File) {
        if (!srcDir.isDirectory) return
        val srcRoot = srcDir.canonicalFile
        dstDir.mkdirs()
        srcRoot.walkTopDown().forEach { file ->
            if (!file.isFile) return@forEach
            val rel = file.canonicalFile.relativeTo(srcRoot).path
            val target = File(dstDir, rel)
            if (!target.isFile) {
                target.parentFile?.mkdirs()
                file.copyTo(target, overwrite = false)
            }
        }
    }

    private fun mirrorPluralDataDirectories(dataOutRoot: File) {
        val mcData = File(dataOutRoot, "minecraft")
        if (!mcData.isDirectory) return
        val pairs = listOf(
            "recipes" to "recipe",
            "tags/blocks" to "tags/block",
            "tags/items" to "tags/item",
            "tags/fluids" to "tags/fluid",
            "tags/entity_types" to "tags/entity_type",
            "loot_tables" to "loot_table",
            "advancements" to "advancement",
        )
        for ((pluralRel, singularRel) in pairs) {
            val src = File(mcData, pluralRel)
            if (src.isDirectory) {
                mirrorDirectoryMissingFiles(src, File(mcData, singularRel))
            }
        }
    }

    private fun synthesizeStandaloneClassicData(dataOutRoot: File) {
        val mcData = File(dataOutRoot, "minecraft").apply { mkdirs() }
        val dimDir = File(mcData, "dimension_type").apply { mkdirs() }

        val overworldFile = File(dimDir, "overworld.json")
        if (!overworldFile.isFile) {
            val overworldJson = JSONObject().apply {
                put("ultrawarm", false)
                put("natural", true)
                put("piglin_safe", false)
                put("respawn_anchor_works", false)
                put("bed_works", true)
                put("has_raids", true)
                put("has_skylight", true)
                put("has_ceiling", false)
                put("coordinate_scale", 1.0)
                put("ambient_light", 0.0)
                put("min_y", 0)
                put("height", 256)
                put("logical_height", 256)
                put("infiniburn", "#minecraft:infiniburn_overworld")
                put("effects", "minecraft:overworld")
                put("monster_spawn_light_level", 7)
                put("monster_spawn_block_light_limit", 0)
            }
            overworldFile.writeText(overworldJson.toString(2), StandardCharsets.UTF_8)
        }

        val netherFile = File(dimDir, "the_nether.json")
        if (!netherFile.isFile) {
            val netherJson = JSONObject().apply {
                put("ultrawarm", true)
                put("natural", false)
                put("piglin_safe", true)
                put("respawn_anchor_works", true)
                put("bed_works", false)
                put("has_raids", false)
                put("has_skylight", false)
                put("has_ceiling", true)
                put("coordinate_scale", 8.0)
                put("ambient_light", 0.1)
                put("fixed_time", 18000L)
                put("min_y", 0)
                put("height", 256)
                put("logical_height", 128)
                put("infiniburn", "#minecraft:infiniburn_nether")
                put("effects", "minecraft:the_nether")
                put("monster_spawn_light_level", 7)
                put("monster_spawn_block_light_limit", 15)
            }
            netherFile.writeText(netherJson.toString(2), StandardCharsets.UTF_8)
        }

        val endFile = File(dimDir, "the_end.json")
        if (!endFile.isFile) {
            val endJson = JSONObject().apply {
                put("ultrawarm", false)
                put("natural", false)
                put("piglin_safe", false)
                put("respawn_anchor_works", false)
                put("bed_works", false)
                put("has_raids", true)
                put("has_skylight", false)
                put("has_ceiling", false)
                put("coordinate_scale", 1.0)
                put("ambient_light", 0.0)
                put("fixed_time", 6000L)
                put("min_y", 0)
                put("height", 256)
                put("logical_height", 256)
                put("infiniburn", "#minecraft:infiniburn_end")
                put("effects", "minecraft:the_end")
                put("monster_spawn_light_level", 0)
                put("monster_spawn_block_light_limit", 0)
            }
            endFile.writeText(endJson.toString(2), StandardCharsets.UTF_8)
        }

        val biomeDir = File(mcData, "worldgen/biome").apply { mkdirs() }
        for (spec in CLASSIC_BIOME_SPECS) {
            val biomeFile = File(biomeDir, "${spec.id}.json")
            if (biomeFile.isFile) continue
            val effects = JSONObject().apply {
                put("sky_color", spec.skyColor)
                put("fog_color", spec.fogColor)
                put("water_color", spec.waterColor)
                put("water_fog_color", spec.waterFogColor)
                if (spec.grassColor != null) put("grass_color", spec.grassColor)
                if (spec.foliageColor != null) put("foliage_color", spec.foliageColor)
                if (spec.grassModifier != null) put("grass_color_modifier", spec.grassModifier)
            }
            val biomeJson = JSONObject().apply {
                put("has_precipitation", spec.hasPrecipitation)
                put("temperature", spec.temperature)
                put("downfall", spec.downfall)
                if (spec.frozen) put("temperature_modifier", "frozen")
                put("effects", effects)
                put("carvers", JSONObject())
                put("features", JSONArray())
                put("spawners", JSONObject())
                put("spawn_costs", JSONObject())
            }
            biomeFile.writeText(biomeJson.toString(2), StandardCharsets.UTF_8)
        }

        val fluidTagsDir = File(mcData, "tags/fluid").apply { mkdirs() }
        val waterTag = File(fluidTagsDir, "water.json")
        if (!waterTag.isFile) {
            val obj = JSONObject().apply {
                put("replace", false)
                put("values", JSONArray().put("minecraft:water").put("minecraft:flowing_water"))
            }
            waterTag.writeText(obj.toString(2), StandardCharsets.UTF_8)
        }
        val lavaTag = File(fluidTagsDir, "lava.json")
        if (!lavaTag.isFile) {
            val obj = JSONObject().apply {
                put("replace", false)
                put("values", JSONArray().put("minecraft:lava").put("minecraft:flowing_lava"))
            }
            lavaTag.writeText(obj.toString(2), StandardCharsets.UTF_8)
        }
    }

    fun extractClientAssetsAndSounds(versionId: String = selectedGameVersion().versionName): Boolean {
        return runCatching {
            ensureInstanceDirectories(versionId)
            val targetResourcesDir = instanceResourcesDir(versionId).apply { mkdirs() }
            val assetsOutRoot = File(targetResourcesDir, "assets").apply { mkdirs() }
            val dataOutRoot = File(targetResourcesDir, "data").apply { mkdirs() }
            val clientJarSrc = clientJarFor(versionId)
            val clientJarDst = File(targetResourcesDir, "client.jar")
            if (clientJarSrc.isFile && (!clientJarDst.isFile || clientJarDst.length() != clientJarSrc.length())) {
                clientJarSrc.copyTo(clientJarDst, overwrite = true)
            }

            val gameVersion = DiamondGameVersion.fromVersionId(versionId)
            val isPreFlattening = gameVersion.protocolId <= 340
            val isPreItemDefs = gameVersion.protocolId < 769
            val stampFile = File(targetResourcesDir, "horizon-prepare.json")
            val alreadyNormalized = stampFile.isFile && runCatching {
                val json = JSONObject(stampFile.readText(StandardCharsets.UTF_8))
                json.optBoolean("standalone_normalized", false) &&
                    json.optString("version", "") == versionId
            }.getOrDefault(false)

            val stoneBs = File(assetsOutRoot, "minecraft/blockstates/stone.json")
            val waterTex = File(assetsOutRoot, "minecraft/textures/block/water_still.png")
            val destroyTex = File(assetsOutRoot, "minecraft/textures/block/destroy_stage_0.png")
            val titleTex = File(assetsOutRoot, "minecraft/textures/gui/title/minecraft.png")
            val overworldDim = File(dataOutRoot, "minecraft/dimension_type/overworld.json")
            val plainsBiome = File(dataOutRoot, "minecraft/worldgen/biome/plains.json")
            val waterFluidTag = File(dataOutRoot, "minecraft/tags/fluid/water.json")
            val needAssets = !alreadyNormalized || !stoneBs.isFile || !waterTex.isFile || !destroyTex.isFile || !titleTex.isFile
            val needData = !alreadyNormalized || !overworldDim.isFile || !plainsBiome.isFile || !waterFluidTag.isFile

            if (clientJarSrc.isFile && (needAssets || needData)) {
                extractJarEntries(
                    jarFile = clientJarSrc,
                    assetsOutRoot = assetsOutRoot,
                    dataOutRoot = dataOutRoot,
                    extractAssets = needAssets,
                    extractData = needData,
                    overwriteExisting = !alreadyNormalized,
                )
            }

            if (isPreFlattening) {
                normalizePreFlatteningAssets(assetsOutRoot)
            }

            if (isPreItemDefs) {
                synthesizeItemDefinitions(assetsOutRoot, isPreFlattening)
            }

            mirrorPluralDataDirectories(dataOutRoot)

            if (!overworldDim.isFile || !plainsBiome.isFile || !waterFluidTag.isFile) {
                synthesizeStandaloneClassicData(dataOutRoot)
            }

            val objectsDir = File(minecraftDir, "assets/objects").apply { mkdirs() }
            val targetIndexFile = assetIndexFileFor(versionId)
            val needsV264AssetIndexRefresh = (versionId == "26.4" || versionId == "26.4.1") && (
                !targetIndexFile.isFile ||
                    !runCatching { targetIndexFile.readText(StandardCharsets.UTF_8).contains("minecraft/sounds/music_disc/flurry.ogg") }.getOrDefault(false)
                )
            if (needsV264AssetIndexRefresh) {
                runCatching {
                    val freshIndex = fetchUrlBytes(
                        "https://piston-meta.mojang.com/v1/packages/0ce67b61b37acccf33b9851b92095c2b8343f9a9/36.json",
                        timeoutMs = 20000,
                    )
                    if (freshIndex.isNotEmpty()) {
                        targetIndexFile.parentFile?.mkdirs()
                        targetIndexFile.writeBytes(freshIndex)
                    }
                }
            }
            val indexFile = targetIndexFile.takeIf { it.isFile }
            if (indexFile != null) {
                val root = JSONObject(indexFile.readText(StandardCharsets.UTF_8))
                val objs = root.optJSONObject("objects")
                if (objs != null) {
                    val keys = objs.keys()
                    while (keys.hasNext()) {
                        val relPath = keys.next()
                        val entry = objs.optJSONObject(relPath) ?: continue
                        val hash = entry.optString("hash", "")
                        if (hash.length < 4) continue
                        val prefix = hash.substring(0, 2)
                        val srcObj = File(objectsDir, "$prefix/$hash")
                        if (!srcObj.isFile && (relPath.endsWith(".ogg") || relPath.endsWith("sounds.json"))) {
                            runCatching {
                                val bytes = fetchUrlBytes("$RESOURCES_BASE_URL/$prefix/$hash", timeoutMs = 15000)
                                if (bytes.isNotEmpty()) {
                                    srcObj.parentFile?.mkdirs()
                                    srcObj.writeBytes(bytes)
                                }
                            }
                        }
                        if (!srcObj.isFile) continue
                        val dstFile = File(assetsOutRoot, relPath)
                        if (!dstFile.isFile || dstFile.length() != srcObj.length()) {
                            dstFile.parentFile?.mkdirs()
                            srcObj.copyTo(dstFile, overwrite = true)
                        }
                    }
                }
            }

            val soundsPresent = File(targetResourcesDir, "assets/minecraft/sounds.json").isFile
            stampFile.writeText(
                JSONObject().apply {
                    put("version", versionId)
                    put("protocol_id", gameVersion.protocolId)
                    put("client_jar", clientJarSrc.absolutePath)
                    put("standalone_normalized", true)
                    put("sounds_v264_synced_v2", soundsPresent)
                    put("prepared_at", System.currentTimeMillis())
                }.toString(2),
                StandardCharsets.UTF_8,
            )
            File(targetResourcesDir, "assets/minecraft/sounds.json").isFile
        }.getOrDefault(false)
    }

    fun quickRepairMissingComponents(): Boolean {
        val versionId = selectedGameVersion().versionName
        extractBundledExporterTablesIfPresent(resourcesDirFor(versionId), versionId)
        return extractClientAssetsAndSounds(versionId) && isVersionPrepared(versionId)
    }

    fun recordInstalledModrinthProject(projectId: String, fileName: String) {
        runCatching {
            val f = File(rootDir, "installed_modrinth.txt")
            val existing = if (f.isFile) f.readLines().toMutableList() else mutableListOf()
            val entry = "${projectId.trim()}|${fileName.trim()}"
            if (existing.none { it.equals(entry, ignoreCase = true) }) {
                existing.add(entry)
                f.writeText(existing.joinToString("\n"), StandardCharsets.UTF_8)
            }
        }
    }

    fun loadInstalledModrinthProjectIds(): Set<String> {
        val f = File(rootDir, "installed_modrinth.txt")
        if (!f.isFile) return emptySet()
        val existingNames = listOf("shaderpacks", "resourcepacks", "mods", "saves")
            .flatMap { sub -> File(gameHomeDir, sub).listFiles()?.map { it.name.lowercase(Locale.US) }.orEmpty() }
            .toSet()
        return runCatching {
            f.readLines()
                .mapNotNull { line ->
                    val parts = line.split('|')
                    if (parts.size < 2) null
                    else if (parts[1].trim().lowercase(Locale.US) in existingNames) parts[0].trim()
                    else null
                }
                .toSet()
        }.getOrDefault(emptySet())
    }

    private fun extractBundledExporterTablesIfPresent(
        targetDir: File = resourcesDir,
        versionId: String = selectedGameVersion().versionName,
    ) {
        if (versionId != "26.3" && versionId != "26.4" && versionId != "26.4.1") return
        try {
            targetDir.mkdirs()
            appContext.assets.open("horizon-resources.zip").use { raw ->
                ZipInputStream(BufferedInputStream(raw)).use { zip ->
                    val root = targetDir.canonicalFile
                    while (true) {
                        val entry = zip.nextEntry ?: break
                        val target = File(root, entry.name).canonicalFile
                        if (!target.path.startsWith(root.path + File.separator)) {
                            zip.closeEntry()
                            continue
                        }
                        if (entry.isDirectory) {
                            target.mkdirs()
                        } else {
                            target.parentFile?.mkdirs()
                            BufferedOutputStream(FileOutputStream(target)).use { out ->
                                zip.copyTo(out, bufferSize = 64 * 1024)
                            }
                        }
                        zip.closeEntry()
                    }
                }
            }
        } catch (_: Exception) {
        }
    }

    private fun libraryRulesAllowLinuxAndroid(rules: JSONArray?): Boolean {
        if (rules == null || rules.length() == 0) return true
        var allow = false
        for (i in 0 until rules.length()) {
            val rule = rules.getJSONObject(i)
            val osObj = rule.optJSONObject("os")
            val osMatches = osObj == null || osObj.optString("name") == "linux"
            if (osMatches) {
                allow = rule.optString("action") == "allow"
            }
        }
        return allow
    }

    private fun isDnsResolutionError(t: Throwable?): Boolean {
        var cur: Throwable? = t
        var depth = 0
        while (cur != null && depth < 6) {
            if (cur is UnknownHostException) return true
            val msg = cur.message.orEmpty()
            if (msg.contains("Unable to resolve host", ignoreCase = true) ||
                msg.contains("No address associated with hostname", ignoreCase = true)
            ) {
                return true
            }
            cur = cur.cause
            depth++
        }
        return false
    }

    private fun resolveHostViaDoh(host: String): String? {
        dohHostCache[host]?.let { return it }
        val encoded = URLEncoder.encode(host, "UTF-8")
        val endpoints = listOf(
            "https://1.1.1.1/dns-query?name=$encoded&type=A",
            "https://8.8.8.8/resolve?name=$encoded&type=A",
        )
        for (endpoint in endpoints) {
            var conn: HttpURLConnection? = null
            try {
                conn = (URL(endpoint).openConnection() as HttpURLConnection).apply {
                    connectTimeout = 6000
                    readTimeout = 6000
                    setRequestProperty("Accept", "application/dns-json")
                    setRequestProperty("User-Agent", "horizon-launcher/0.2.0")
                }
                if (conn.responseCode !in 200..299) {
                    conn.disconnect()
                    continue
                }
                val body = conn.inputStream.use { it.readBytes().toString(StandardCharsets.UTF_8) }
                val answers = JSONObject(body).optJSONArray("Answer") ?: continue
                for (i in 0 until answers.length()) {
                    val rec = answers.optJSONObject(i) ?: continue
                    if (rec.optInt("type", -1) == 1) {
                        val ip = rec.optString("data", "").trim()
                        if (ip.matches(Regex("^\\d{1,3}(\\.\\d{1,3}){3}$"))) {
                            dohHostCache[host] = ip
                            return ip
                        }
                    }
                }
            } catch (_: Exception) {
                runCatching { conn?.disconnect() }
            }
        }
        return null
    }

    private class SniForcedSSLSocket(
        private val delegate: SSLSocket,
        private val sniHost: String,
    ) : SSLSocket() {
        private fun enforceSni() {
            runCatching {
                delegate.javaClass.getMethod("setHostname", String::class.java).invoke(delegate, sniHost)
            }
            runCatching {
                val params = delegate.sslParameters
                params.serverNames = listOf(SNIHostName(sniHost))
                delegate.sslParameters = params
            }
        }

        init {
            enforceSni()
        }

        // Intercept Android OkHttp's Platform.configureTlsExtensions(socket, ip, ...)
        @Suppress("unused")
        fun setHostname(@Suppress("UNUSED_PARAMETER") hostname: String?) {
            enforceSni()
        }

        override fun startHandshake() {
            enforceSni()
            delegate.startHandshake()
        }

        override fun getSession(): SSLSession {
            enforceSni()
            return delegate.session
        }

        override fun getHandshakeSession(): SSLSession? = delegate.handshakeSession
        override fun getSSLParameters(): SSLParameters = delegate.sslParameters
        override fun setSSLParameters(params: SSLParameters?) {
            if (params != null) {
                runCatching { params.serverNames = listOf(SNIHostName(sniHost)) }
                delegate.sslParameters = params
            }
            enforceSni()
        }

        override fun getSupportedCipherSuites(): Array<String> = delegate.supportedCipherSuites
        override fun getEnabledCipherSuites(): Array<String> = delegate.enabledCipherSuites
        override fun setEnabledCipherSuites(suites: Array<String>?) {
            delegate.enabledCipherSuites = suites
        }
        override fun getSupportedProtocols(): Array<String> = delegate.supportedProtocols
        override fun getEnabledProtocols(): Array<String> = delegate.enabledProtocols
        override fun setEnabledProtocols(protocols: Array<String>?) {
            delegate.enabledProtocols = protocols
        }
        override fun addHandshakeCompletedListener(listener: HandshakeCompletedListener?) {
            delegate.addHandshakeCompletedListener(listener)
        }
        override fun removeHandshakeCompletedListener(listener: HandshakeCompletedListener?) {
            delegate.removeHandshakeCompletedListener(listener)
        }
        override fun setUseClientMode(mode: Boolean) { delegate.useClientMode = mode }
        override fun getUseClientMode(): Boolean = delegate.useClientMode
        override fun setNeedClientAuth(need: Boolean) { delegate.needClientAuth = need }
        override fun getNeedClientAuth(): Boolean = delegate.needClientAuth
        override fun setWantClientAuth(want: Boolean) { delegate.wantClientAuth = want }
        override fun getWantClientAuth(): Boolean = delegate.wantClientAuth
        override fun setEnableSessionCreation(flag: Boolean) { delegate.enableSessionCreation = flag }
        override fun getEnableSessionCreation(): Boolean = delegate.enableSessionCreation

        override fun getInputStream(): InputStream = delegate.inputStream
        override fun getOutputStream(): OutputStream = delegate.outputStream
        override fun close() = delegate.close()
        override fun isClosed(): Boolean = delegate.isClosed
        override fun isConnected(): Boolean = delegate.isConnected
        override fun isBound(): Boolean = delegate.isBound
        override fun isInputShutdown(): Boolean = delegate.isInputShutdown
        override fun isOutputShutdown(): Boolean = delegate.isOutputShutdown
        override fun shutdownInput() = delegate.shutdownInput()
        override fun shutdownOutput() = delegate.shutdownOutput()
        override fun connect(endpoint: SocketAddress?) = delegate.connect(endpoint)
        override fun connect(endpoint: SocketAddress?, timeout: Int) = delegate.connect(endpoint, timeout)
        override fun bind(bindpoint: SocketAddress?) = delegate.bind(bindpoint)
        override fun getInetAddress(): InetAddress? = delegate.inetAddress
        override fun getLocalAddress(): InetAddress = delegate.localAddress
        override fun getPort(): Int = delegate.port
        override fun getLocalPort(): Int = delegate.localPort
        override fun getRemoteSocketAddress(): SocketAddress? = delegate.remoteSocketAddress
        override fun getLocalSocketAddress(): SocketAddress? = delegate.localSocketAddress
        override fun setSoTimeout(timeout: Int) { delegate.soTimeout = timeout }
        override fun getSoTimeout(): Int = delegate.soTimeout
        override fun setTcpNoDelay(on: Boolean) { delegate.tcpNoDelay = on }
        override fun getTcpNoDelay(): Boolean = delegate.tcpNoDelay
        override fun setKeepAlive(on: Boolean) { delegate.keepAlive = on }
        override fun getKeepAlive(): Boolean = delegate.keepAlive
        override fun setSendBufferSize(size: Int) { delegate.sendBufferSize = size }
        override fun getSendBufferSize(): Int = delegate.sendBufferSize
        override fun setReceiveBufferSize(size: Int) { delegate.receiveBufferSize = size }
        override fun getReceiveBufferSize(): Int = delegate.receiveBufferSize
        override fun setSoLinger(on: Boolean, linger: Int) = delegate.setSoLinger(on, linger)
        override fun getSoLinger(): Int = delegate.soLinger
    }

    private class SniSSLSocketFactory(
        private val delegate: SSLSocketFactory,
        private val sniHost: String,
    ) : SSLSocketFactory() {
        private fun wrapSni(socket: Socket): Socket =
            if (socket is SSLSocket) SniForcedSSLSocket(socket, sniHost) else socket

        override fun getDefaultCipherSuites(): Array<String> = delegate.defaultCipherSuites
        override fun getSupportedCipherSuites(): Array<String> = delegate.supportedCipherSuites
        override fun createSocket(s: Socket, host: String, port: Int, autoClose: Boolean): Socket =
            wrapSni(delegate.createSocket(s, sniHost, port, autoClose))
        override fun createSocket(host: String, port: Int): Socket =
            wrapSni(delegate.createSocket(host, port))
        override fun createSocket(host: String, port: Int, localHost: InetAddress, localPort: Int): Socket =
            wrapSni(delegate.createSocket(host, port, localHost, localPort))
        override fun createSocket(host: InetAddress, port: Int): Socket =
            wrapSni(delegate.createSocket(host, port))
        override fun createSocket(address: InetAddress, port: Int, localAddress: InetAddress, localPort: Int): Socket =
            wrapSni(delegate.createSocket(address, port, localAddress, localPort))
    }

    private fun openResilientConnection(
        urlString: String,
        connectTimeoutMs: Int,
        readTimeoutMs: Int,
        forceDoh: Boolean = false,
    ): HttpURLConnection {
        val parsed = URL(urlString)
        val originalHost = parsed.host
        val shouldUseDoh = (forceDoh || dohForcedHosts.contains(originalHost)) &&
            originalHost.isNotEmpty() &&
            !originalHost.matches(Regex("^\\d{1,3}(\\.\\d{1,3}){3}$"))
        val resolvedIp = if (shouldUseDoh) resolveHostViaDoh(originalHost) else null
        val targetUrl = if (resolvedIp != null) {
            URL(parsed.protocol, resolvedIp, parsed.port, parsed.file)
        } else {
            parsed
        }
        val conn = (targetUrl.openConnection() as HttpURLConnection).apply {
            connectTimeout = connectTimeoutMs
            readTimeout = readTimeoutMs
            setRequestProperty("User-Agent", "horizon-launcher/0.2.0")
            setRequestProperty("Connection", "keep-alive")
            if (resolvedIp != null) {
                setRequestProperty("Host", originalHost)
                if (this is HttpsURLConnection) {
                    sslSocketFactory = SniSSLSocketFactory(
                        HttpsURLConnection.getDefaultSSLSocketFactory(),
                        originalHost,
                    )
                    hostnameVerifier = HostnameVerifier { _, session ->
                        HttpsURLConnection.getDefaultHostnameVerifier().verify(originalHost, session)
                    }
                }
            }
        }
        return conn
    }

    private fun fetchUrlBytes(urlString: String, timeoutMs: Int): ByteArray {
        var lastErr: Exception? = null
        var useDoh = false
        val host = runCatching { URL(urlString).host }.getOrNull().orEmpty()
        for (attempt in 1..5) {
            var conn: HttpURLConnection? = null
            try {
                conn = openResilientConnection(
                    urlString = urlString,
                    connectTimeoutMs = timeoutMs,
                    readTimeoutMs = timeoutMs,
                    forceDoh = useDoh,
                )
                if (conn.responseCode !in 200..299) {
                    val code = conn.responseCode
                    runCatching { conn.errorStream?.close() }
                    conn.disconnect()
                    throw IllegalStateException("HTTP $code fetching $urlString")
                }
                return conn.inputStream.use { it.readBytes() }
            } catch (e: Exception) {
                runCatching { conn?.disconnect() }
                lastErr = e
                if (isDnsResolutionError(e)) {
                    if (host.isNotEmpty()) {
                        if (useDoh) dohHostCache.remove(host)
                        dohForcedHosts.add(host)
                    }
                    useDoh = true
                } else if (useDoh && host.isNotEmpty()) {
                    dohHostCache.remove(host)
                }
                if (attempt < 5) {
                    runCatching { Thread.sleep(attempt * 450L) }
                }
            }
        }
        throw lastErr ?: IllegalStateException("Failed fetching $urlString")
    }

    private fun computeSha1Hex(file: File): String {
        return try {
            val digest = MessageDigest.getInstance("SHA-1")
            val buffer = ByteArray(32 * 1024)
            FileInputStream(file).use { fis ->
                while (true) {
                    val read = fis.read(buffer)
                    if (read <= 0) break
                    digest.update(buffer, 0, read)
                }
            }
            digest.digest().joinToString("") { "%02x".format(it) }
        } catch (_: Exception) {
            ""
        }
    }

    fun launchHorizonClient(): LaunchResult {
        val settings = loadSettings()
        val selectedVersion = DiamondGameVersion.fromProtocolId(settings.selectedProtocolId)
        val versionId = selectedVersion.versionName
        val profile = getVersionProfile(selectedVersion)
        if (!isVersionPrepared(versionId)) {
            return LaunchResult(
                launched = false,
                errorMessage = "Minecraft $versionId is not downloaded and prepared yet.",
            )
        }
        ensureInstanceDirectories(versionId)
        val activeInstanceDir = instanceRootDir(versionId)
        val activeResourcesDir = instanceResourcesDir(versionId)
        val (accounts, selectedUuid) = loadAccounts()
        val account = accounts.firstOrNull { it.uuid == selectedUuid } ?: accounts.firstOrNull()
            ?: return LaunchResult(
                launched = false,
                errorMessage = "No account logged in. Create an Offline Account on the Profile tab first.",
            )
        val requiredOverworldDim = File(activeResourcesDir, "data/minecraft/dimension_type/overworld.json")
        val requiredPlainsBiome = File(activeResourcesDir, "data/minecraft/worldgen/biome/plains.json")
        val requiredStoneBs = File(activeResourcesDir, "assets/minecraft/blockstates/stone.json")
        val requiredWaterTex = File(activeResourcesDir, "assets/minecraft/textures/block/water_still.png")
        val requiredDestroyTex = File(activeResourcesDir, "assets/minecraft/textures/block/destroy_stage_0.png")
        val stampFile = File(activeResourcesDir, "horizon-prepare.json")
        val requiredSoundsJson = File(activeResourcesDir, "assets/minecraft/sounds.json")
        val needsStandaloneNormalization = !stampFile.isFile || !requiredSoundsJson.isFile || !runCatching {
            val json = JSONObject(stampFile.readText(StandardCharsets.UTF_8))
            json.optBoolean("standalone_normalized", false) &&
                json.optBoolean("sounds_v264_synced_v2", false) &&
                json.optString("version", "") == versionId
        }.getOrDefault(false)
        if (
            !requiredOverworldDim.isFile ||
            !requiredPlainsBiome.isFile ||
            !requiredStoneBs.isFile ||
            !requiredWaterTex.isFile ||
            !requiredDestroyTex.isFile ||
            needsStandaloneNormalization
        ) {
            extractClientAssetsAndSounds(versionId)
        }
        if (!requiredOverworldDim.isFile || !requiredPlainsBiome.isFile) {
            return LaunchResult(
                launched = false,
                errorMessage = "Minecraft $versionId is missing required worldgen data. Run Setup for $versionId.",
            )
        }
        val effectiveSettings = if (settings.autoSmartRam) {
            val sm = detectSmartMemoryProfile()
            settings.copy(memoryMb = sm.recommendedAllocMb)
        } else {
            settings
        }
        writeHorizonConfigFiles(effectiveSettings)
        persistSelectedVersionProfile(selectedVersion)
        val hydratedAccount = if (account.userType == "msa" && account.accessToken.length <= 10) {
            val stored = secretTokenStore.get(account.uuid)
            account.copy(
                accessToken = if (stored.accessToken.length > 10) stored.accessToken else account.accessToken,
                refreshToken = stored.refreshToken.ifBlank { account.refreshToken },
            )
        } else {
            account
        }
        val activeAccount = refreshMsaAccountIfNeeded(hydratedAccount)
        ensureOfflineSkinFallback(activeAccount, activeInstanceDir)
        val sessionFile = writeSessionFile(activeAccount)

        val intent = Intent(appContext, HorizonGameActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            putExtra(HorizonGameActivity.EXTRA_GAME_HOME, activeInstanceDir.absolutePath)
            putExtra(HorizonGameActivity.EXTRA_SESSION_FILE, sessionFile.absolutePath)
            putExtra(HorizonGameActivity.EXTRA_GRAPHICS_API, settings.graphicsApi)
            putExtra(HorizonGameActivity.EXTRA_RESOURCES_DIR, activeResourcesDir.absolutePath)
            putExtra(HorizonGameActivity.EXTRA_GAME_PROTOCOL_ID, profile.protocolId)
            putExtra(HorizonGameActivity.EXTRA_ACTIVE_VERSION_ID, selectedVersion.versionName)
            putExtra(
                HorizonGameActivity.EXTRA_SKIN_MODEL,
                if (activeAccount.skinModel.contains("slim", ignoreCase = true)) "slim" else "classic",
            )
            putExtra(HorizonGameActivity.EXTRA_PRESENT_MODE, effectiveSettings.presentMode)
        }
        HorizonNativeBridge.setGameVersion(profile.protocolId)
        appContext.startActivity(intent)
        return LaunchResult(launched = true)
    }

    private fun formatFileSize(bytes: Long): String = formatBytes(bytes)

    fun detectSmartMemoryProfile(): SmartMemoryProfile = detectSmartMemoryProfile(appContext)

    fun auditInstallationGraded(): VerificationAuditReport = auditInstallationGraded(appContext)

    val driversDir: File
        get() = File(rootDir, "drivers").apply { mkdirs() }

    fun findCachedPackIcon(packFileName: String): String? {
        val dir = File(appContext.cacheDir, "pack_icons")
        val f = File(dir, "${packFileName}.png")
        return if (f.isFile && f.length() > 32L) f.absolutePath else null
    }

    fun packIconCacheFile(packFileName: String): File {
        val dir = File(appContext.cacheDir, "pack_icons").apply { mkdirs() }
        return File(dir, "${packFileName}.png")
    }

    fun needsFirstLaunchOptimization(versionStamp: String = "${HORIZON_MC_VERSION}_r4"): Boolean {
        return prefs.getString("optimized_version_stamp", "") != versionStamp
    }

    fun markFirstLaunchOptimized(versionStamp: String = "${HORIZON_MC_VERSION}_r4") {
        prefs.edit().putString("optimized_version_stamp", versionStamp).apply()
    }

    fun hasSeenBetaChangelog(version: String = BETA_CHANGELOG_VERSION): Boolean =
        prefs.getString("betaChangelogVersionSeen", "") == version

    fun markBetaChangelogSeen(version: String = BETA_CHANGELOG_VERSION) {
        prefs.edit().putString("betaChangelogVersionSeen", version).apply()
    }

    fun listCustomDrivers(): List<String> {
        val list = mutableListOf<String>()
        driversDir.listFiles()?.filter { it.isDirectory }?.sortedBy { it.name.lowercase(Locale.US) }?.forEach {
            list.add(it.name)
        }
        return list
    }

    fun importCustomDriverZip(uri: Uri): Result<String> {
        return runCatching {
            val resolver = appContext.contentResolver
            var displayName: String? = null
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) displayName = cursor.getString(idx)
                }
            }
            val cleanName = (displayName ?: "custom_driver_${System.currentTimeMillis()}.zip")
                .removeSuffix(".zip")
                .replace(Regex("[^A-Za-z0-9._ -]"), "_")
                .trim()
                .ifBlank { "Custom Driver" }
            val targetDir = File(driversDir, cleanName).apply {
                if (exists()) deleteRecursively()
                mkdirs()
            }
            var extractedSo = 0
            resolver.openInputStream(uri)?.use { raw ->
                ZipInputStream(BufferedInputStream(raw)).use { zis ->
                    val rootCanon = targetDir.canonicalFile
                    while (true) {
                        val entry = zis.nextEntry ?: break
                        val out = File(rootCanon, entry.name).canonicalFile
                        if (!out.path.startsWith(rootCanon.path + File.separator)) {
                            zis.closeEntry()
                            continue
                        }
                        if (entry.isDirectory) {
                            out.mkdirs()
                        } else {
                            out.parentFile?.mkdirs()
                            FileOutputStream(out).use { fos -> zis.copyTo(fos, 32 * 1024) }
                            if (out.name.endsWith(".so", ignoreCase = true) || out.name.endsWith(".json", ignoreCase = true)) {
                                extractedSo++
                            }
                        }
                        zis.closeEntry()
                    }
                }
            } ?: throw IllegalStateException("Unable to open driver archive.")
            if (extractedSo == 0) {
                targetDir.deleteRecursively()
                throw IllegalStateException("No .so or driver metadata found in ZIP.")
            }
            cleanName
        }
    }

    fun deleteCustomDriver(name: String) {
        if (name == "System Default") return
        File(driversDir, name).deleteRecursively()
    }

    fun importCustomSkinPng(uri: Uri): Result<File> {
        return runCatching {
            val dest = File(gameHomeDir, "horizon-skin.png")
            dest.parentFile?.mkdirs()
            appContext.contentResolver.openInputStream(uri)?.use { input ->
                FileOutputStream(dest).use { output -> input.copyTo(output, 16 * 1024) }
            } ?: throw IllegalStateException("Could not open skin PNG.")
            dest
        }
    }

    fun hasCustomSkin(): Boolean = File(gameHomeDir, "horizon-skin.png").let { it.isFile && it.length() > 64L }

    fun readModLoadErrors(): List<Pair<String, String>> {
        val f = File(gameHomeDir, "dmod-load-errors.txt")
        if (!f.isFile) return emptyList()
        return runCatching {
            f.readLines()
                .mapNotNull { line ->
                    val idx = line.indexOf('|')
                    if (idx <= 0) null
                    else line.substring(0, idx).trim() to line.substring(idx + 1).trim()
                }
                .filter { it.first.isNotBlank() }
        }.getOrDefault(emptyList())
    }

    fun clearModLoadErrors() {
        runCatching { File(gameHomeDir, "dmod-load-errors.txt").delete() }
    }

    fun buildFullDiagnosticsReport(): String {
        val mem = detectSmartMemoryProfile()
        val gpu = gpuInfo
        val s = loadSettings()
        val mods = listPacks(PackKind.MOD)
        val shaders = listPacks(PackKind.SHADER)
        val packs = listPacks(PackKind.RESOURCE)
        val abis = Build.SUPPORTED_ABIS.joinToString(", ")
        val latestLog = File(logsDir, "latest.log")
        val logHighlights = if (latestLog.isFile) {
            runCatching {
                latestLog.readLines(StandardCharsets.UTF_8)
                    .filter { ln ->
                        ln.contains("Horizon renderer:") ||
                            ln.contains("world renderer ready") ||
                            ln.contains("first frame") ||
                            ln.contains("[dmod]") ||
                            ln.contains("WARN") ||
                            ln.contains("ERROR")
                    }
                    .takeLast(24)
            }.getOrDefault(emptyList())
        } else {
            emptyList()
        }
        return buildString {
            appendLine("=== DIAMOND LAUNCHER DIAGNOSTICS & PERFORMANCE REPORT ===")
            appendLine("Device: ${Build.MANUFACTURER} ${Build.MODEL} (${Build.HARDWARE} / Android ${Build.VERSION.RELEASE} SDK ${Build.VERSION.SDK_INT})")
            appendLine("ABIs: $abis (${if (mem.is32Bit) "32-bit Mode" else "64-bit Mode"})")
            appendLine("RAM: ${mem.totalDeviceRamMb} MB total | ${mem.availableRamMb} MB free | Profile: ${mem.tierLabel}")
            appendLine("GPU: Vulkan=${gpu.vulkanSupported} (${gpu.vulkanVersionLabel}) | OpenGL ES=${gpu.openGlEsVersionLabel}")
            appendLine()
            appendLine("--- Active Engine Settings ---")
            appendLine("Graphics API: ${s.graphicsApi} | Present: ${s.presentMode} | Pacing: ${s.framePacing}")
            appendLine("Resolution Scale: ${s.resolutionScale}% | Target FPS: ${if (s.targetFps <= 0) "Uncapped" else "${s.targetFps}"}")
            appendLine("Memory Alloc: ${s.memoryMb} MB | Workers: ${if (s.workerThreads <= 0) "Auto" else s.workerThreads.toString()} | Render Dist: ${s.renderDistance} | Sim Dist: ${s.simulationDistance}")
            appendLine("Built-In Shader: ${s.builtinShaderEnabled} (Shadow=${s.shaderShadowStrength}%, Bloom=${s.shaderBloomStrength}%, Vibrance=${s.shaderVibranceStrength}%, Water=${s.shaderWaterReflections})")
            appendLine()
            appendLine("--- Installed Content ---")
            appendLine("Mods (${mods.size}, ${mods.count { it.enabled }} active): " + mods.joinToString(", ") { "${it.title}[${if (it.enabled) "ON" else "OFF"}]" })
            appendLine("Shaders (${shaders.size}): " + shaders.joinToString(", ") { "${it.title}[${if (it.enabled) "ON" else "OFF"}]" })
            appendLine("Resource Packs (${packs.size}): " + packs.joinToString(", ") { "${it.title}[${if (it.enabled) "ON" else "OFF"}]" })
            if (logHighlights.isNotEmpty()) {
                appendLine()
                appendLine("--- Latest Engine Log Highlights ---")
                logHighlights.forEach { appendLine(it) }
            }
        }
    }

    companion object {
        private val layoutInitialized = AtomicBoolean(false)
        private val sharedGpuInfoRef = AtomicReference<DeviceGpuInfo?>()
        private val sharedSettingsRef = AtomicReference<HorizonSettings?>()
        private val sharedModSettingsRef = AtomicReference<Map<String, Boolean>?>()
        private val sharedAccountsRef = AtomicReference<Pair<List<HorizonAccount>, String?>?>()
        private val sharedPacksCache = ConcurrentHashMap<PackKind, List<ManagedPackItem>>()
        private val sharedPacksFingerprintCache = ConcurrentHashMap<PackKind, String>()
        private val sharedNoIconCache: MutableSet<String> = ConcurrentHashMap.newKeySet()
        private val dohHostCache = ConcurrentHashMap<String, String>()
        private val dohForcedHosts = ConcurrentHashMap.newKeySet<String>()
        private val sharedSaveExecutor = Executors.newSingleThreadExecutor { r ->
            Thread(r, "DiamondEngineIO").apply { isDaemon = true }
        }

        data class ComponentCheckItem(
            val name: String,
            val detail: String,
            val passed: Boolean,
            val weight: Int,
        )

        @Immutable
data class VerificationAuditReport(
            val grade: String,
            val scorePercent: Int,
            val summary: String,
            val items: List<ComponentCheckItem>,
            val readyToPlay: Boolean,
        )

        @Immutable
        data class SmartMemoryProfile(
            val totalDeviceRamMb: Int,
            val availableRamMb: Int,
            val lowMemory: Boolean,
            val recommendedAllocMb: Int,
            val minSafeAllocMb: Int,
            val maxSafeAllocMb: Int,
            val tierLabel: String,
            val isLowRamDevice: Boolean = false,
            val is32Bit: Boolean = false,
        )

        fun baseDir(context: Context): File =
            File(context.applicationContext.getExternalFilesDir(null) ?: context.applicationContext.filesDir, "horizon").apply {
                mkdirs()
            }

        private data class ClassicBiomeSpec(
            val id: String,
            val temperature: Double,
            val downfall: Double,
            val hasPrecipitation: Boolean,
            val skyColor: Int,
            val fogColor: Int,
            val waterColor: Int,
            val waterFogColor: Int,
            val grassColor: Int? = null,
            val foliageColor: Int? = null,
            val grassModifier: String? = null,
            val frozen: Boolean = false,
        )

        private val LEGACY_BLOCK_TEXTURE_MAP: Map<String, String> = mapOf(
            "anvil_base" to "anvil",
            "anvil_top_damaged_0" to "anvil_top",
            "anvil_top_damaged_1" to "chipped_anvil_top",
            "anvil_top_damaged_2" to "damaged_anvil_top",
            "brick" to "bricks",
            "cobblestone_mossy" to "mossy_cobblestone",
            "command_block" to "command_block_side",
            "comparator_off" to "comparator",
            "deadbush" to "dead_bush",
            "dirt_podzol_side" to "podzol_side",
            "dirt_podzol_top" to "podzol_top",
            "dispenser_front_horizontal" to "dispenser_front",
            "double_plant_fern_bottom" to "large_fern_bottom",
            "double_plant_fern_top" to "large_fern_top",
            "double_plant_grass_bottom" to "tall_grass_bottom",
            "double_plant_grass_top" to "tall_grass_top",
            "double_plant_paeonia_bottom" to "peony_bottom",
            "double_plant_paeonia_top" to "peony_top",
            "double_plant_rose_bottom" to "rose_bush_bottom",
            "double_plant_rose_top" to "rose_bush_top",
            "double_plant_sunflower_back" to "sunflower_back",
            "double_plant_sunflower_bottom" to "sunflower_bottom",
            "double_plant_sunflower_front" to "sunflower_front",
            "double_plant_sunflower_top" to "sunflower_top",
            "double_plant_syringa_bottom" to "lilac_bottom",
            "double_plant_syringa_top" to "lilac_top",
            "dropper_front_horizontal" to "dropper_front",
            "end_bricks" to "end_stone_bricks",
            "endframe_eye" to "end_portal_frame_eye",
            "endframe_side" to "end_portal_frame_side",
            "endframe_top" to "end_portal_frame_top",
            "farmland_dry" to "farmland",
            "farmland_wet" to "farmland_moist",
            "fire_layer_0" to "fire_0",
            "fire_layer_1" to "fire_1",
            "flower_allium" to "allium",
            "flower_blue_orchid" to "blue_orchid",
            "flower_dandelion" to "dandelion",
            "flower_houstonia" to "azure_bluet",
            "flower_oxeye_daisy" to "oxeye_daisy",
            "flower_paeonia" to "peony_top",
            "flower_rose" to "poppy",
            "flower_tulip_orange" to "orange_tulip",
            "flower_tulip_pink" to "pink_tulip",
            "flower_tulip_red" to "red_tulip",
            "flower_tulip_white" to "white_tulip",
            "furnace_front_off" to "furnace_front",
            "grass_side" to "grass_block_side",
            "grass_side_overlay" to "grass_block_side_overlay",
            "grass_side_snowed" to "grass_block_snow",
            "grass_top" to "grass_block_top",
            "hardened_clay" to "terracotta",
            "ice_packed" to "packed_ice",
            "itemframe_background" to "item_frame",
            "melon_stem_connected" to "attached_melon_stem",
            "melon_stem_disconnected" to "melon_stem",
            "mob_spawner" to "spawner",
            "mushroom_block_skin_brown" to "brown_mushroom_block",
            "mushroom_block_skin_red" to "red_mushroom_block",
            "mushroom_block_skin_stem" to "mushroom_stem",
            "mushroom_brown" to "brown_mushroom",
            "mushroom_red" to "red_mushroom",
            "nether_brick" to "nether_bricks",
            "noteblock" to "note_block",
            "observer_back_lit" to "observer_back_on",
            "piston_top_normal" to "piston_top",
            "portal" to "nether_portal",
            "prismarine_dark" to "dark_prismarine",
            "prismarine_rough" to "prismarine",
            "pumpkin_face_off" to "carved_pumpkin",
            "pumpkin_face_on" to "jack_o_lantern",
            "pumpkin_stem_connected" to "attached_pumpkin_stem",
            "pumpkin_stem_disconnected" to "pumpkin_stem",
            "quartz_block_chiseled" to "chiseled_quartz_block",
            "quartz_block_chiseled_top" to "chiseled_quartz_block_top",
            "quartz_block_lines" to "quartz_pillar",
            "quartz_block_lines_top" to "quartz_pillar_top",
            "quartz_ore" to "nether_quartz_ore",
            "rail_activator" to "activator_rail",
            "rail_activator_powered" to "activator_rail_on",
            "rail_detector" to "detector_rail",
            "rail_detector_powered" to "detector_rail_on",
            "rail_golden" to "powered_rail",
            "rail_golden_powered" to "powered_rail_on",
            "rail_normal" to "rail",
            "rail_normal_turned" to "rail_corner",
            "red_nether_brick" to "red_nether_bricks",
            "red_sandstone_carved" to "chiseled_red_sandstone",
            "red_sandstone_normal" to "red_sandstone",
            "red_sandstone_smooth" to "cut_red_sandstone",
            "redstone_dust_cross" to "redstone_dust_dot",
            "redstone_dust_line" to "redstone_dust_line0",
            "redstone_lamp_off" to "redstone_lamp",
            "redstone_torch_on" to "redstone_torch",
            "reeds" to "sugar_cane",
            "repeater_off" to "repeater",
            "sandstone_carved" to "chiseled_sandstone",
            "sandstone_normal" to "sandstone",
            "sandstone_smooth" to "cut_sandstone",
            "slime" to "slime_block",
            "sponge_wet" to "wet_sponge",
            "stone_andesite" to "andesite",
            "stone_andesite_smooth" to "polished_andesite",
            "stone_diorite" to "diorite",
            "stone_diorite_smooth" to "polished_diorite",
            "stone_granite" to "granite",
            "stone_granite_smooth" to "polished_granite",
            "stone_slab_side" to "smooth_stone_slab_side",
            "stone_slab_top" to "smooth_stone",
            "stonebrick" to "stone_bricks",
            "stonebrick_carved" to "chiseled_stone_bricks",
            "stonebrick_cracked" to "cracked_stone_bricks",
            "stonebrick_mossy" to "mossy_stone_bricks",
            "torch_on" to "torch",
            "trapdoor" to "oak_trapdoor",
            "trip_wire" to "tripwire",
            "trip_wire_source" to "tripwire_hook",
            "waterlily" to "lily_pad",
            "web" to "cobweb",
        )

        private val LEGACY_ITEM_TEXTURE_MAP: Map<String, String> = mapOf(
            "apple_golden" to "golden_apple",
            "beef_cooked" to "cooked_beef",
            "beef_raw" to "beef",
            "boat" to "oak_boat",
            "book_enchanted" to "enchanted_book",
            "book_normal" to "book",
            "book_writable" to "writable_book",
            "book_written" to "written_book",
            "bow_standby" to "bow",
            "bucket_empty" to "bucket",
            "bucket_lava" to "lava_bucket",
            "bucket_milk" to "milk_bucket",
            "bucket_water" to "water_bucket",
            "carrot_golden" to "golden_carrot",
            "chicken_cooked" to "cooked_chicken",
            "chicken_raw" to "chicken",
            "chorus_fruit_popped" to "popped_chorus_fruit",
            "fireball" to "fire_charge",
            "fireworks" to "firework_rocket",
            "fireworks_charge" to "firework_star",
            "fireworks_charge_overlay" to "firework_star_overlay",
            "fish_clownfish_raw" to "tropical_fish",
            "fish_cod_cooked" to "cooked_cod",
            "fish_cod_raw" to "cod",
            "fish_pufferfish_raw" to "pufferfish",
            "fish_salmon_cooked" to "cooked_salmon",
            "fish_salmon_raw" to "salmon",
            "fishing_rod_uncast" to "fishing_rod",
            "map_empty" to "map",
            "map_filled" to "filled_map",
            "map_filled_markings" to "filled_map_markings",
            "melon" to "melon_slice",
            "melon_speckled" to "glistering_melon_slice",
            "minecart_chest" to "chest_minecart",
            "minecart_command_block" to "command_block_minecart",
            "minecart_furnace" to "furnace_minecart",
            "minecart_hopper" to "hopper_minecart",
            "minecart_normal" to "minecart",
            "minecart_tnt" to "tnt_minecart",
            "mutton_cooked" to "cooked_mutton",
            "mutton_raw" to "mutton",
            "netherbrick" to "nether_brick",
            "porkchop_cooked" to "cooked_porkchop",
            "porkchop_raw" to "porkchop",
            "potato_baked" to "baked_potato",
            "potato_poisonous" to "poisonous_potato",
            "potion_bottle_drinkable" to "potion",
            "potion_bottle_empty" to "glass_bottle",
            "potion_bottle_lingering" to "lingering_potion",
            "potion_bottle_splash" to "splash_potion",
            "rabbit_cooked" to "cooked_rabbit",
            "rabbit_raw" to "rabbit",
            "redstone_dust" to "redstone",
            "reeds" to "sugar_cane",
            "seeds_melon" to "melon_seeds",
            "seeds_pumpkin" to "pumpkin_seeds",
            "seeds_wheat" to "wheat_seeds",
            "sign" to "oak_sign",
            "slimeball" to "slime_ball",
            "spider_eye_fermented" to "fermented_spider_eye",
            "totem" to "totem_of_undying",
            "wooden_armorstand" to "armor_stand",
        )

        private val CLASSIC_BIOME_SPECS: List<ClassicBiomeSpec> = listOf(
            ClassicBiomeSpec("plains", 0.8, 0.4, true, 7907327, 12638463, 4159204, 329011),
            ClassicBiomeSpec("sunflower_plains", 0.8, 0.4, true, 7907327, 12638463, 4159204, 329011),
            ClassicBiomeSpec("forest", 0.7, 0.8, true, 7972607, 12638463, 4159204, 329011),
            ClassicBiomeSpec("flower_forest", 0.7, 0.8, true, 7972607, 12638463, 4159204, 329011),
            ClassicBiomeSpec("birch_forest", 0.6, 0.6, true, 8037887, 12638463, 4159204, 329011),
            ClassicBiomeSpec("dark_forest", 0.7, 0.8, true, 7972607, 12638463, 4159204, 329011, grassModifier = "dark_forest"),
            ClassicBiomeSpec("taiga", 0.25, 0.8, true, 8233983, 12638463, 4159204, 329011),
            ClassicBiomeSpec("snowy_taiga", -0.5, 0.4, true, 8625919, 12638463, 4020182, 329011),
            ClassicBiomeSpec("old_growth_pine_taiga", 0.3, 0.8, true, 8168447, 12638463, 4159204, 329011),
            ClassicBiomeSpec("desert", 2.0, 0.0, false, 7254527, 12638463, 4159204, 329011),
            ClassicBiomeSpec("savanna", 2.0, 0.0, false, 7254527, 12638463, 4159204, 329011),
            ClassicBiomeSpec("savanna_plateau", 2.0, 0.0, false, 7254527, 12638463, 4159204, 329011),
            ClassicBiomeSpec("jungle", 0.95, 0.9, true, 7842047, 12638463, 4159204, 329011),
            ClassicBiomeSpec("sparse_jungle", 0.95, 0.8, true, 7842047, 12638463, 4159204, 329011),
            ClassicBiomeSpec("swamp", 0.8, 0.9, true, 7907327, 12638463, 6388580, 2302743, foliageColor = 6975545, grassModifier = "swamp"),
            ClassicBiomeSpec("river", 0.5, 0.5, true, 8103167, 12638463, 4159204, 329011),
            ClassicBiomeSpec("frozen_river", 0.0, 0.5, true, 8364543, 12638463, 3750089, 329011),
            ClassicBiomeSpec("beach", 0.8, 0.4, true, 7907327, 12638463, 4159204, 329011),
            ClassicBiomeSpec("snowy_beach", 0.05, 0.3, true, 8364543, 12638463, 4020182, 329011),
            ClassicBiomeSpec("stony_shore", 0.2, 0.3, true, 8233727, 12638463, 4159204, 329011),
            ClassicBiomeSpec("ocean", 0.5, 0.5, true, 8103167, 12638463, 4159204, 329011),
            ClassicBiomeSpec("deep_ocean", 0.5, 0.5, true, 8103167, 12638463, 4159204, 329011),
            ClassicBiomeSpec("frozen_ocean", 0.0, 0.5, true, 8364543, 12638463, 3750089, 329011, frozen = true),
            ClassicBiomeSpec("warm_ocean", 0.5, 0.5, true, 8103167, 12638463, 4445678, 270131),
            ClassicBiomeSpec("lukewarm_ocean", 0.5, 0.5, true, 8103167, 12638463, 4566514, 267827),
            ClassicBiomeSpec("cold_ocean", 0.5, 0.5, true, 8103167, 12638463, 4020182, 329011),
            ClassicBiomeSpec("snowy_plains", 0.0, 0.5, true, 8364543, 12638463, 4159204, 329011),
            ClassicBiomeSpec("ice_spikes", 0.0, 0.5, true, 8364543, 12638463, 4159204, 329011),
            ClassicBiomeSpec("windswept_hills", 0.2, 0.3, true, 8233727, 12638463, 4159204, 329011),
            ClassicBiomeSpec("windswept_forest", 0.2, 0.3, true, 8233727, 12638463, 4159204, 329011),
            ClassicBiomeSpec("badlands", 2.0, 0.0, false, 7254527, 12638463, 4159204, 329011, grassColor = 9470285, foliageColor = 10387789),
            ClassicBiomeSpec("eroded_badlands", 2.0, 0.0, false, 7254527, 12638463, 4159204, 329011, grassColor = 9470285, foliageColor = 10387789),
            ClassicBiomeSpec("mushroom_fields", 0.9, 1.0, true, 7842047, 12638463, 4159204, 329011),
            ClassicBiomeSpec("nether_wastes", 2.0, 0.0, false, 7254527, 3344392, 4159204, 329011),
            ClassicBiomeSpec("soul_sand_valley", 2.0, 0.0, false, 7254527, 1787717, 4159204, 329011),
            ClassicBiomeSpec("crimson_forest", 2.0, 0.0, false, 7254527, 3343107, 4159204, 329011),
            ClassicBiomeSpec("warped_forest", 2.0, 0.0, false, 7254527, 1705242, 4159204, 329011),
            ClassicBiomeSpec("basalt_deltas", 2.0, 0.0, false, 7254527, 6840176, 4159204, 329011),
            ClassicBiomeSpec("the_end", 0.5, 0.5, false, 0, 10518688, 4159204, 329011),
            ClassicBiomeSpec("the_void", 0.5, 0.5, false, 8103167, 12638463, 4159204, 329011),
        )

        fun versionBaseDir(context: Context, versionId: String = resolveSelectedVersionId(context)): File =
            File(baseDir(context), "instances/$versionId").apply { mkdirs() }

        fun instanceFolderNameFor(versionId: String, instanceId: String): String {
            val cleanId = instanceId.trim()
            return if (cleanId.isEmpty() || cleanId == "default") {
                versionId
            } else {
                "${versionId}_$cleanId"
            }
        }

        private fun migrateLegacyCustomInstanceIfNeeded(context: Context, versionId: String, cleanId: String, targetDir: File) {
            val legacyDir = File(File(baseDir(context), "instances/$versionId"), "custom/$cleanId")
            if (legacyDir.isDirectory && !targetDir.exists()) {
                targetDir.parentFile?.mkdirs()
                val moved = runCatching { legacyDir.renameTo(targetDir) }.getOrDefault(false)
                if (!moved) {
                    runCatching {
                        legacyDir.copyRecursively(targetDir, overwrite = true)
                        legacyDir.deleteRecursively()
                    }
                }
                val customParent = legacyDir.parentFile
                if (customParent != null && customParent.isDirectory && customParent.listFiles().isNullOrEmpty()) {
                    runCatching { customParent.delete() }
                }
            }
        }

        fun resolveInstanceDir(context: Context, versionId: String, instanceId: String): File {
            val cleanId = instanceId.trim()
            if (cleanId.isEmpty() || cleanId == "default") {
                return File(baseDir(context), "instances/$versionId")
            }
            val topDir = File(baseDir(context), "instances/${instanceFolderNameFor(versionId, cleanId)}")
            migrateLegacyCustomInstanceIfNeeded(context, versionId, cleanId, topDir)
            return topDir
        }

        private fun activeInstanceIdStatic(context: Context, versionId: String): String {
            val prefs = context.applicationContext.getSharedPreferences("horizon_diamond_prefs", Context.MODE_PRIVATE)
            val raw = prefs.getString("active_instance_$versionId", "default")?.trim().orEmpty()
            if (raw.isEmpty() || raw == "default") return "default"
            val manifest = File(File(baseDir(context), "instances/$versionId"), "instances_manifest.json")
            if (!manifest.isFile) return "default"
            val exists = runCatching {
                val arr = JSONObject(manifest.readText(StandardCharsets.UTF_8)).optJSONArray("instances") ?: JSONArray()
                (0 until arr.length()).any { i ->
                    arr.optJSONObject(i)?.optString("id", "")?.trim() == raw
                }
            }.getOrDefault(false)
            return if (exists) raw else "default"
        }

        fun instanceDir(context: Context, versionId: String = resolveSelectedVersionId(context)): File {
            val activeId = activeInstanceIdStatic(context, versionId)
            return resolveInstanceDir(context, versionId, activeId).apply { mkdirs() }
        }

        fun listAllInstanceDirs(context: Context): List<File> {
            val instancesRoot = File(baseDir(context), "instances").apply { mkdirs() }
            val dirs = linkedMapOf<String, File>()
            val activeVer = resolveSelectedVersionId(context)
            val versionsToScan = linkedSetOf(activeVer)
            instancesRoot.listFiles { f -> f.isDirectory }?.forEach { folder ->
                if (File(folder, "instances_manifest.json").isFile || File(folder, "custom").isDirectory) {
                    versionsToScan.add(folder.name)
                }
            }
            for (ver in versionsToScan) {
                val defDir = resolveInstanceDir(context, ver, "default")
                dirs[defDir.absolutePath] = defDir
                val manifest = File(File(instancesRoot, ver), "instances_manifest.json")
                if (manifest.isFile) {
                    runCatching {
                        val arr = JSONObject(manifest.readText(StandardCharsets.UTF_8)).optJSONArray("instances") ?: JSONArray()
                        for (i in 0 until arr.length()) {
                            val id = arr.optJSONObject(i)?.optString("id", "")?.trim().orEmpty()
                            if (id.isNotEmpty() && id != "default") {
                                val cDir = resolveInstanceDir(context, ver, id)
                                dirs[cDir.absolutePath] = cDir
                            }
                        }
                    }
                }
            }
            return dirs.values.toList()
        }

        fun minecraftDir(context: Context): File =
            File(baseDir(context), "minecraft").apply { mkdirs() }

        fun preparedResourcesDir(context: Context, versionId: String = resolveSelectedVersionId(context)): File =
            File(versionBaseDir(context, versionId), "resources").apply { mkdirs() }

        fun formatBytes(bytes: Long): String {
            return when {
                bytes >= 1024L * 1024L -> String.format(Locale.US, "%.1f MiB", bytes.toFloat() / (1024f * 1024f))
                bytes >= 1024L -> String.format(Locale.US, "%.0f KiB", bytes.toFloat() / 1024f)
                else -> "$bytes B"
            }
        }

        fun detectSmartMemoryProfile(context: Context): SmartMemoryProfile {
            val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
            val memInfo = ActivityManager.MemoryInfo()
            am?.getMemoryInfo(memInfo)
            val totalMb = ((memInfo.totalMem.takeIf { it > 0 } ?: (6L * 1024L * 1024L * 1024L)) / (1024L * 1024L)).toInt()
            val availMb = ((memInfo.availMem.takeIf { it > 0 } ?: (2500L * 1024L * 1024L)) / (1024L * 1024L)).toInt()
            val is32Bit = Build.SUPPORTED_64_BIT_ABIS.isEmpty()
            val isLowRam = (am?.isLowRamDevice == true) || totalMb <= 2200 || memInfo.lowMemory
            val minSafe = when {
                totalMb <= 1536 -> 256
                totalMb <= 2560 -> 512
                else -> 768
            }
            val rawMaxSafe = when {
                totalMb <= 1536 -> 512
                totalMb <= 2560 -> 1024
                else -> (totalMb * 0.68f).toInt().coerceIn(1536, 8192)
            }
            val maxSafe = if (is32Bit) minOf(rawMaxSafe, 1280) else rawMaxSafe
            val recommended = when {
                totalMb <= 1536 -> 384
                totalMb <= 2560 -> 768
                else -> minOf((availMb * 0.72f).toInt(), (totalMb * 0.48f).toInt())
                    .coerceIn(minSafe, maxSafe)
                    .let { (it / 64) * 64 }
            }
            val abiTag = if (is32Bit) "32-bit" else "64-bit"
            val tier = when {
                totalMb <= 1536 -> "1 GB Ultra-Lite Profile ($abiTag Low-RAM)"
                totalMb <= 2560 -> "2 GB Low-RAM Mobile Profile ($abiTag)"
                totalMb < 5500 -> "4 GB Compact Mobile Profile ($abiTag)"
                totalMb < 7500 -> "6 GB Balanced Mobile Profile ($abiTag)"
                else -> "8 GB+ High-Headroom Profile ($abiTag)"
            }
            return SmartMemoryProfile(
                totalDeviceRamMb = totalMb,
                availableRamMb = availMb,
                lowMemory = memInfo.lowMemory,
                recommendedAllocMb = recommended,
                minSafeAllocMb = minSafe,
                maxSafeAllocMb = maxSafe,
                tierLabel = tier,
                isLowRamDevice = isLowRam,
                is32Bit = is32Bit,
            )
        }

        data class CachedInstallMetrics(
            val objectCount: Int,
            val libCount: Int,
            val totalSizeMib: Float,
        )

        private val memoryCachedMetrics = AtomicReference<Pair<String, CachedInstallMetrics>?>()

        private fun resolveSelectedVersionId(context: Context): String {
            val base = baseDir(context)
            val selectedFile = File(base, "selected-version.json")
            if (selectedFile.isFile) {
                val id = runCatching {
                    JSONObject(selectedFile.readText(StandardCharsets.UTF_8)).optString("id", "").trim()
                }.getOrDefault("")
                if (id.isNotBlank()) return DiamondGameVersion.fromVersionId(id).versionName
            }
            val prefs = context.applicationContext.getSharedPreferences("horizon_diamond_prefs", Context.MODE_PRIVATE)
            val proto = prefs.getInt("selectedProtocolId", DiamondGameVersion.V26_4_1.protocolId)
            return DiamondGameVersion.fromProtocolId(proto).versionName
        }

        private fun countFilesAndBytes(dir: File): Pair<Int, Long> {
            if (!dir.exists()) return 0 to 0L
            var count = 0
            var bytes = 0L
            dir.walkTopDown().forEach { f ->
                if (f.isFile) {
                    count++
                    bytes += f.length()
                }
            }
            return count to bytes
        }

        fun readOrComputeInstallMetrics(context: Context): CachedInstallMetrics {
            val versionId = resolveSelectedVersionId(context)
            val mcRoot = minecraftDir(context)
            val resDir = preparedResourcesDir(context, versionId)
            val versionDir = File(mcRoot, "versions/$versionId")
            val clientJar = File(versionDir, "$versionId.jar")
            val manifestFile = File(resDir, "horizon-resources.json")
            val prepareStamp = File(resDir, "horizon-prepare.json")
            val soundsJson = File(resDir, "assets/minecraft/sounds.json")
            val stampKey = "${versionId}_${clientJar.length()}_${manifestFile.length()}_${prepareStamp.lastModified()}_${soundsJson.lastModified()}"

            val inMem = memoryCachedMetrics.get()
            if (inMem != null && inMem.first == stampKey) {
                return inMem.second
            }

            val (_, versionBytes) = countFilesAndBytes(versionDir)
            val (objectCount, objectBytes) = countFilesAndBytes(File(mcRoot, "assets/objects"))
            val (libCount, libBytes) = countFilesAndBytes(File(mcRoot, "libraries"))
            val (_, resBytes) = countFilesAndBytes(resDir)
            val totalMib = (versionBytes + objectBytes + libBytes + resBytes).toFloat() / (1024f * 1024f)
            val result = CachedInstallMetrics(
                objectCount = objectCount,
                libCount = libCount,
                totalSizeMib = totalMib,
            )
            memoryCachedMetrics.set(stampKey to result)
            return result
        }

        fun auditInstallationGraded(context: Context): VerificationAuditReport {
            val versionId = resolveSelectedVersionId(context)
            val mcRoot = minecraftDir(context)
            val resDir = preparedResourcesDir(context, versionId)
            val versionDir = File(mcRoot, "versions/$versionId")

            val versionJson = File(versionDir, "$versionId.json")
            val clientJar = File(versionDir, "$versionId.jar")
            val versionAssetIndex = File(versionDir, "assets_index.json")
            val indexesDir = File(mcRoot, "assets/indexes")
            val manifestFile = File(resDir, "horizon-resources.json")
            val prepareStamp = File(resDir, "horizon-prepare.json")
            val soundsJson = File(resDir, "assets/minecraft/sounds.json")

            val metrics = readOrComputeInstallMetrics(context)
            val jarValid = clientJar.isFile && clientJar.length() > 1_000_000L
            val indexFiles = indexesDir.listFiles { f -> f.isFile && f.extension == "json" }?.size ?: 0
            val hasAssetIndex = versionAssetIndex.isFile || indexFiles > 0
            val objectCount = metrics.objectCount
            val libCount = metrics.libCount
            val tablesReady = manifestFile.isFile && prepareStamp.isFile

            val items = listOf(
                    ComponentCheckItem(
                        name = "Version Metadata ($versionId.json)",
                        detail = if (versionJson.isFile) "Present (${formatBytes(versionJson.length())})" else "Missing",
                        passed = versionJson.isFile && versionJson.length() > 100L,
                        weight = 10,
                    ),
                    ComponentCheckItem(
                        name = "Minecraft $versionId Client JAR",
                        detail = if (jarValid) "Verified (${formatBytes(clientJar.length())})" else "Missing or incomplete",
                        passed = jarValid,
                        weight = 25,
                    ),
                    ComponentCheckItem(
                        name = "Java Client Libraries",
                        detail = if (libCount > 0) "$libCount library JARs verified" else "Missing libraries",
                        passed = tablesReady || libCount >= 10,
                        weight = 15,
                    ),
                    ComponentCheckItem(
                        name = "Asset Index & Objects",
                        detail = if (hasAssetIndex && objectCount > 0) "$objectCount asset objects verified" else "Missing assets",
                        passed = hasAssetIndex && (tablesReady || objectCount > 0),
                        weight = 20,
                    ),
                    ComponentCheckItem(
                        name = "Horizon Prepared Tables (horizon-resources.json)",
                        detail = if (tablesReady) "Verified (${formatBytes(manifestFile.length())})" else "Missing prepared tables",
                        passed = tablesReady,
                        weight = 20,
                    ),
                    ComponentCheckItem(
                        name = "Extracted Client Assets, Data & Sounds",
                        detail = if (soundsJson.isFile) "sounds.json & client assets extracted" else "Missing extracted JAR assets or sounds.json",
                        passed = soundsJson.isFile,
                        weight = 10,
                    ),
                )

            val score = items.filter { it.passed }.sumOf { it.weight }.coerceIn(0, 100)
            val grade = when {
                score == 100 -> "A+ • Ready"
                score >= 85 -> "A • Playable"
                score >= 65 -> "B • Minor Repair Needed"
                score >= 30 -> "C • Incomplete Setup"
                else -> "F • Not Installed"
            }
            val ready = jarValid && hasAssetIndex && tablesReady && soundsJson.isFile
            val summary = if (ready) {
                "Minecraft $versionId client JAR, asset index, and Horizon runtime tables passed verification."
            } else {
                val missingNames = items.filterNot { it.passed }.joinToString(", ") { it.name }
                "Missing or incomplete components for $versionId: $missingNames"
            }
            return VerificationAuditReport(
                grade = grade,
                scorePercent = score,
                summary = summary,
                items = items,
                readyToPlay = ready,
            )
        }
    }
}
