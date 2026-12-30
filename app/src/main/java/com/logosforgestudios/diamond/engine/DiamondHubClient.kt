package com.logosforgestudios.diamond.engine

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.security.MessageDigest

object DiamondHubClient {
    const val SITE_URL = "https:" + "/" + "/diamondhub-7lg.pages.dev"
    private const val API_BASE = "https:" + "/" + "/diamondhub-7lg.pages.dev/api/v1"
    private const val USER_AGENT = "Mozilla/5.0 (Linux; Android 15; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36"

    private fun normalizeImageUrl(raw: String?): String? {
        val v = raw?.trim().orEmpty()
        if (v.isEmpty() || v.equals("null", ignoreCase = true)) return null
        return when {
            v.startsWith("http://", ignoreCase = true) || v.startsWith("https://", ignoreCase = true) -> v
            v.startsWith("data:image/", ignoreCase = true) -> v
            v.startsWith("/") -> "$SITE_URL$v"
            else -> null
        }
    }

    private fun normalizeHttpUrl(raw: String?): String? {
        val v = raw?.trim().orEmpty()
        if (v.isEmpty() || v.equals("null", ignoreCase = true)) return null
        return if (v.startsWith("http://", ignoreCase = true) || v.startsWith("https://", ignoreCase = true)) v else null
    }

    suspend fun searchProjects(
        query: String = "",
        category: String = "mod",
        sort: String = "popular",
        mcVersion: String? = null,
        limit: Int = 24,
        offset: Int = 0,
    ): Result<List<ModrinthProjectHit>> = withContext(Dispatchers.IO) {
        runCatching {
            val safeOffset = offset.coerceAtLeast(0)
            val sb = StringBuilder("$API_BASE/projects?category=${URLEncoder.encode(category, "UTF-8")}&sort=${URLEncoder.encode(sort, "UTF-8")}&limit=$limit&offset=$safeOffset")
            if (query.isNotBlank()) {
                sb.append("&q=").append(URLEncoder.encode(query.trim(), "UTF-8"))
            }
            if (!mcVersion.isNullOrBlank() && mcVersion != "Any") {
                sb.append("&mc_version=").append(URLEncoder.encode(mcVersion, "UTF-8"))
            }
            val root = JSONObject(getJson(sb.toString()))
            val arr = root.optJSONArray("projects") ?: JSONArray()
            buildList {
                for (i in 0 until arr.length()) {
                    val obj = arr.optJSONObject(i) ?: continue
                    val authorObj = obj.optJSONObject("author")
                    val authorName = authorObj?.optString("display_name").orEmpty()
                        .ifBlank { authorObj?.optString("username").orEmpty() }
                        .ifBlank { "Creator" }
                    val tagsArr = obj.optJSONArray("tags") ?: JSONArray()
                    val tags = buildList {
                        for (t in 0 until tagsArr.length()) {
                            val v = tagsArr.optString(t).trim()
                            if (v.isNotEmpty()) add(v)
                        }
                    }
                    val iconUrl = normalizeImageUrl(obj.optString("icon_url"))
                    val featuredImg = normalizeImageUrl(obj.optString("featured_image"))
                        ?: normalizeImageUrl(obj.optString("banner_url"))
                    add(
                        ModrinthProjectHit(
                            projectId = obj.optString("slug"),
                            slug = obj.optString("slug"),
                            title = obj.optString("title"),
                            description = obj.optString("summary"),
                            author = authorName,
                            downloads = obj.optLong("downloads", 0L),
                            iconUrl = iconUrl,
                            projectType = obj.optString("category", "mod"),
                            featuredGalleryUrl = featuredImg,
                            categories = tags,
                        )
                    )
                }
            }
        }
    }

    suspend fun fetchProjectDetails(slug: String): Result<ModrinthProjectDetails> = withContext(Dispatchers.IO) {
        runCatching {
            val root = JSONObject(getJson("$API_BASE/projects/${URLEncoder.encode(slug, "UTF-8")}"))
            val p = root.getJSONObject("project")
            val galArr = root.optJSONArray("gallery") ?: JSONArray()
            val gallery = buildList {
                for (i in 0 until galArr.length()) {
                    val g = galArr.optJSONObject(i) ?: continue
                    val u = normalizeImageUrl(g.optString("image_url"))
                    if (u != null) {
                        add(
                            ModrinthGalleryItem(
                                url = u,
                                title = g.optString("caption"),
                                description = "",
                                featured = i == 0,
                            )
                        )
                    }
                }
            }
            val tagsArr = p.optJSONArray("tags") ?: JSONArray()
            val tags = buildList {
                for (i in 0 until tagsArr.length()) {
                    val t = tagsArr.optString(i).trim()
                    if (t.isNotEmpty()) add(t)
                }
            }
            val pSlug = p.optString("slug", slug).ifBlank { slug }
            ModrinthProjectDetails(
                projectId = pSlug,
                slug = pSlug,
                title = p.optString("title"),
                description = p.optString("summary"),
                body = p.optString("description"),
                iconUrl = normalizeImageUrl(p.optString("icon_url")),
                downloads = p.optLong("downloads", 0L),
                followers = p.optLong("followers_count", 0L),
                categories = tags,
                gallery = gallery,
                projectUrl = "$SITE_URL/project/$pSlug",
                sourceUrl = normalizeHttpUrl(p.optString("source_url")),
                issuesUrl = normalizeHttpUrl(p.optString("issues_url")),
                wikiUrl = normalizeHttpUrl(p.optString("wiki_url")),
                discordUrl = normalizeHttpUrl(p.optString("discord_url")),
            )
        }
    }

