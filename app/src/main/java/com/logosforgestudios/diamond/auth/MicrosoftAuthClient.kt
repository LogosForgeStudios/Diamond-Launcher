package com.logosforgestudios.diamond.auth

import com.logosforgestudios.diamond.BuildConfig
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import java.nio.charset.StandardCharsets

data class DeviceCodeResponse(
    val userCode: String,
    val deviceCode: String,
    val verificationUri: String,
    val verificationUriComplete: String = "",
    val intervalSeconds: Int,
    val expiresInSeconds: Int,
)

sealed class DevicePollResult {
    data object Pending : DevicePollResult()
    data class Success(val accessToken: String, val refreshToken: String) : DevicePollResult()
    data class Error(val message: String) : DevicePollResult()
}

data class RefreshedMsToken(
    val accessToken: String,
    val refreshToken: String,
    val usedAzureAppId: Boolean,
)

data class MinecraftCapeInfo(
    val id: String,
    val state: String,
    val url: String,
    val alias: String,
)

data class MinecraftProfileResult(
    val uuid: String,
    val dashedUuid: String,
    val name: String,
    val xuid: String,
    val accessToken: String,
    val refreshToken: String,
    val skinUrl: String,
    val skinModel: String,
    val capes: List<MinecraftCapeInfo>,
)

object MicrosoftAuthClient {
    private const val FALLBACK_LIVE_CLIENT_ID = "00000000441cc96b"
    private const val AZURE_SCOPE = "XboxLive.signin offline_access"
    private const val LIVE_SCOPE = "service::user.auth.xboxlive.com::MBI_SSL"
    private const val AZURE_DEVICE_CODE_URL = "https:" + "/" + "/login.microsoftonline.com/consumers/oauth2/v2.0/devicecode"
    private const val AZURE_TOKEN_URL = "https:" + "/" + "/login.microsoftonline.com/consumers/oauth2/v2.0/token"
    private const val LIVE_CONNECT_URL = "https:" + "/" + "/login.live.com/oauth20_connect.srf"
    private const val LIVE_TOKEN_URL = "https:" + "/" + "/login.live.com/oauth20_token.srf"
    private const val XBL_AUTH_URL = "https:" + "/" + "/user.auth.xboxlive.com/user/authenticate"
    private const val XSTS_AUTH_URL = "https:" + "/" + "/xsts.auth.xboxlive.com/xsts/authorize"
    private const val MC_LOGIN_URL = "https:" + "/" + "/api.minecraftservices.com/authentication/login_with_xbox"
    private const val MC_PROFILE_URL = "https:" + "/" + "/api.minecraftservices.com/minecraft/profile"

    @Volatile
    private var azureAppRejectedByMojang = false

    fun isUsingApprovedAzureAppId(): Boolean =
        BuildConfig.MICROSOFT_AZURE_APP_APPROVED &&
            !azureAppRejectedByMojang &&
            BuildConfig.MICROSOFT_CLIENT_ID.trim().isNotEmpty()

    private fun activeClientId(): String =
        if (isUsingApprovedAzureAppId()) BuildConfig.MICROSOFT_CLIENT_ID.trim() else FALLBACK_LIVE_CLIENT_ID

    suspend fun requestDeviceCode(): Result<DeviceCodeResponse> = withContext(Dispatchers.IO) {
        runCatching {
            val useAzure = isUsingApprovedAzureAppId()
            val url = if (useAzure) AZURE_DEVICE_CODE_URL else LIVE_CONNECT_URL
            val form = if (useAzure) {
                "client_id=${enc(activeClientId())}&scope=${enc(AZURE_SCOPE)}"
            } else {
                "client_id=${enc(FALLBACK_LIVE_CLIENT_ID)}&scope=${enc(LIVE_SCOPE)}&response_type=device_code"
            }
            val (code, body) = postForm(url, form)
            if (code !in 200..299) {
                throw IllegalStateException("Microsoft device code error ($code): ${body.take(180)}")
            }
            val json = JSONObject(body)
            val defaultUri = if (useAzure) {
                "https:" + "/" + "/microsoft.com/devicelogin"
            } else {
                "https:" + "/" + "/www.microsoft.com/link"
            }
            DeviceCodeResponse(
                userCode = json.getString("user_code"),
                deviceCode = json.getString("device_code"),
                verificationUri = json.optString("verification_uri", defaultUri),
                verificationUriComplete = json.optString("verification_uri_complete", ""),
                intervalSeconds = json.optInt("interval", 5).coerceIn(3, 15),
                expiresInSeconds = json.optInt("expires_in", 900),
            )
        }
    }

