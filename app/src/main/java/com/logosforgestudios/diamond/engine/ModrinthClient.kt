package com.logosforgestudios.diamond.engine

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.os.Build
import android.util.Base64
import android.util.LruCache
import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.security.MessageDigest
import java.util.Locale

@Immutable
data class ModrinthProjectHit(
    val projectId: String,
    val slug: String,
    val title: String,
    val description: String,
    val author: String,
    val downloads: Long,
    val iconUrl: String?,
    val projectType: String,
    val featuredGalleryUrl: String? = null,
    val categories: List<String> = emptyList(),
)

@Immutable
data class ModrinthGalleryItem(
    val url: String,
    val title: String,
    val description: String,
    val featured: Boolean,
)

@Immutable
data class ModrinthVersionFile(
    val url: String,
    val filename: String,
    val sizeBytes: Long,
    val primary: Boolean,
    val sha256: String? = null,
)

@Immutable
data class ModrinthVersionEntry(
    val id: String,
    val name: String,
    val versionNumber: String,
    val versionType: String,
    val gameVersions: List<String>,
    val loaders: List<String>,
    val datePublished: String,
    val downloads: Long,
    val primaryFile: ModrinthVersionFile?,
)

@Immutable
data class ModrinthProjectDetails(
    val projectId: String,
    val slug: String,
    val title: String,
    val description: String,
    val body: String,
    val iconUrl: String?,
    val downloads: Long,
    val followers: Long,
    val categories: List<String>,
    val gallery: List<ModrinthGalleryItem>,
    val projectUrl: String? = null,
    val sourceUrl: String? = null,
    val issuesUrl: String? = null,
    val wikiUrl: String? = null,
    val discordUrl: String? = null,
)

enum class ModrinthSortOption(val label: String, val apiIndex: String) {
    DOWNLOADS("Downloads", "downloads"),
    RELEVANCE("Relevance", "relevance"),
    UPDATED("Updated", "updated"),
    NEWEST("Newest", "newest"),
    FOLLOWS("Followers", "follows"),
}

@OptIn(ExperimentalCoroutinesApi::class)
object RemoteImageCache {
    private const val LOW_RAM_BUDGET_KIB = 10 * 1024
    private const val DEFAULT_BUDGET_KIB = 20 * 1024

    @Volatile
    private var diskCacheDir: File? = null

    @Volatile
    private var lowRamMode: Boolean = false

    private var memoryCache: LruCache<String, Bitmap> = createBitmapCache(
        if (Build.SUPPORTED_64_BIT_ABIS.isEmpty()) LOW_RAM_BUDGET_KIB else DEFAULT_BUDGET_KIB,
    )

    private val decodeDispatcher = Dispatchers.Default.limitedParallelism(2)

    private fun createBitmapCache(maxKiB: Int): LruCache<String, Bitmap> {
        return object : LruCache<String, Bitmap>(maxKiB) {
            override fun sizeOf(key: String, value: Bitmap): Int {
                return (value.allocationByteCount / 1024).coerceAtLeast(1)
            }
        }
    }

    fun configure(context: Context, isLowRam: Boolean) {
        lowRamMode = isLowRam
        diskCacheDir = File(context.applicationContext.cacheDir, "diamond_img_cache").apply { mkdirs() }
        val budgetKiB = if (isLowRam || Build.SUPPORTED_64_BIT_ABIS.isEmpty()) {
            LOW_RAM_BUDGET_KIB
        } else {
            DEFAULT_BUDGET_KIB
        }
        if (memoryCache.maxSize() != budgetKiB) {
            memoryCache = createBitmapCache(budgetKiB)
        }
    }

    private fun normalizeKey(key: String): String =
        if (key.length > 160) "h_${sha1Short(key)}" else key

    fun peek(key: String): ImageBitmap? = memoryCache.get(normalizeKey(key))?.asImageBitmap()

    fun clearMemory() {
        memoryCache.evictAll()
    }

    fun decodeDataUriBytes(dataUri: String): ByteArray? {
        if (!dataUri.startsWith("data:image/", ignoreCase = true)) return null
        val commaIdx = dataUri.indexOf(',')
        if (commaIdx <= 0 || commaIdx >= dataUri.length - 1) return null
        val header = dataUri.substring(0, commaIdx)
        if (!header.contains(";base64", ignoreCase = true)) return null
        val payload = dataUri.substring(commaIdx + 1).trim()
        return runCatching { Base64.decode(payload, Base64.DEFAULT) }.getOrNull()
    }

