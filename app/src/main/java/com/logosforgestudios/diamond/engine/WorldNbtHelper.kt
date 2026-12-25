package com.logosforgestudios.diamond.engine

import android.content.Context
import android.net.Uri
import android.os.Build
import android.provider.OpenableColumns
import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.DataInputStream
import java.io.DataOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.attribute.BasicFileAttributes
import java.util.Locale
import java.util.zip.GZIPInputStream
import java.util.zip.GZIPOutputStream
import java.util.zip.ZipInputStream

internal data class WorldLevelMeta(
    val levelName: String? = null,
    val lastPlayedMillis: Long = 0L,
    val gameMode: String = "",
    val versionName: String = "",
)

internal object WorldNbtHelper {
    private const val TAG_END = 0
    private const val TAG_BYTE = 1
    private const val TAG_SHORT = 2
    private const val TAG_INT = 3
    private const val TAG_LONG = 4
    private const val TAG_FLOAT = 5
    private const val TAG_DOUBLE = 6
    private const val TAG_BYTE_ARRAY = 7
    private const val TAG_STRING = 8
    private const val TAG_LIST = 9
    private const val TAG_COMPOUND = 10
    private const val TAG_INT_ARRAY = 11
    private const val TAG_LONG_ARRAY = 12

    fun inspectWorld(folder: File): SavedWorldInfo {
        var bytes = 0L
        var earliestFileMillis = Long.MAX_VALUE
        var latestFileMillis = 0L

        folder.walkTopDown().forEach { f ->
            if (f.isFile) {
                bytes += f.length()
                val lm = f.lastModified()
                if (lm > 0L) {
                    if (lm < earliestFileMillis) earliestFileMillis = lm
                    if (lm > latestFileMillis) latestFileMillis = lm
                }
            }
        }

        val folderCreation = readCreationTimeMillis(folder)
        val createdMillis = listOf(folderCreation, earliestFileMillis, folder.lastModified())
            .filter { it in 1L until Long.MAX_VALUE }
            .minOrNull() ?: 0L

        val levelDat = File(folder, "level.dat")
        val meta = if (levelDat.isFile) readLevelDatMeta(levelDat) else WorldLevelMeta()

        val lastPlayed = when {
            meta.lastPlayedMillis > 0L -> meta.lastPlayedMillis
            levelDat.isFile && levelDat.lastModified() > 0L -> levelDat.lastModified()
            latestFileMillis > 0L -> latestFileMillis
            else -> folder.lastModified()
        }

        val iconFile = listOf(
            File(folder, "icon.png"),
            File(folder, "world_icon.png"),
        ).firstOrNull { it.isFile && it.length() > 0L }

        return SavedWorldInfo(
            folderName = folder.name,
            displayName = meta.levelName?.takeIf { it.isNotBlank() } ?: folder.name,
            sizeMib = bytes.toFloat() / (1024f * 1024f),
            lastModifiedMillis = lastPlayed,
            path = folder.absolutePath,
            iconPath = iconFile?.absolutePath,
            createdMillis = if (createdMillis > 0L && (lastPlayed == 0L || createdMillis <= lastPlayed)) createdMillis else lastPlayed,
            lastPlayedMillis = lastPlayed,
            gameMode = meta.gameMode,
            versionName = meta.versionName,
        )
    }

