package com.logosforgestudios.diamond.engine

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONObject
import java.io.File
import java.nio.charset.StandardCharsets
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Android Keystore-backed encrypted token vault stored in private internal storage
 * (`context.filesDir/diamond_secure_tokens.enc`).
 *
 * Microsoft refresh tokens and Minecraft access tokens are NEVER stored in plaintext
 * in `accounts.json` or `launcher_profiles.json` on external storage.
 */
internal class SecretTokenStore(context: Context) {

    data class AccountTokens(
        val accessToken: String = "0",
        val refreshToken: String = "",
    )

    private val appContext = context.applicationContext
    private val vaultFile = File(appContext.filesDir, VAULT_FILE_NAME)

    fun vaultStamp(): String = computeVaultStamp()

    fun get(uuid: String): AccountTokens {
        val key = normalizeUuid(uuid)
        if (key.isBlank()) return AccountTokens()
        synchronized(vaultLock) {
            return loadMapLocked()[key] ?: AccountTokens()
        }
    }

    fun put(uuid: String, accessToken: String, refreshToken: String) {
        val key = normalizeUuid(uuid)
        if (key.isBlank()) return
        synchronized(vaultLock) {
            val map = loadMapLocked()
            val hasSecret = (accessToken.isNotBlank() && accessToken != "0") || refreshToken.isNotBlank()
            if (hasSecret) {
                map[key] = AccountTokens(accessToken = accessToken, refreshToken = refreshToken)
            } else {
                map.remove(key)
            }
            persistMapLocked(map)
        }
    }

    fun remove(uuid: String) {
        val key = normalizeUuid(uuid)
        if (key.isBlank()) return
        synchronized(vaultLock) {
            val map = loadMapLocked()
            if (map.remove(key) != null) {
                persistMapLocked(map)
            }
        }
    }

    fun pruneExcept(validUuids: Set<String>) {
        val normalized = validUuids.map(::normalizeUuid).toSet()
        synchronized(vaultLock) {
            val map = loadMapLocked()
            val before = map.size
            map.keys.retainAll(normalized)
            if (map.size != before) {
                persistMapLocked(map)
            }
        }
    }

    private fun normalizeUuid(uuid: String): String = uuid.replace("-", "").trim().lowercase()

    private fun computeVaultStamp(): String {
        val exists = vaultFile.isFile
        val mtime = if (exists) vaultFile.lastModified() else 0L
        val len = if (exists) vaultFile.length() else 0L
        return "$exists:$mtime:$len"
    }

    private fun loadMapLocked(): MutableMap<String, AccountTokens> {
        val currentStamp = computeVaultStamp()
        val cached = sharedCache
        if (cached != null && sharedVaultStamp == currentStamp) {
            return cached
        }
        val result = mutableMapOf<String, AccountTokens>()
        if (vaultFile.isFile) {
            runCatching {
                val payload = JSONObject(vaultFile.readText(StandardCharsets.UTF_8))
                val iv = Base64.decode(payload.getString("iv"), Base64.NO_WRAP)
                val ct = Base64.decode(payload.getString("ct"), Base64.NO_WRAP)
                val cipher = Cipher.getInstance(TRANSFORMATION)
                cipher.init(Cipher.DECRYPT_MODE, getOrCreateSecretKey(), GCMParameterSpec(GCM_TAG_BITS, iv))
                val plain = String(cipher.doFinal(ct), StandardCharsets.UTF_8)
                val root = JSONObject(plain)
                val keys = root.keys()
                while (keys.hasNext()) {
                    val uuid = keys.next()
                    val entry = root.optJSONObject(uuid) ?: continue
                    result[uuid] = AccountTokens(
                        accessToken = entry.optString("access_token", "0"),
                        refreshToken = entry.optString("refresh_token", ""),
                    )
                }
            }
        }
        sharedCache = result
        sharedVaultStamp = currentStamp
        return result
    }

    private fun persistMapLocked(map: MutableMap<String, AccountTokens>) {
        runCatching {
            val root = JSONObject()
            for ((uuid, tokens) in map) {
                root.put(
                    uuid,
                    JSONObject().apply {
                        put("access_token", tokens.accessToken)
                        put("refresh_token", tokens.refreshToken)
                    },
                )
            }
            val plainBytes = root.toString().toByteArray(StandardCharsets.UTF_8)
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, getOrCreateSecretKey())
            val encrypted = cipher.doFinal(plainBytes)
            val envelope = JSONObject().apply {
                put("v", 1)
                put("iv", Base64.encodeToString(cipher.iv, Base64.NO_WRAP))
                put("ct", Base64.encodeToString(encrypted, Base64.NO_WRAP))
            }
            val tmp = File(vaultFile.parentFile, "$VAULT_FILE_NAME.tmp")
            tmp.writeText(envelope.toString(), StandardCharsets.UTF_8)
            tmp.setReadable(false, false)
            tmp.setReadable(true, true)
            tmp.setWritable(false, false)
            tmp.setWritable(true, true)
            if (!tmp.renameTo(vaultFile)) {
                vaultFile.writeText(envelope.toString(), StandardCharsets.UTF_8)
                tmp.delete()
            }
            sharedCache = map
            sharedVaultStamp = computeVaultStamp()
        }
    }

    private fun getOrCreateSecretKey(): SecretKey {
        val keyStore = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
        val existing = keyStore.getKey(KEY_ALIAS, null) as? SecretKey
        if (existing != null) return existing
        val keyGenerator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
        val spec = KeyGenParameterSpec.Builder(
            KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        keyGenerator.init(spec)
        return keyGenerator.generateKey()
    }

    companion object {
        private const val ANDROID_KEYSTORE = "AndroidKeyStore"
        private const val KEY_ALIAS = "diamond_launcher_token_key_v1"
        private const val TRANSFORMATION = "AES/GCM/NoPadding"
        private const val GCM_TAG_BITS = 128
        private const val VAULT_FILE_NAME = "diamond_secure_tokens.enc"

        private val vaultLock = Any()

        @Volatile
        private var sharedCache: MutableMap<String, AccountTokens>? = null

        @Volatile
        private var sharedVaultStamp: String? = null
    }
}