    suspend fun loadRemote(
        url: String,
        maxDimPx: Int = 256,
    ): ImageBitmap? {
        val cacheKey = normalizeKey(url)
        memoryCache.get(cacheKey)?.let { return it.asImageBitmap() }
        val bytes = withContext(Dispatchers.IO) {
            runCatching {
                if (url.startsWith("data:image/", ignoreCase = true)) {
                    return@runCatching decodeDataUriBytes(url)
                }
                val diskFile = diskCacheDir?.let { dir ->
                    File(dir, "${sha1Short(url)}.bin")
                }
                if (diskFile != null && diskFile.isFile && diskFile.length() > 64L) {
                    diskFile.readBytes()
                } else {
                    val conn = (URL(url).openConnection() as HttpURLConnection).apply {
                        requestMethod = "GET"
                        connectTimeout = 8_000
                        readTimeout = 10_000
                        setRequestProperty("User-Agent", "DiamondLauncher/1.0 (https:" + "/" + "/github.com/logosforgestudios/diamond)")
                    }
                    try {
                        if (conn.responseCode !in 200..299) return@runCatching null
                        val data = conn.inputStream.use { it.readBytes() }
                        if (diskFile != null && data.size in 64..(3 * 1024 * 1024)) {
                            runCatching { diskFile.writeBytes(data) }
                        }
                        data
                    } finally {
                        conn.disconnect()
                    }
                }
            }.getOrNull()
        } ?: return null
        return withContext(decodeDispatcher) {
            memoryCache.get(cacheKey)?.let { return@withContext it.asImageBitmap() }
            runCatching {
                val targetDim = if (lowRamMode) (maxDimPx * 3) / 4 else maxDimPx
                val bmp = decodeSampledBitmap(bytes, targetDim, lowRamMode) ?: return@runCatching null
                memoryCache.put(cacheKey, bmp)
                bmp.asImageBitmap()
            }.getOrNull()
        }
    }

    suspend fun loadLocalFile(
        path: String,
        maxDimPx: Int = 128,
    ): ImageBitmap? {
        val cacheKey = "file_$path"
        memoryCache.get(cacheKey)?.let { return it.asImageBitmap() }
        val bytes = withContext(Dispatchers.IO) {
            runCatching {
                val f = File(path)
                if (!f.isFile || f.length() <= 0L) return@runCatching null
                f.readBytes()
            }.getOrNull()
        } ?: return null
        return withContext(decodeDispatcher) {
            memoryCache.get(cacheKey)?.let { return@withContext it.asImageBitmap() }
            runCatching {
                val bmp = decodeSampledBitmap(bytes, maxDimPx, lowRamMode) ?: return@runCatching null
                memoryCache.put(cacheKey, bmp)
                bmp.asImageBitmap()
            }.getOrNull()
        }
    }

    private fun decodeSampledBitmap(bytes: ByteArray, maxDim: Int, useRgb565: Boolean): Bitmap? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null
        val safeMaxDim = maxDim.coerceAtLeast(32)
        var sample = 1
        while ((bounds.outWidth / (sample * 2)) >= safeMaxDim || (bounds.outHeight / (sample * 2)) >= safeMaxDim) {
            sample *= 2
        }
        val opts = BitmapFactory.Options().apply {
            inSampleSize = sample
            inPreferredConfig = if (useRgb565) Bitmap.Config.RGB_565 else Bitmap.Config.ARGB_8888
        }
        return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, opts)
    }

    private fun sha1Short(input: String): String {
        val digest = MessageDigest.getInstance("SHA-1").digest(input.toByteArray(Charsets.UTF_8))
        return digest.take(10).joinToString("") { "%02x".format(it) }
    }
}

object ModrinthClient {
    private const val BASE_URL = "https:" + "/" + "/api.modrinth.com/v2"
    private const val USER_AGENT = "DiamondLauncher/1.0 (https:" + "/" + "/github.com/logosforgestudios/diamond)"