    suspend fun pollDeviceCodeToken(deviceCode: String): DevicePollResult = withContext(Dispatchers.IO) {
        runCatching {
            val useAzure = isUsingApprovedAzureAppId()
            val cid = activeClientId()
            val url = if (useAzure) AZURE_TOKEN_URL else "$LIVE_TOKEN_URL?client_id=${enc(cid)}"
            val form = "grant_type=${enc("urn:ietf:params:oauth:grant-type:device_code")}" +
                "&client_id=${enc(cid)}" +
                "&device_code=${enc(deviceCode)}"
            val (code, body) = postForm(url, form)
            val json = runCatching { JSONObject(body) }.getOrNull()
            if (code in 200..299 && json != null && json.has("access_token")) {
                DevicePollResult.Success(
                    accessToken = json.getString("access_token"),
                    refreshToken = json.optString("refresh_token", ""),
                )
            } else {
                val err = json?.optString("error", "").orEmpty()
                when (err) {
                    "authorization_pending", "slow_down" -> DevicePollResult.Pending
                    "expired_token" -> DevicePollResult.Error("Sign-in code expired. Request a new code.")
                    "authorization_declined" -> DevicePollResult.Error("Sign-in was declined.")
                    else -> DevicePollResult.Error(
                        json?.optString("error_description", "Sign-in failed ($code)")
                            ?: "Sign-in failed ($code)",
                    )
                }
            }
        }.getOrElse { DevicePollResult.Error(it.message ?: "Network error while polling Microsoft") }
    }

    suspend fun refreshMicrosoftToken(refreshToken: String): Result<RefreshedMsToken> = withContext(Dispatchers.IO) {
        runCatching {
            val useAzure = isUsingApprovedAzureAppId()
            val primaryUrl = if (useAzure) AZURE_TOKEN_URL else LIVE_TOKEN_URL
            val primaryScope = if (useAzure) AZURE_SCOPE else LIVE_SCOPE
            val primaryForm = "grant_type=refresh_token" +
                "&client_id=${enc(activeClientId())}" +
                "&refresh_token=${enc(refreshToken)}" +
                "&scope=${enc(primaryScope)}"
            val (code, body) = postForm(primaryUrl, primaryForm)
            if (code in 200..299) {
                val json = JSONObject(body)
                return@runCatching RefreshedMsToken(
                    accessToken = json.getString("access_token"),
                    refreshToken = json.optString("refresh_token", refreshToken),
                    usedAzureAppId = useAzure,
                )
            }
            // Fallback for legacy refresh tokens issued under FALLBACK_LIVE_CLIENT_ID
            // before the approved Azure Entra AppID was configured.
            if (useAzure) {
                val legacyForm = "grant_type=refresh_token" +
                    "&client_id=${enc(FALLBACK_LIVE_CLIENT_ID)}" +
                    "&refresh_token=${enc(refreshToken)}" +
                    "&scope=${enc(LIVE_SCOPE)}"
                val (legacyCode, legacyBody) = postForm(LIVE_TOKEN_URL, legacyForm)
                if (legacyCode in 200..299) {
                    val json = JSONObject(legacyBody)
                    return@runCatching RefreshedMsToken(
                        accessToken = json.getString("access_token"),
                        refreshToken = json.optString("refresh_token", refreshToken),
                        usedAzureAppId = false,
                    )
                }
            }
            throw IllegalStateException("Token refresh failed ($code)")
        }
    }

    suspend fun downloadImageToFile(imageUrl: String, outFile: File): Result<File> = withContext(Dispatchers.IO) {
        runCatching {
            val cleanUrl = imageUrl.trim().replace("http:" + "/" + "/", "https:" + "/" + "/")
            if (cleanUrl.isBlank()) throw IllegalArgumentException("Empty image URL")
            val conn = (URL(cleanUrl).openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                connectTimeout = 15_000
                readTimeout = 20_000
                instanceFollowRedirects = true
            }
            val code = conn.responseCode
            if (code !in 200..299) {
                conn.disconnect()
                throw IllegalStateException("Image download failed ($code)")
            }
            val bytes = conn.inputStream.use { it.readBytes() }
            conn.disconnect()
            if (bytes.size < 64) throw IllegalStateException("Downloaded skin file was empty")
            outFile.parentFile?.mkdirs()
            outFile.writeBytes(bytes)
            outFile
        }
    }

