package com.logosforgestudios.diamond.storage

import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.DocumentsContract.Root
import android.provider.DocumentsProvider
import android.webkit.MimeTypeMap
import com.logosforgestudios.diamond.R
import com.logosforgestudios.diamond.controls.TouchControlsManager
import com.logosforgestudios.diamond.engine.DiamondGameVersion
import com.logosforgestudios.diamond.engine.HorizonEngine
import org.json.JSONObject
import java.io.File
import java.io.FileNotFoundException
import java.nio.charset.StandardCharsets

class DiamondStorageProvider : DocumentsProvider() {

    companion object {
        const val ROOT_ID = "diamond_root"
        const val ROOT_DOC_ID = "root"
        private const val INSTANCES_DIR_NAME = "instances"

        fun buildDocumentUriForFile(context: Context, targetDir: File): Uri {
            val authority = "${context.packageName}.documents"
            val base = HorizonEngine.baseDir(context).canonicalFile
            val target = targetDir.canonicalFile
            val docId = when {
                target.path == base.path -> ROOT_DOC_ID
                target.path.startsWith("${base.path}/") ->
                    "$ROOT_DOC_ID/" + target.path.removePrefix("${base.path}/")
                else -> ROOT_DOC_ID
            }
            return DocumentsContract.buildDocumentUri(authority, docId)
        }
    }

    private val defaultRootProjection = arrayOf(
        Root.COLUMN_ROOT_ID,
        Root.COLUMN_MIME_TYPES,
        Root.COLUMN_FLAGS,
        Root.COLUMN_ICON,
        Root.COLUMN_TITLE,
        Root.COLUMN_SUMMARY,
        Root.COLUMN_DOCUMENT_ID,
        Root.COLUMN_AVAILABLE_BYTES,
    )

    private val defaultDocumentProjection = arrayOf(
        Document.COLUMN_DOCUMENT_ID,
        Document.COLUMN_MIME_TYPE,
        Document.COLUMN_DISPLAY_NAME,
        Document.COLUMN_LAST_MODIFIED,
        Document.COLUMN_FLAGS,
        Document.COLUMN_SIZE,
    )

    override fun onCreate(): Boolean {
        val ctx = context ?: return false
        runCatching {
            ensureStorageLayout(ctx)
            TouchControlsManager.ensureInitialized(ctx)
        }
        return true
    }

    private fun resolveActiveVersionId(ctx: Context): String {
        val root = HorizonEngine.baseDir(ctx)
        val selectedFile = File(root, "selected-version.json")
        if (selectedFile.isFile) {
            val id = runCatching {
                JSONObject(selectedFile.readText(StandardCharsets.UTF_8)).optString("id", "").trim()
            }.getOrDefault("")
            if (id.isNotBlank()) return DiamondGameVersion.fromVersionId(id).versionName
        }
        val prefs = ctx.applicationContext.getSharedPreferences("horizon_diamond_prefs", Context.MODE_PRIVATE)
        val proto = prefs.getInt("selectedProtocolId", DiamondGameVersion.V26_4_1.protocolId)
        return DiamondGameVersion.fromProtocolId(proto).versionName
    }

    private fun ensureInstanceSubdirs(instanceRoot: File) {
        instanceRoot.mkdirs()
        File(instanceRoot, "saves").mkdirs()
        File(instanceRoot, "mods").mkdirs()
        File(instanceRoot, "horizon-mods").mkdirs()
        File(instanceRoot, "resourcepacks").mkdirs()
        File(instanceRoot, "shaderpacks").mkdirs()
        File(instanceRoot, "config").mkdirs()
        File(instanceRoot, "screenshots").mkdirs()
        File(instanceRoot, "logs").mkdirs()
        File(instanceRoot, "crash-reports").mkdirs()
    }

    private fun ensureStorageLayout(ctx: Context): File {
        val root = HorizonEngine.baseDir(ctx).apply { mkdirs() }
        File(root, "Touch_Controls").mkdirs()
        File(root, "drivers").mkdirs()
        File(root, INSTANCES_DIR_NAME).apply { mkdirs() }
        val allInstanceDirs = HorizonEngine.listAllInstanceDirs(ctx)
        if (allInstanceDirs.isEmpty()) {
            val activeVersionId = resolveActiveVersionId(ctx)
            ensureInstanceSubdirs(File(File(root, INSTANCES_DIR_NAME), activeVersionId))
        } else {
            allInstanceDirs.forEach { instDir ->
                ensureInstanceSubdirs(instDir)
            }
        }
        return root
    }

    private fun ensureActiveInstanceOnDemand() {
        val ctx = context ?: return
        runCatching {
            ensureStorageLayout(ctx)
        }
    }

    private fun baseDir(): File {
        val ctx = context ?: throw FileNotFoundException("No context")
        return HorizonEngine.baseDir(ctx).apply { mkdirs() }
    }