    private fun readCreationTimeMillis(file: File): Long {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            runCatching {
                val attrs = Files.readAttributes(file.toPath(), BasicFileAttributes::class.java)
                val ct = attrs.creationTime().toMillis()
                if (ct > 0L) return ct
            }
        }
        return file.lastModified()
    }

    private fun readUncompressedNbt(file: File): ByteArray? {
        return runCatching {
            val raw = file.readBytes()
            if (raw.size >= 2 && raw[0] == 0x1f.toByte() && raw[1] == 0x8b.toByte()) {
                GZIPInputStream(ByteArrayInputStream(raw)).use { it.readBytes() }
            } else {
                raw
            }
        }.getOrNull()
    }

    fun readLevelDatMeta(levelDat: File): WorldLevelMeta {
        val raw = readUncompressedNbt(levelDat) ?: return WorldLevelMeta()
        return runCatching {
            val dis = DataInputStream(ByteArrayInputStream(raw))
            val rootType = dis.readUnsignedByte()
            if (rootType != TAG_COMPOUND) return WorldLevelMeta()
            readNbtString(dis) // root name

            var levelName: String? = null
            var lastPlayed = 0L
            var gameType = -1
            var hardcore = false
            var versionName = ""

            while (dis.available() > 0) {
                val type = dis.readUnsignedByte()
                if (type == TAG_END) break
                val name = readNbtString(dis)
                if (type == TAG_COMPOUND && name == "Data") {
                    while (dis.available() > 0) {
                        val childType = dis.readUnsignedByte()
                        if (childType == TAG_END) break
                        val childName = readNbtString(dis)
                        when {
                            childType == TAG_STRING && childName == "LevelName" -> {
                                levelName = readNbtString(dis)
                            }
                            childType == TAG_LONG && childName == "LastPlayed" -> {
                                lastPlayed = dis.readLong()
                            }
                            childType == TAG_INT && childName == "GameType" -> {
                                gameType = dis.readInt()
                            }
                            childType == TAG_BYTE && childName == "hardcore" -> {
                                hardcore = dis.readByte().toInt() != 0
                            }
                            childType == TAG_COMPOUND && childName == "Version" -> {
                                while (dis.available() > 0) {
                                    val vType = dis.readUnsignedByte()
                                    if (vType == TAG_END) break
                                    val vName = readNbtString(dis)
                                    if (vType == TAG_STRING && vName == "Name") {
                                        versionName = readNbtString(dis)
                                    } else {
                                        skipPayload(dis, vType)
                                    }
                                }
                            }
                            else -> skipPayload(dis, childType)
                        }
                    }
                } else {
                    skipPayload(dis, type)
                }
            }

            val modeLabel = when {
                hardcore -> "Hardcore"
                gameType == 0 -> "Survival"
                gameType == 1 -> "Creative"
                gameType == 2 -> "Adventure"
                gameType == 3 -> "Spectator"
                else -> ""
            }
            WorldLevelMeta(
                levelName = levelName,
                lastPlayedMillis = lastPlayed,
                gameMode = modeLabel,
                versionName = versionName,
            )
        }.getOrDefault(WorldLevelMeta())
    }

    /**
     * Losslessly patches the TAG_String "LevelName" inside Data compound of level.dat,
     * preserving every other NBT tag byte-for-byte.
     */
    fun patchLevelName(levelDat: File, newName: String): Boolean {
        if (!levelDat.isFile) return false
        val raw = readUncompressedNbt(levelDat) ?: return false
        val patched = runCatching {
            val out = ByteArrayOutputStream(raw.size + 64)
            val dos = DataOutputStream(out)
            val dis = DataInputStream(ByteArrayInputStream(raw))
            val rootType = dis.readUnsignedByte()
            if (rootType != TAG_COMPOUND) return false
            dos.writeByte(rootType)
            val rootName = readNbtString(dis)
            writeNbtString(dos, rootName)

            var patchedField = false
            while (dis.available() > 0) {
                val type = dis.readUnsignedByte()
                dos.writeByte(type)
                if (type == TAG_END) break
                val name = readNbtString(dis)
                writeNbtString(dos, name)
                if (type == TAG_COMPOUND && name == "Data") {
                    while (dis.available() > 0) {
                        val childType = dis.readUnsignedByte()
                        dos.writeByte(childType)
                        if (childType == TAG_END) break
                        val childName = readNbtString(dis)
                        writeNbtString(dos, childName)
                        if (childType == TAG_STRING && childName == "LevelName") {
                            readNbtString(dis) // discard old value
                            writeNbtString(dos, newName)
                            patchedField = true
                        } else {
                            copyPayload(dis, dos, childType)
                        }
                    }
                } else {
                    copyPayload(dis, dos, type)
                }
            }
            if (!patchedField) return false
            out.toByteArray()
        }.getOrNull() ?: return false

        return runCatching {
            val tmp = File(levelDat.parentFile, "level.dat.tmp")
            GZIPOutputStream(BufferedOutputStream(FileOutputStream(tmp))).use { gz ->
                gz.write(patched)
            }
            if (tmp.isFile && tmp.length() > 0L) {
                if (levelDat.exists()) levelDat.delete()
                tmp.renameTo(levelDat)
            } else {
                tmp.delete()
                false
            }
        }.getOrDefault(false)
    }

    fun sanitizeWorldFolderName(raw: String): String {
        val cleaned = raw.trim()
            .replace(Regex("[\\\\/:*?\"<>|]"), "_")
            .replace(Regex("\\s+"), " ")
            .trim('.', ' ')
        return cleaned.ifEmpty { "World" }.take(48)
    }

    fun uniqueTargetFolder(savesDir: File, desiredName: String): File {
        val base = sanitizeWorldFolderName(desiredName)
        var candidate = File(savesDir, base)
        var idx = 2
        while (candidate.exists()) {
            candidate = File(savesDir, "$base ($idx)")
            idx++
        }
        return candidate
    }

    fun importWorldFromZip(context: Context, uri: Uri, savesDir: File): Result<String> {
        return runCatching {
            savesDir.mkdirs()
            val displayFileName = resolveDisplayName(context, uri)
            val fallbackName = displayFileName
                .substringBeforeLast('.', displayFileName)
                .ifBlank { "Imported World" }

            val stagingDir = File(savesDir, ".import_tmp_${System.currentTimeMillis()}")
            stagingDir.mkdirs()
            try {
                val stagingCanon = stagingDir.canonicalPath
                var extractedFiles = 0
                context.contentResolver.openInputStream(uri)?.use { rawIn ->
                    ZipInputStream(BufferedInputStream(rawIn)).use { zis ->
                        val buffer = ByteArray(16 * 1024)
                        while (true) {
                            val entry = zis.nextEntry ?: break
                            val entryName = entry.name.replace('\\', '/').trimStart('/')
                            if (entryName.isEmpty() || entryName.startsWith("__MACOSX/") || entryName.contains("/__MACOSX/")) {
                                zis.closeEntry()
                                continue
                            }
                            val outFile = File(stagingDir, entryName)
                            val outCanon = outFile.canonicalPath
                            if (outCanon != stagingCanon && !outCanon.startsWith("$stagingCanon/")) {
                                zis.closeEntry()
                                continue
                            }
                            if (entry.isDirectory) {
                                outFile.mkdirs()
                            } else {
                                outFile.parentFile?.mkdirs()
                                BufferedOutputStream(FileOutputStream(outFile)).use { bos ->
                                    while (true) {
                                        val read = zis.read(buffer)
                                        if (read <= 0) break
                                        bos.write(buffer, 0, read)
                                    }
                                }
                                extractedFiles++
                            }
                            zis.closeEntry()
                        }
                    }
                } ?: error("Could not read selected world archive")

                if (extractedFiles == 0) {
                    error("Archive is empty or not a valid ZIP/MCWORLD file")
                }

                // Locate the actual world root containing level.dat (or region/ or db/)
                val worldRoot = findWorldRootDir(stagingDir)
                    ?: error("No Minecraft world (level.dat) found inside archive")

                val meta = File(worldRoot, "level.dat").takeIf { it.isFile }?.let { readLevelDatMeta(it) }
                val desiredFolderName = when {
                    worldRoot != stagingDir && worldRoot.name.isNotBlank() && !worldRoot.name.equals("saves", ignoreCase = true) -> worldRoot.name
                    !meta?.levelName.isNullOrBlank() -> meta!!.levelName!!
                    else -> fallbackName
                }

                val targetDir = uniqueTargetFolder(savesDir, desiredFolderName)
                if (!worldRoot.renameTo(targetDir)) {
                    worldRoot.copyRecursively(targetDir, overwrite = true)
                }

                val finalName = meta?.levelName?.takeIf { it.isNotBlank() } ?: targetDir.name
                finalName
            } finally {
                runCatching { stagingDir.deleteRecursively() }
            }
        }
    }

    private fun findWorldRootDir(stagingDir: File): File? {
        if (isWorldRoot(stagingDir)) return stagingDir
        val queue = ArrayDeque<Pair<File, Int>>()
        queue.add(stagingDir to 0)
        while (queue.isNotEmpty()) {
            val (dir, depth) = queue.removeFirst()
            if (depth > 3) continue
            val children = dir.listFiles { f -> f.isDirectory && !f.name.startsWith(".") } ?: continue
            for (child in children) {
                if (isWorldRoot(child)) return child
                queue.add(child to (depth + 1))
            }
        }
        return null
    }

    private fun isWorldRoot(dir: File): Boolean {
        return File(dir, "level.dat").isFile ||
            File(dir, "region").isDirectory ||
            File(dir, "db").isDirectory
    }

    private fun resolveDisplayName(context: Context, uri: Uri): String {
        runCatching {
            context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) {
                        val name = c.getString(idx)
                        if (!name.isNullOrBlank()) return name
                    }
                }
            }
        }
        return uri.lastPathSegment?.substringAfterLast('/')?.ifBlank { "Imported World" } ?: "Imported World"
    }

    private fun readNbtString(dis: DataInputStream): String {
        val len = dis.readUnsignedShort()
        val buf = ByteArray(len)
        dis.readFully(buf)
        return String(buf, StandardCharsets.UTF_8)
    }

    private fun writeNbtString(dos: DataOutputStream, value: String) {
        val bytes = value.toByteArray(StandardCharsets.UTF_8)
        dos.writeShort(bytes.size)
        dos.write(bytes)
    }

    private fun skipPayload(dis: DataInputStream, type: Int) {
        when (type) {
            TAG_BYTE -> dis.skipBytes(1)
            TAG_SHORT -> dis.skipBytes(2)
            TAG_INT, TAG_FLOAT -> dis.skipBytes(4)
            TAG_LONG, TAG_DOUBLE -> dis.skipBytes(8)
            TAG_BYTE_ARRAY -> {
                val n = dis.readInt().coerceAtLeast(0)
                skipFully(dis, n.toLong())
            }
            TAG_STRING -> {
                val n = dis.readUnsignedShort()
                skipFully(dis, n.toLong())
            }
            TAG_LIST -> {
                val elemType = dis.readUnsignedByte()
                val n = dis.readInt().coerceAtLeast(0)
                for (i in 0 until n) skipPayload(dis, elemType)
            }
            TAG_COMPOUND -> {
                while (dis.available() > 0) {
                    val t = dis.readUnsignedByte()
                    if (t == TAG_END) break
                    val nameLen = dis.readUnsignedShort()
                    skipFully(dis, nameLen.toLong())
                    skipPayload(dis, t)
                }
            }
            TAG_INT_ARRAY -> {
                val n = dis.readInt().coerceAtLeast(0)
                skipFully(dis, n.toLong() * 4L)
            }
            TAG_LONG_ARRAY -> {
                val n = dis.readInt().coerceAtLeast(0)
                skipFully(dis, n.toLong() * 8L)
            }
        }
    }

    private fun copyPayload(dis: DataInputStream, dos: DataOutputStream, type: Int) {
        when (type) {
            TAG_BYTE -> dos.writeByte(dis.readByte().toInt())
            TAG_SHORT -> dos.writeShort(dis.readShort().toInt())
            TAG_INT, TAG_FLOAT -> dos.writeInt(dis.readInt())
            TAG_LONG, TAG_DOUBLE -> dos.writeLong(dis.readLong())
            TAG_BYTE_ARRAY -> {
                val n = dis.readInt().coerceAtLeast(0)
                dos.writeInt(n)
                copyBytes(dis, dos, n)
            }
            TAG_STRING -> {
                val n = dis.readUnsignedShort()
                dos.writeShort(n)
                copyBytes(dis, dos, n)
            }
            TAG_LIST -> {
                val elemType = dis.readUnsignedByte()
                val n = dis.readInt().coerceAtLeast(0)
                dos.writeByte(elemType)
                dos.writeInt(n)
                for (i in 0 until n) copyPayload(dis, dos, elemType)
            }
            TAG_COMPOUND -> {
                while (dis.available() > 0) {
                    val t = dis.readUnsignedByte()
                    dos.writeByte(t)
                    if (t == TAG_END) break
                    val name = readNbtString(dis)
                    writeNbtString(dos, name)
                    copyPayload(dis, dos, t)
                }
            }
            TAG_INT_ARRAY -> {
                val n = dis.readInt().coerceAtLeast(0)
                dos.writeInt(n)
                copyBytes(dis, dos, n * 4)
            }
            TAG_LONG_ARRAY -> {
                val n = dis.readInt().coerceAtLeast(0)
                dos.writeInt(n)
                copyBytes(dis, dos, n * 8)
            }
        }
    }

    private fun skipFully(dis: DataInputStream, count: Long) {
        var remaining = count
        while (remaining > 0L) {
            val skipped = dis.skip(remaining)
            if (skipped <= 0L) {
                if (dis.read() == -1) break
                remaining--
            } else {
                remaining -= skipped
            }
        }
    }

    private fun copyBytes(dis: DataInputStream, dos: DataOutputStream, count: Int) {
        val buf = ByteArray(minOf(count, 8192))
        var remaining = count
        while (remaining > 0) {
            val toRead = minOf(remaining, buf.size)
            dis.readFully(buf, 0, toRead)
            dos.write(buf, 0, toRead)
            remaining -= toRead
        }
    }
}