    suspend fun completeMinecraftLogin(
        msAccessToken: String,
        msRefreshToken: String,
        useAzureRpsPrefix: Boolean = isUsingApprovedAzureAppId(),
    ): Result<MinecraftProfileResult> = withContext(Dispatchers.IO) {
        runCatching {
            // Approved Azure Entra apps require "d=<token>"; the Live Nintendo Switch
            // client (00000000441cc96b) expects the bare access token (fallback to "t=" if needed).
            val ticketCandidates = if (useAzureRpsPrefix) {
                listOf("d=$msAccessToken")
            } else {
                listOf(msAccessToken, "t=$msAccessToken")
            }
            var xblCode = 0
            var xblBody = ""
            for (ticket in ticketCandidates) {
                val xblPayload = JSONObject().apply {
                    put(
                        "Properties",
                        JSONObject().apply {
                            put("AuthMethod", "RPS")
                            put("SiteName", "user.auth.xboxlive.com")
                            put("RpsTicket", ticket)
                        },
                    )
                    put("RelyingParty", "http:" + "/" + "/auth.xboxlive.com")
                    put("TokenType", "JWT")
                }
                val res = postJson(XBL_AUTH_URL, xblPayload.toString(), extraHeaders = mapOf("x-xbl-contract-version" to "1"))
                xblCode = res.first
                xblBody = res.second
                if (xblCode in 200..299) break
            }
            if (xblCode !in 200..299) {
                val detail = xblBody.trim().take(160)
                val suffix = if (detail.isNotEmpty()) ": $detail" else ""
                throw IllegalStateException("Xbox Live auth failed ($xblCode)$suffix")
            }
            val xblJson = JSONObject(xblBody)
            val xblToken = xblJson.getString("Token")
            val uhs = xblJson.getJSONObject("DisplayClaims").getJSONArray("xui").getJSONObject(0).getString("uhs")

            val xstsPayload = JSONObject().apply {
                put(
                    "Properties",
                    JSONObject().apply {
                        put("SandboxId", "RETAIL")
                        put("UserTokens", JSONArray().put(xblToken))
                    },
                )
                put("RelyingParty", "rp:" + "/" + "/api.minecraftservices.com/")
                put("TokenType", "JWT")
            }
            val (xstsCode, xstsBody) = postJson(XSTS_AUTH_URL, xstsPayload.toString(), extraHeaders = mapOf("x-xbl-contract-version" to "1"))
            if (xstsCode !in 200..299) {
                val xErr = runCatching { JSONObject(xstsBody).optLong("XErr", 0L) }.getOrDefault(0L)
                val reason = when (xErr) {
                    2148916233L -> "This Microsoft account has no Xbox profile yet. Create one at xbox.com first."
                    2148916235L -> "Xbox Live is not available in this region."
                    2148916236L, 2148916237L -> "This account requires adult age verification on xbox.com."
                    2148916238L -> "Child account must be added to a Microsoft Family group."
                    else -> "XSTS auth failed ($xstsCode)"
                }
                throw IllegalStateException(reason)
            }
            val xstsJson = JSONObject(xstsBody)
            val xstsToken = xstsJson.getString("Token")
            val xuid = runCatching {
                xstsJson.getJSONObject("DisplayClaims").getJSONArray("xui").getJSONObject(0).optString("xid", "")
            }.getOrDefault("")

            val mcPayload = JSONObject().apply {
                put("identityToken", "XBL3.0 x=$uhs;$xstsToken")
            }
            val (mcCode, mcBody) = postJson(MC_LOGIN_URL, mcPayload.toString())
            if (mcCode == 403 && useAzureRpsPrefix) {
                azureAppRejectedByMojang = true
                throw IllegalStateException(
                    "Mojang has not allowlisted this Azure AppID yet (403). Tap Retry to sign in with the standard Microsoft flow.",
                )
            }
            if (mcCode !in 200..299) {
                val detail = mcBody.trim().take(160)
                val suffix = if (detail.isNotEmpty()) ": $detail" else ""
                throw IllegalStateException("Minecraft Xbox login failed ($mcCode)$suffix")
            }
            val mcAccessToken = JSONObject(mcBody).getString("access_token")
            fetchProfile(mcAccessToken, msRefreshToken, xuid).getOrThrow()
        }
    }