    private fun authority(): String {
        val ctx = context ?: return "com.logosforgestudios.diamond.documents"
        return "${ctx.packageName}.documents"
    }

    private fun notifyParentChanged(file: File) {
        val ctx = context ?: return
        val parentFile = file.parentFile ?: baseDir()
        val parentDocId = getDocIdForFile(parentFile)
        val childrenUri = DocumentsContract.buildChildDocumentsUri(authority(), parentDocId)
        ctx.contentResolver.notifyChange(childrenUri, null)
        val rootsUri = DocumentsContract.buildRootsUri(authority())
        ctx.contentResolver.notifyChange(rootsUri, null)
    }

    override fun queryRoots(projection: Array<out String>?): Cursor {
        ensureActiveInstanceOnDemand()
        val result = MatrixCursor(projection ?: defaultRootProjection)
        val rootDir = baseDir()
        result.newRow().apply {
            add(Root.COLUMN_ROOT_ID, ROOT_ID)
            add(
                Root.COLUMN_FLAGS,
                Root.FLAG_SUPPORTS_CREATE or
                    Root.FLAG_SUPPORTS_IS_CHILD or
                    Root.FLAG_LOCAL_ONLY,
            )
            add(Root.COLUMN_TITLE, "Diamond Launcher")
            add(Root.COLUMN_SUMMARY, "Per-Version Instances, Mods, Shaders, Packs, Saves & Controls")
            add(Root.COLUMN_DOCUMENT_ID, getDocIdForFile(rootDir))
            add(Root.COLUMN_MIME_TYPES, arrayOf("*", "*").joinToString("/"))
            add(Root.COLUMN_AVAILABLE_BYTES, rootDir.usableSpace)
            add(Root.COLUMN_ICON, R.mipmap.ic_launcher)
        }
        return result
    }

    override fun queryDocument(documentId: String, projection: Array<out String>?): Cursor {
        val result = MatrixCursor(projection ?: defaultDocumentProjection)
        includeFile(result, documentId, null)
        return result
    }

    override fun queryChildDocuments(
        parentDocumentId: String,
        projection: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val result = MatrixCursor(projection ?: defaultDocumentProjection)
        val root = baseDir()
        val parent = getFileForDocId(parentDocumentId)
        if (parent == root || parent == File(root, INSTANCES_DIR_NAME)) {
            ensureActiveInstanceOnDemand()
        } else if (parent.parentFile == File(root, INSTANCES_DIR_NAME) && parent.isDirectory) {
            runCatching { ensureInstanceSubdirs(parent) }
        }
        val children = parent.listFiles() ?: emptyArray()
        children.sortedWith(compareBy<File> { !it.isDirectory }.thenBy { it.name.lowercase() })
            .forEach { file ->
                includeFile(result, null, file)
            }
        context?.let { ctx ->
            result.setNotificationUri(
                ctx.contentResolver,
                DocumentsContract.buildChildDocumentsUri(authority(), parentDocumentId),
            )
        }
        return result
    }

    override fun getDocumentType(documentId: String): String {
        val file = getFileForDocId(documentId)
        return resolveMimeType(file)
    }

    override fun openDocument(
        documentId: String,
        mode: String,
        signal: CancellationSignal?,
    ): ParcelFileDescriptor {
        val file = getFileForDocId(documentId)
        val accessMode = ParcelFileDescriptor.parseMode(mode)
        if (mode.contains("w")) {
            file.parentFile?.mkdirs()
        }
        return ParcelFileDescriptor.open(file, accessMode)
    }

    override fun createDocument(
        parentDocumentId: String,
        mimeType: String,
        displayName: String,
    ): String {
        val parent = getFileForDocId(parentDocumentId)
        if (!parent.exists()) {
            parent.mkdirs()
        }
        var target = File(parent, displayName)
        var suffix = 1
        while (target.exists()) {
            val baseName = displayName.substringBeforeLast(".")
            val ext = displayName.substringAfterLast(".", "")
            val candidate = if (ext.isNotEmpty() && ext != displayName) {
                "${baseName}_$suffix.$ext"
            } else {
                "${displayName}_$suffix"
            }
            target = File(parent, candidate)
            suffix++
        }
        val created = if (Document.MIME_TYPE_DIR == mimeType) {
            target.mkdirs()
        } else {
            target.parentFile?.mkdirs()
            target.createNewFile()
        }
        if (!created && !target.exists()) {
            throw FileNotFoundException("Failed to create $displayName")
        }
        notifyParentChanged(target)
        return getDocIdForFile(target)
    }