    suspend fun searchProjects(
        query: String,
        projectType: String,
        sortIndex: String = "downloads",
        mcVersion: String? = null,
        category: String? = null,
        worldsOnly: Boolean = false,
        limit: Int = 24,
        offset: Int = 0,
    ): Result<List<ModrinthProjectHit>> = withContext(Dispatchers.IO) {
        runCatching {
            val trimmedQuery = query.trim()
            val effectiveQuery = if (worldsOnly && trimmedQuery.isBlank()) "world map" else trimmedQuery
            val encodedQuery = URLEncoder.encode(effectiveQuery, "UTF-8")
            val facetGroups = mutableListOf<String>()
            if (worldsOnly) {
                facetGroups.add("[\"project_type:datapack\"]")
                facetGroups.add("[\"categories:worldgen\",\"categories:adventure\"]")
            } else {
                facetGroups.add("[\"project_type:$projectType\"]")
            }
            if (!mcVersion.isNullOrBlank() && mcVersion != "Any") {
                facetGroups.add("[\"versions:$mcVersion\"]")
            }
            if (!category.isNullOrBlank() && category != "All") {
                facetGroups.add("[\"categories:${category.lowercase(Locale.US)}\"]")
            }
            val facetsJson = "[${facetGroups.joinToString(",")}]"
            val encodedFacets = URLEncoder.encode(facetsJson, "UTF-8")
            val fetchLimit = if (worldsOnly) (limit * 2).coerceAtMost(50) else limit
            val safeOffset = offset.coerceAtLeast(0)
            val endpoint = "$BASE_URL/search?query=$encodedQuery&facets=$encodedFacets&limit=$fetchLimit&offset=$safeOffset&index=$sortIndex"
            val body = httpGetText(endpoint)
            val root = JSONObject(body)
            val hits = root.optJSONArray("hits") ?: JSONArray()
            val results = ArrayList<ModrinthProjectHit>(hits.length())
            for (i in 0 until hits.length()) {
                val item = hits.optJSONObject(i) ?: continue
                val id = item.optString("project_id").ifBlank { continue }
                val pType = item.optString("project_type", projectType)
                if (worldsOnly) {
                    if (pType.equals("mod", ignoreCase = true) || pType.equals("plugin", ignoreCase = true) || pType.equals("modpack", ignoreCase = true)) {
                        continue
                    }
                    val allTypes = item.optJSONArray("all_project_types")
                    var hasUnsupportedType = false
                    if (allTypes != null) {
                        for (t in 0 until allTypes.length()) {
                            val tv = allTypes.optString(t).lowercase(Locale.US)
                            if (tv == "mod" || tv == "plugin" || tv == "modpack") {
                                hasUnsupportedType = true
                                break
                            }
                        }
                    }
                    if (hasUnsupportedType) continue
                }
                val featuredGallery = item.optString("featured_gallery").takeIf { it.isNotBlank() }
                    ?: item.optJSONArray("gallery")?.optString(0)?.takeIf { it.isNotBlank() }
                val catsArr = item.optJSONArray("display_categories") ?: item.optJSONArray("categories")
                val cats = if (catsArr != null) {
                    List(catsArr.length()) { idx -> catsArr.optString(idx) }.filter { it.isNotBlank() }.take(3)
                } else {
                    emptyList()
                }
                results.add(
                    ModrinthProjectHit(
                        projectId = id,
                        slug = item.optString("slug", id),
                        title = item.optString("title", id),
                        description = item.optString("description", ""),
                        author = item.optString("author", "Community"),
                        downloads = item.optLong("downloads", 0L),
                        iconUrl = item.optString("icon_url").takeIf { it.isNotBlank() },
                        projectType = pType,
                        featuredGalleryUrl = featuredGallery,
                        categories = cats,
                    ),
                )
                if (results.size >= limit) break
            }
            results
        }
    }