    suspend fun fetchProfile(
        mcAccessToken: String,
        msRefreshToken: String,
        xuid: String = "",
    ): Result<MinecraftProfileResult> = withContext(Dispatchers.IO) {
        runCatching {
            val (profCode, profBody) = getAuth(MC_PROFILE_URL, mcAccessToken)
            if (profCode == 404) {
                throw IllegalStateException("This Microsoft account does not own Minecraft: Java Edition.")
            }
            if (profCode !in 200..299) {
                throw IllegalStateException("Could not load Minecraft profile ($profCode)")
            }
            val prof = JSONObject(profBody)
            val rawId = prof.getString("id").replace("-", "")
            val dashed = if (rawId.length == 32) {
                "${rawId.substring(0, 8)}-${rawId.substring(8, 12)}-${rawId.substring(12, 16)}-${rawId.substring(16, 20)}-${rawId.substring(20)}"
            } else {
                rawId
            }
            val name = prof.getString("name")
            var skinUrl = ""
            var skinModel = "Classic (Steve)"
            val skinsArr = prof.optJSONArray("skins")
            if (skinsArr != null) {
                for (i in 0 until skinsArr.length()) {
                    val s = skinsArr.optJSONObject(i) ?: continue
                    if (s.optString("state").equals("ACTIVE", ignoreCase = true) || skinUrl.isBlank()) {
                        skinUrl = s.optString("url", "").replace("http:" + "/" + "/", "https:" + "/" + "/")
                        val variant = s.optString("variant", "CLASSIC")
                        skinModel = if (variant.equals("SLIM", ignoreCase = true)) "Slim (Alex)" else "Classic (Steve)"
                    }
                }
            }
            val capes = mutableListOf<MinecraftCapeInfo>()
            val capesArr = prof.optJSONArray("capes")
            if (capesArr != null) {
                for (i in 0 until capesArr.length()) {
                    val c = capesArr.optJSONObject(i) ?: continue
                    capes.add(
                        MinecraftCapeInfo(
                            id = c.optString("id", ""),
                            state = c.optString("state", "INACTIVE"),
                            url = c.optString("url", "").replace("http:" + "/" + "/", "https:" + "/" + "/"),
                            alias = c.optString("alias", "Cape"),
                        ),
                    )
                }
            }
            MinecraftProfileResult(
                uuid = rawId,
                dashedUuid = dashed,
                name = name,
                xuid = xuid,
                accessToken = mcAccessToken,
                refreshToken = msRefreshToken,
                skinUrl = skinUrl,
                skinModel = skinModel,
                capes = capes,
            )
        }
    }

    suspend fun uploadSkin(
        mcAccessToken: String,
        skinFile: File,
        slimModel: Boolean,
    ): Result<Unit> = withContext(Dispatchers.IO) {
        runCatching {
            val boundary = "----DiamondLauncherBoundary${System.currentTimeMillis()}"
            val variant = if (slimModel) "slim" else "classic"
            val out = ByteArrayOutputStream()
            fun writeStr(s: String) = out.write(s.toByteArray(StandardCharsets.UTF_8))
            writeStr("--$boundary\r\n")
            writeStr("Content-Disposition: form-data; name=\"variant\"\r\n\r\n")
            writeStr("$variant\r\n")
            writeStr("--$boundary\r\n")
            writeStr("Content-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\n")
            writeStr("Content-Type: image/png\r\n\r\n")
            out.write(skinFile.readBytes())
            writeStr("\r\n--$boundary--\r\n")

            val conn = (URL("https:" + "/" + "/api.minecraftservices.com/minecraft/profile/skins").openConnection() as HttpURLConnection).apply {
                requestMethod = "POST"
                doOutput = true
                connectTimeout = 15000
                readTimeout = 20000
                setRequestProperty("Authorization", "Bearer $mcAccessToken")
                setRequestProperty("Content-Type", "multipart/form-data; boundary=$boundary")
            }
            try {
                conn.outputStream.use { it.write(out.toByteArray()) }
                val code = conn.responseCode
                if (code !in 200..299) {
                    val err = readStream(conn)
                    throw IllegalStateException("Skin upload failed ($code): ${err.take(140)}")
                }
            } finally {
                conn.disconnect()
            }
        }
    }