    override fun deleteDocument(documentId: String) {
        val file = getFileForDocId(documentId)
        if (file == baseDir()) {
            throw FileNotFoundException("Root directory cannot be deleted")
        }
        if (file.name.equals("Default Control.json", ignoreCase = true)) {
            throw FileNotFoundException("Default Control.json is protected")
        }
        if (!file.deleteRecursively()) {
            throw FileNotFoundException("Failed to delete ${file.name}")
        }
        notifyParentChanged(file)
    }

    override fun removeDocument(documentId: String, parentDocumentId: String) {
        deleteDocument(documentId)
    }

    override fun renameDocument(documentId: String, displayName: String): String {
        val source = getFileForDocId(documentId)
        if (source == baseDir()) {
            throw FileNotFoundException("Root directory cannot be renamed")
        }
        if (source.name.equals("Default Control.json", ignoreCase = true)) {
            throw FileNotFoundException("Default Control.json cannot be renamed")
        }
        val dest = File(source.parentFile, displayName)
        if (dest.exists()) {
            throw FileNotFoundException("A file with name $displayName already exists")
        }
        if (!source.renameTo(dest)) {
            throw FileNotFoundException("Failed to rename ${source.name}")
        }
        notifyParentChanged(dest)
        return getDocIdForFile(dest)
    }

    override fun isChildDocument(parentDocumentId: String, documentId: String): Boolean {
        return try {
            val parent = getFileForDocId(parentDocumentId).canonicalPath
            val child = getFileForDocId(documentId).canonicalPath
            child == parent || child.startsWith("$parent/")
        } catch (_: Exception) {
            false
        }
    }

    private fun getDocIdForFile(file: File): String {
        val rootPath = baseDir().canonicalPath
        val fullPath = file.canonicalPath
        return if (fullPath == rootPath) {
            ROOT_DOC_ID
        } else if (fullPath.startsWith("$rootPath/")) {
            "$ROOT_DOC_ID/" + fullPath.removePrefix("$rootPath/")
        } else {
            ROOT_DOC_ID
        }
    }

    private fun getFileForDocId(docId: String): File {
        val root = baseDir()
        if (docId == ROOT_DOC_ID || docId.isBlank()) return root
        val rel = docId.removePrefix("$ROOT_DOC_ID/").removePrefix(ROOT_DOC_ID)
        val target = File(root, rel)
        val rootCanon = root.canonicalPath
        val targetCanon = target.canonicalPath
        if (targetCanon != rootCanon && !targetCanon.startsWith("$rootCanon/")) {
            throw FileNotFoundException("Access denied outside launcher directory")
        }
        return target
    }

    private fun resolveMimeType(file: File): String {
        if (file.isDirectory) return Document.MIME_TYPE_DIR
        val ext = file.extension.lowercase()
        return when (ext) {
            "json" -> "application/json"
            "md", "txt", "log", "toml", "properties", "cfg" -> "text/plain"
            "jar", "hmod", "dmod", "hshader", "zip" -> "application/zip"
            "png" -> "image/png"
            "jpg", "jpeg" -> "image/jpeg"
            else -> MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "application/octet-stream"
        }
    }

    private fun includeFile(result: MatrixCursor, docId: String?, file: File?) {
        val resolvedDocId: String
        val resolvedFile: File
        if (docId != null) {
            resolvedDocId = docId
            resolvedFile = getFileForDocId(docId)
        } else if (file != null) {
            resolvedFile = file
            resolvedDocId = getDocIdForFile(file)
        } else {
            return
        }

        val isProtectedDefault = resolvedFile.name.equals("Default Control.json", ignoreCase = true)
        var flags = 0
        if (resolvedFile.isDirectory) {
            if (resolvedFile.canWrite()) {
                flags = flags or Document.FLAG_DIR_SUPPORTS_CREATE
            }
            if (resolvedFile != baseDir() && resolvedFile.canWrite()) {
                flags = flags or Document.FLAG_SUPPORTS_DELETE or Document.FLAG_SUPPORTS_RENAME
            }
        } else if (resolvedFile.canWrite()) {
            flags = flags or Document.FLAG_SUPPORTS_WRITE
            if (!isProtectedDefault) {
                flags = flags or Document.FLAG_SUPPORTS_DELETE or Document.FLAG_SUPPORTS_RENAME
            }
        }

        val mimeType = resolveMimeType(resolvedFile)

        result.newRow().apply {
            add(Document.COLUMN_DOCUMENT_ID, resolvedDocId)
            add(Document.COLUMN_DISPLAY_NAME, if (resolvedFile == baseDir()) "Diamond Launcher" else resolvedFile.name)
            add(Document.COLUMN_SIZE, if (resolvedFile.isFile) resolvedFile.length() else 0L)
            add(Document.COLUMN_MIME_TYPE, mimeType)
            add(Document.COLUMN_LAST_MODIFIED, resolvedFile.lastModified())
            add(Document.COLUMN_FLAGS, flags)
        }
    }
}