    suspend fun fetchProjectDetails(projectId: String): Result<ModrinthProjectDetails> = withContext(Dispatchers.IO) {
        runCatching {
            val endpoint = "$BASE_URL/project/${URLEncoder.encode(projectId, "UTF-8")}"
            val obj = JSONObject(httpGetText(endpoint))
            val galleryArr = obj.optJSONArray("gallery") ?: JSONArray()
            val gallery = ArrayList<ModrinthGalleryItem>(galleryArr.length())
            for (i in 0 until galleryArr.length()) {
                val g = galleryArr.optJSONObject(i) ?: continue
                val gUrl = g.optString("url").ifBlank { continue }
                gallery.add(
                    ModrinthGalleryItem(
                        url = gUrl,
                        title = if (g.isNull("title")) "" else g.optString("title", "").takeUnless { it.equals("null", ignoreCase = true) }.orEmpty(),
                        description = if (g.isNull("description")) "" else g.optString("description", "").takeUnless { it.equals("null", ignoreCase = true) }.orEmpty(),
                        featured = g.optBoolean("featured", false),
                    ),
                )
            }
            val catsArr = obj.optJSONArray("categories") ?: JSONArray()
            val categories = ArrayList<String>(catsArr.length())
            for (i in 0 until catsArr.length()) {
                val c = catsArr.optString(i).trim()
                if (c.isNotEmpty()) categories.add(c)
            }
            val pType = obj.optString("project_type", "mod").ifBlank { "mod" }
            val pSlug = obj.optString("slug", projectId).ifBlank { projectId }
            fun optHttp(key: String): String? = obj.optString(key).trim().takeIf { it.startsWith("http") && !it.equals("null", ignoreCase = true) }
            ModrinthProjectDetails(
                projectId = obj.optString("id", projectId),
                slug = pSlug,
                title = obj.optString("title", projectId),
                description = obj.optString("description", ""),
                body = obj.optString("body", ""),
                iconUrl = obj.optString("icon_url").takeIf { it.isNotBlank() },
                downloads = obj.optLong("downloads", 0L),
                followers = obj.optLong("followers", 0L),
                categories = categories,
                gallery = gallery,
                projectUrl = "https://modrinth.com/$pType/$pSlug",
                sourceUrl = optHttp("source_url"),
                issuesUrl = optHttp("issues_url"),
                wikiUrl = optHttp("wiki_url"),
                discordUrl = optHttp("discord_url"),
            )
        }
    }

    suspend fun fetchProjectVersions(
        projectId: String,
        zipOnly: Boolean = false,
    ): Result<List<ModrinthVersionEntry>> = withContext(Dispatchers.IO) {
        runCatching {
            val endpoint = "$BASE_URL/project/${URLEncoder.encode(projectId, "UTF-8")}/version"
            val arr = JSONArray(httpGetText(endpoint))
            val out = ArrayList<ModrinthVersionEntry>(arr.length())
            for (i in 0 until arr.length()) {
                val ver = arr.optJSONObject(i) ?: continue
                val filesArr = ver.optJSONArray("files") ?: JSONArray()
                var chosen: ModrinthVersionFile? = null
                for (j in 0 until filesArr.length()) {
                    val f = filesArr.optJSONObject(j) ?: continue
                    val u = f.optString("url")
                    val fn = f.optString("filename")
                    if (u.isNotBlank() && fn.isNotBlank()) {
                        if (zipOnly && fn.endsWith(".jar", ignoreCase = true)) continue
                        val candidate = ModrinthVersionFile(
                            url = u,
                            filename = fn,
                            sizeBytes = f.optLong("size", 0L),
                            primary = f.optBoolean("primary", false),
                        )
                        chosen = candidate
                        if (candidate.primary) break
                    }
                }
                if (zipOnly && chosen == null) continue
                val gvArr = ver.optJSONArray("game_versions") ?: JSONArray()
                val gvs = List(gvArr.length()) { idx -> gvArr.optString(idx) }.filter { it.isNotBlank() }
                val ldArr = ver.optJSONArray("loaders") ?: JSONArray()
                val lds = List(ldArr.length()) { idx -> ldArr.optString(idx) }.filter { it.isNotBlank() }
                out.add(
                    ModrinthVersionEntry(
                        id = ver.optString("id", "$i"),
                        name = ver.optString("name", ver.optString("version_number", "Release")),
                        versionNumber = ver.optString("version_number", "1.0"),
                        versionType = ver.optString("version_type", "release"),
                        gameVersions = gvs,
                        loaders = lds,
                        datePublished = ver.optString("date_published", "").take(10),
                        downloads = ver.optLong("downloads", 0L),
                        primaryFile = chosen,
                    ),
                )
            }
            out
        }
    }