    suspend fun setActiveCape(mcAccessToken: String, capeId: String?): Result<Unit> = withContext(Dispatchers.IO) {
        runCatching {
            val conn = (URL("https:" + "/" + "/api.minecraftservices.com/minecraft/profile/capes/active").openConnection() as HttpURLConnection).apply {
                connectTimeout = 12000
                readTimeout = 15000
                setRequestProperty("Authorization", "Bearer $mcAccessToken")
                if (capeId.isNullOrBlank()) {
                    requestMethod = "DELETE"
                } else {
                    requestMethod = "PUT"
                    doOutput = true
                    setRequestProperty("Content-Type", "application/json")
                }
            }
            try {
                if (!capeId.isNullOrBlank()) {
                    val body = JSONObject().put("capeId", capeId).toString()
                    conn.outputStream.use { it.write(body.toByteArray(StandardCharsets.UTF_8)) }
                }
                val code = conn.responseCode
                if (code !in 200..299) {
                    throw IllegalStateException("Cape update failed ($code)")
                }
            } finally {
                conn.disconnect()
            }
        }
    }

    suspend fun changeProfileName(mcAccessToken: String, newName: String): Result<Unit> = withContext(Dispatchers.IO) {
        runCatching {
            val clean = newName.trim()
            val conn = (URL("https:" + "/" + "/api.minecraftservices.com/minecraft/profile/name/${enc(clean)}").openConnection() as HttpURLConnection).apply {
                requestMethod = "PUT"
                connectTimeout = 12000
                readTimeout = 15000
                setRequestProperty("Authorization", "Bearer $mcAccessToken")
            }
            try {
                val code = conn.responseCode
                if (code !in 200..299) {
                    val msg = when (code) {
                        400 -> "Invalid username format."
                        403 -> "Username is already taken or 30-day cooldown active."
                        401 -> "Session expired. Sign in with Microsoft again."
                        else -> "Rename failed ($code)"
                    }
                    throw IllegalStateException(msg)
                }
            } finally {
                conn.disconnect()
            }
        }
    }

    fun capesToJson(capes: List<MinecraftCapeInfo>): String {
        val arr = JSONArray()
        capes.forEach { c ->
            arr.put(
                JSONObject().apply {
                    put("id", c.id)
                    put("state", c.state)
                    put("url", c.url)
                    put("alias", c.alias)
                },
            )
        }
        return arr.toString()
    }

    fun parseCapesJson(raw: String): List<MinecraftCapeInfo> {
        if (raw.isBlank()) return emptyList()
        return runCatching {
            val arr = JSONArray(raw)
            buildList {
                for (i in 0 until arr.length()) {
                    val o = arr.optJSONObject(i) ?: continue
                    add(
                        MinecraftCapeInfo(
                            id = o.optString("id", ""),
                            state = o.optString("state", "INACTIVE"),
                            url = o.optString("url", ""),
                            alias = o.optString("alias", "Cape"),
                        ),
                    )
                }
            }
        }.getOrDefault(emptyList())
    }

    private fun enc(s: String): String = URLEncoder.encode(s, "UTF-8")

    private fun postForm(url: String, formBody: String): Pair<Int, String> {
        val conn = (URL(url).openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            doOutput = true
            connectTimeout = 12000
            readTimeout = 15000
            setRequestProperty("Content-Type", "application/x-www-form-urlencoded")
            setRequestProperty("Accept", "application/json")
        }
        return try {
            conn.outputStream.use { it.write(formBody.toByteArray(StandardCharsets.UTF_8)) }
            conn.responseCode to readStream(conn)
        } finally {
            conn.disconnect()
        }
    }

    private fun postJson(
        url: String,
        jsonBody: String,
        extraHeaders: Map<String, String> = emptyMap(),
    ): Pair<Int, String> {
        val conn = (URL(url).openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            doOutput = true
            connectTimeout = 12000
            readTimeout = 15000
            setRequestProperty("Content-Type", "application/json")
            setRequestProperty("Accept", "application/json")
            extraHeaders.forEach { (k, v) -> setRequestProperty(k, v) }
        }
        return try {
            conn.outputStream.use { it.write(jsonBody.toByteArray(StandardCharsets.UTF_8)) }
            conn.responseCode to readStream(conn)
        } finally {
            conn.disconnect()
        }
    }

    private fun getAuth(url: String, token: String): Pair<Int, String> {
        val conn = (URL(url).openConnection() as HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 12000
            readTimeout = 15000
            setRequestProperty("Authorization", "Bearer $token")
            setRequestProperty("Accept", "application/json")
        }
        return try {
            conn.responseCode to readStream(conn)
        } finally {
            conn.disconnect()
        }
    }

    private fun readStream(conn: HttpURLConnection): String {
        val stream = if (conn.responseCode in 200..299) conn.inputStream else conn.errorStream
        return stream?.bufferedReader(StandardCharsets.UTF_8)?.use { it.readText() }.orEmpty()
    }
}