    suspend fun fetchProjectVersions(slug: String): Result<List<ModrinthVersionEntry>> = withContext(Dispatchers.IO) {
        runCatching {
            val root = JSONObject(getJson("$API_BASE/projects/${URLEncoder.encode(slug, "UTF-8")}"))
            val arr = root.optJSONArray("versions") ?: JSONArray()
            buildList {
                for (i in 0 until arr.length()) {
                    val v = arr.optJSONObject(i) ?: continue
                    val mcArr = v.optJSONArray("mc_versions") ?: JSONArray()
                    val mcList = buildList {
                        for (m in 0 until mcArr.length()) {
                            val mv = mcArr.optString(m).trim()
                            if (mv.isNotEmpty()) add(mv)
                        }
                    }
                    val dlPath = v.optString("download_url").trim()
                    val fullUrl = if (dlPath.startsWith("http")) dlPath else "$SITE_URL$dlPath"
                    val sha256 = v.optString("sha256", "").trim()
                        .ifBlank { v.optString("file_sha256", "").trim() }
                        .takeIf { it.length == 64 }
                    val file = ModrinthVersionFile(
                        url = fullUrl,
                        filename = v.optString("file_name", "${slug}.dmod"),
                        sizeBytes = v.optLong("file_size", 0L),
                        primary = true,
                        sha256 = sha256,
                    )
                    add(
                        ModrinthVersionEntry(
                            id = v.optString("id"),
                            name = v.optString("title"),
                            versionNumber = v.optString("version_number"),
                            versionType = v.optString("release_type", "release"),
                            gameVersions = mcList,
                            loaders = listOf("dmod"),
                            datePublished = v.optString("created_at"),
                            downloads = v.optLong("downloads", 0L),
                            primaryFile = file,
                        )
                    )
                }
            }
        }
    }

    suspend fun downloadLatestProjectFile(slug: String, targetDir: File): Result<File> = withContext(Dispatchers.IO) {
        runCatching {
            val versions = fetchProjectVersions(slug).getOrThrow()
            val primary = versions.firstOrNull()?.primaryFile ?: error("No release file found for $slug")
            downloadVersionFile(primary, targetDir).getOrThrow()
        }
    }

    suspend fun downloadVersionFile(file: ModrinthVersionFile, targetDir: File): Result<File> = withContext(Dispatchers.IO) {
        runCatching {
            val rawUrl = file.url.trim()
            if (!rawUrl.startsWith("https://", ignoreCase = true)) {
                error("Blocked non-HTTPS download URL from DiamondHUB")
            }
            if (!targetDir.exists()) targetDir.mkdirs()
            val safeName = file.filename.replace(Regex("[^a-zA-Z0-9._-]"), "_").ifBlank { "mod.dmod" }
            val outFile = File(targetDir, safeName)
            val tmpFile = File(targetDir, "$safeName.part")
            val digest = MessageDigest.getInstance("SHA-256")
            var currentUrl = rawUrl
            var hops = 0
            try {
                while (true) {
                    val conn = (URL(currentUrl).openConnection() as HttpURLConnection).apply {
                        requestMethod = "GET"
                        instanceFollowRedirects = false
                        connectTimeout = 15_000
                        readTimeout = 30_000
                        setRequestProperty("User-Agent", USER_AGENT)
                    }
                    try {
                        val code = conn.responseCode
                        if (code in 301..308) {
                            val location = conn.getHeaderField("Location")?.trim().orEmpty()
                            if (location.isBlank() || hops >= 5) {
                                error("Download redirect failed (HTTP $code)")
                            }
                            val resolved = URL(URL(currentUrl), location).toString()
                            if (!resolved.startsWith("https://", ignoreCase = true)) {
                                error("Blocked redirect to non-HTTPS URL")
                            }
                            currentUrl = resolved
                            hops++
                            continue
                        }
                        if (code !in 200..299) error("Download failed (HTTP $code)")
                        conn.inputStream.use { input ->
                            FileOutputStream(tmpFile).use { output ->
                                val buf = ByteArray(16 * 1024)
                                while (true) {
                                    val n = input.read(buf)
                                    if (n <= 0) break
                                    digest.update(buf, 0, n)
                                    output.write(buf, 0, n)
                                }
                            }
                        }
                        break
                    } finally {
                        conn.disconnect()
                    }
                }
                val expectedSha = file.sha256?.trim()?.lowercase().orEmpty()
                if (expectedSha.isNotEmpty()) {
                    val actualSha = digest.digest().joinToString("") { "%02x".format(it) }
                    if (actualSha != expectedSha) {
                        error("SHA-256 verification failed for $safeName")
                    }
                }
                if (safeName.endsWith(".dmod", ignoreCase = true)) {
                    val report = DmodValidator.validateArchive(tmpFile)
                    if (report.status == DmodValidationStatus.ERROR) {
                        val reason = report.errors.firstOrNull().orEmpty().ifBlank { "Invalid .dmod archive" }
                        error("Mod verification failed: $reason")
                    }
                }
                if (outFile.exists()) outFile.delete()
                if (!tmpFile.renameTo(outFile)) {
                    tmpFile.copyTo(outFile, overwrite = true)
                    tmpFile.delete()
                }
                outFile
            } catch (t: Throwable) {
                runCatching { tmpFile.delete() }
                throw t
            }
        }
    }

    private fun getJson(urlStr: String): String {
        val conn = (URL(urlStr).openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 10_000
            readTimeout = 15_000
            setRequestProperty("User-Agent", USER_AGENT)
            setRequestProperty("Accept", "application/json")
        }
        return try {
            if (conn.responseCode !in 200..299) error("DiamondHUB HTTP ${conn.responseCode}")
            conn.inputStream.bufferedReader().use { it.readText() }
        } finally {
            conn.disconnect()
        }
    }
}