    suspend fun downloadVersionFile(
        file: ModrinthVersionFile,
        targetDir: File,
    ): Result<File> = withContext(Dispatchers.IO) {
        runCatching {
            val safeName = file.filename.replace(Regex("[^A-Za-z0-9._-]"), "_")
            if (!targetDir.exists()) targetDir.mkdirs()
            val tmpFile = File(targetDir, "$safeName.part")
            val outFile = File(targetDir, safeName)
            val dConn = (URL(file.url).openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                connectTimeout = 15_000
                readTimeout = 30_000
                setRequestProperty("User-Agent", USER_AGENT)
            }
            try {
                val code = dConn.responseCode
                if (code !in 200..299) throw IllegalStateException("Download HTTP $code")
                dConn.inputStream.use { input ->
                    FileOutputStream(tmpFile).use { output ->
                        val buf = ByteArray(16 * 1024)
                        while (true) {
                            val read = input.read(buf)
                            if (read <= 0) break
                            output.write(buf, 0, read)
                        }
                    }
                }
            } finally {
                dConn.disconnect()
            }
            if (outFile.exists()) outFile.delete()
            if (!tmpFile.renameTo(outFile)) {
                tmpFile.copyTo(outFile, overwrite = true)
                tmpFile.delete()
            }
            outFile
        }
    }

    suspend fun downloadLatestProjectFile(
        projectId: String,
        targetDir: File,
        zipOnly: Boolean = false,
    ): Result<File> = withContext(Dispatchers.IO) {
        runCatching {
            val versions = fetchProjectVersions(projectId, zipOnly = zipOnly).getOrThrow()
            val firstFile = versions.firstNotNullOfOrNull { it.primaryFile }
                ?: throw IllegalStateException("No downloadable archive found")
            downloadVersionFile(firstFile, targetDir).getOrThrow()
        }
    }

    suspend fun downloadIconToFile(url: String, destFile: File): Boolean = withContext(Dispatchers.IO) {
        runCatching {
            if (url.startsWith("data:image/", ignoreCase = true)) {
                val decoded = RemoteImageCache.decodeDataUriBytes(url) ?: return@runCatching false
                destFile.parentFile?.mkdirs()
                destFile.writeBytes(decoded)
                return@runCatching destFile.isFile && destFile.length() > 32L
            }
            val conn = (URL(url).openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                connectTimeout = 8_000
                readTimeout = 10_000
                setRequestProperty("User-Agent", USER_AGENT)
            }
            try {
                if (conn.responseCode !in 200..299) return@runCatching false
                destFile.parentFile?.mkdirs()
                conn.inputStream.use { input ->
                    FileOutputStream(destFile).use { output ->
                        input.copyTo(output, bufferSize = 16 * 1024)
                    }
                }
                destFile.isFile && destFile.length() > 32L
            } finally {
                conn.disconnect()
            }
        }.getOrDefault(false)
    }

    private fun httpGetText(endpoint: String): String {
        val conn = (URL(endpoint).openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 10_000
            readTimeout = 12_000
            setRequestProperty("User-Agent", USER_AGENT)
            setRequestProperty("Accept", "application/json")
        }
        try {
            val code = conn.responseCode
            if (code !in 200..299) {
                throw IllegalStateException("Modrinth HTTP $code")
            }
            return conn.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
        } finally {
            conn.disconnect()
        }
    }

    private fun stripMarkdownForDisplay(raw: String): String {
        if (raw.isBlank()) return ""
        return raw
            .replace(Regex("!\\[[^\\]]*\\]\\([^)]*\\)"), "")
            .replace(Regex("<[^>]+>"), "")
            .replace(Regex("\\[\\s*\\]\\([^)]*\\)"), "")
            .replace(Regex("\\[([^\\]]+)\\]\\([^)]*\\)"), "$1")
            .replace(Regex("^#{1,6}\\s*", RegexOption.MULTILINE), "")
            .replace("**", "")
            .replace("__", "")
            .replace(Regex("\\n{3,}"), "\n\n")
            .trim()
    }

    fun formatDownloads(count: Long): String {
        return when {
            count >= 1_000_000L -> String.format(Locale.US, "%.1fM", count / 1_000_000.0)
            count >= 1_000L -> String.format(Locale.US, "%.1fK", count / 1_000.0)
            else -> count.toString()
        }
    }

    fun formatFileSize(bytes: Long): String {
        return when {
            bytes >= 1024L * 1024L -> String.format(Locale.US, "%.1f MiB", bytes / (1024.0 * 1024.0))
            bytes >= 1024L -> String.format(Locale.US, "%.0f KiB", bytes / 1024.0)
            bytes > 0L -> "$bytes B"
            else -> ""
        }
    }
}
