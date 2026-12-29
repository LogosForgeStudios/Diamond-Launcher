package com.logosforgestudios.diamond.engine

object HorizonNativeBridge {
    val isNativeLoaded: Boolean by lazy {
        try {
            System.loadLibrary("horizon_android_jni")
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    external fun nativeGetEngineInfo(): String

    external fun nativeValidateUsername(username: String): Boolean

    external fun nativePrepareResources(
        minecraftDir: String,
        outputDir: String,
        versionId: String,
    ): Int

    external fun nativeLaunchClient(
        gameHomeDir: String,
        sessionFile: String,
        graphicsApi: String,
        resourcesDir: String,
    ): Int

    external fun nativeLaunchClientWithVersion(
        gameHomeDir: String,
        sessionFile: String,
        graphicsApi: String,
        resourcesDir: String,
        activeVersionId: String,
        protocolId: Int,
    ): Int

    external fun nativeSendKey(key: String, pressed: Boolean)

    external fun nativeSendMouseButton(button: Int, pressed: Boolean)

    external fun nativeSendCursorDelta(dx: Float, dy: Float)

    external fun nativeSendCursorPos(x: Float, y: Float)

    external fun nativeSendScroll(dx: Float, dy: Float)

    external fun nativeSendTouch(action: Int, x: Float, y: Float, dx: Float, dy: Float)

    external fun nativeIsCursorCaptured(): Boolean

    external fun nativeIsImeWanted(): Boolean

    external fun nativeSendTextCommit(text: String)

    external fun nativeDismissIme()

    external fun nativeImeSetComposing(text: String, newCursorPos: Int)

    external fun nativeImeSetComposingRegion(startUtf16: Int, endUtf16: Int)

    external fun nativeImeFinishComposing()

    external fun nativeImeCommitText(text: String, newCursorPos: Int)

    external fun nativeImeDeleteSurrounding(beforeUtf16: Int, afterUtf16: Int)

    external fun nativeImeSetSelection(startUtf16: Int, endUtf16: Int)

    external fun nativeImeContextMenuAction(actionId: Int)

    external fun nativeImeGetRevision(): Long

    external fun nativeImeGetSnapshot(): String?

    external fun nativeMixAudio(out: FloatArray, channels: Int, rate: Int)

    external fun nativeIsBootDrawn(): Boolean

    external fun nativeIsGameLoaded(): Boolean

    external fun nativeSetResolutionScale(scalePercent: Int)

    external fun nativeSetBuiltinShader(enabled: Boolean, strengthPercent: Int)

    external fun nativeSetShaderFlags(builtinShader: Boolean, dynamicShadows: Boolean, vhsFisheye: Boolean)

    external fun nativeInitShaderFlags(builtinShader: Boolean, dynamicShadows: Boolean, vhsFisheye: Boolean)

    external fun nativeGetShaderFlags(): Int

    external fun nativeSetVirtualMouse(enabled: Boolean)

    external fun nativeSetHudHidden(hidden: Boolean)

    external fun nativeSetHardwareKeyboardConnected(connected: Boolean)

    external fun nativeSetImeInsetPermille(permille: Int)

    external fun nativeSetHardwareMouseConnected(connected: Boolean)

    external fun nativeSetPointerConfig(styleId: Int, sizePercent: Int, opacityPercent: Int, colorRgb: Int)
    external fun nativePushGamepadState(buttons: Int, lx: Float, ly: Float, rx: Float, ry: Float, lt: Float, rt: Float, family: Int, connected: Boolean)
    external fun nativeSetGamepadSettings(lookSensitivity: Float, invertY: Boolean, deadzone: Float, cursorSpeed: Float)

    external fun nativeSetWindowAspect(aspectMilli: Int, stretchToFullscreen: Boolean)

    external fun nativePollTtsRequest(): String?

    external fun nativeSetShaderPack(packName: String)

    external fun nativeReloadShaderPack()

    external fun nativeSetModSetting(modId: String, key: String, value: String)

    external fun nativeReloadModConfigs()

    external fun nativeCheckRuntimeIntegrity(expectedPkg: String): Int

    external fun nativeIsRiding(): Boolean

    external fun nativePollClipboardWrite(): String?
    external fun nativePollOpenUrl(): String?

    external fun nativeSyncClipboardRead(text: String)

    external fun nativeSetGameVersion(protocolId: Int)

    external fun nativeSetActiveVersion(protocolId: Int, activeVersionId: String)

    external fun nativeGetGameVersion(): Int

    external fun nativeDmodVerifyFile(filePath: String): String?

    external fun nativeDmodScanAndResolve(modsDir: String): String?

    external fun nativeDmodLoadConfigSchema(gameDir: String, dmodPath: String): String?

    external fun nativeDmodSaveConfigValue(
        gameDir: String,
        dmodPath: String,
        modId: String,
        key: String,
        value: String,
    ): String?

    external fun nativeDmodResetConfig(gameDir: String, dmodPath: String): String?

    external fun nativeDmodListSettingsPages(modsDir: String): String?

    external fun nativeDmodGetAbiInfo(): String?

    external fun nativeSetDeviceTelemetry(refreshHz: Int, thermalHeadroom: Float, totalRamMb: Int)

    fun checkRuntimeIntegrity(expectedPkg: String): Int =
        runCatching { if (isNativeLoaded) nativeCheckRuntimeIntegrity(expectedPkg) else 0 }.getOrDefault(0)

    fun setShaderPackSafe(packName: String) {
        if (!isNativeLoaded) return
        try {
            nativeSetShaderPack(packName)
        } catch (_: UnsatisfiedLinkError) {
        } catch (_: Throwable) {
        }
    }

    fun reloadShaderPackSafe() {
        if (!isNativeLoaded) return
        try {
            nativeReloadShaderPack()
        } catch (_: UnsatisfiedLinkError) {
        } catch (_: Throwable) {
        }
    }

    fun setModSettingSafe(modId: String, key: String, value: String) {
        if (!isNativeLoaded) return
        try {
            nativeSetModSetting(modId, key, value)
        } catch (_: UnsatisfiedLinkError) {
        } catch (_: Throwable) {
        }
    }

    fun reloadModConfigsSafe() {
        if (!isNativeLoaded) return
        try {
            nativeReloadModConfigs()
        } catch (_: UnsatisfiedLinkError) {
        } catch (_: Throwable) {
        }
    }

    fun sendKey(key: String, pressed: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSendKey(key, pressed) }
        }
    }

    fun sendMouseButton(button: Int, pressed: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSendMouseButton(button, pressed) }
        }
    }

    fun sendCursorDelta(dx: Float, dy: Float) {
        if (!dx.isFinite() || !dy.isFinite()) return
        if (isNativeLoaded) {
            runCatching { nativeSendCursorDelta(dx, dy) }
        }
    }

    fun sendCursorPos(x: Float, y: Float) {
        if (isNativeLoaded) {
            runCatching { nativeSendCursorPos(x, y) }
        }
    }

    fun sendScroll(dx: Float, dy: Float) {
        if (isNativeLoaded) {
            runCatching { nativeSendScroll(dx, dy) }
        }
    }

    fun sendTouch(action: Int, x: Float, y: Float, dx: Float, dy: Float) {
        if (isNativeLoaded) {
            runCatching { nativeSendTouch(action, x, y, dx, dy) }
        }
    }

    fun sendTextCommit(text: String) {
        if (isNativeLoaded && text.isNotEmpty()) {
            runCatching { nativeSendTextCommit(text) }
        }
    }

    fun dismissIme() {
        if (isNativeLoaded) {
            runCatching { nativeDismissIme() }
        }
    }

    fun setHardwareKeyboardConnected(connected: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSetHardwareKeyboardConnected(connected) }
        }
    }

    fun setImeInsetPermille(permille: Int) {
        if (isNativeLoaded) {
            runCatching { nativeSetImeInsetPermille(permille) }
        }
    }

    fun setHardwareMouseConnected(connected: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSetHardwareMouseConnected(connected) }
        }
    }

    fun setPointerConfig(styleId: Int, sizePercent: Int, opacityPercent: Int, colorRgb: Int) {
        if (isNativeLoaded) {
            runCatching { nativeSetPointerConfig(styleId, sizePercent, opacityPercent, colorRgb) }
        }
    }

    fun pushGamepadState(
        buttons: Int,
        lx: Float,
        ly: Float,
        rx: Float,
        ry: Float,
        lt: Float,
        rt: Float,
        family: Int,
        connected: Boolean,
    ) {
        if (isNativeLoaded) {
            runCatching {
                nativePushGamepadState(buttons, lx, ly, rx, ry, lt, rt, family, connected)
            }
        }
    }

    fun setGamepadSettings(
        lookSensitivity: Float,
        invertY: Boolean,
        deadzone: Float,
        cursorSpeed: Float,
    ) {
        if (isNativeLoaded) {
            runCatching {
                nativeSetGamepadSettings(lookSensitivity, invertY, deadzone, cursorSpeed)
            }
        }
    }

    fun imeSetComposing(text: String, newCursorPos: Int) {
        if (isNativeLoaded) {
            runCatching { nativeImeSetComposing(text, newCursorPos) }
        }
    }

    fun imeSetComposingRegion(startUtf16: Int, endUtf16: Int) {
        if (isNativeLoaded) {
            runCatching { nativeImeSetComposingRegion(startUtf16, endUtf16) }
        }
    }

    fun imeFinishComposing() {
        if (isNativeLoaded) {
            runCatching { nativeImeFinishComposing() }
        }
    }

    fun imeCommitText(text: String, newCursorPos: Int) {
        if (isNativeLoaded) {
            runCatching { nativeImeCommitText(text, newCursorPos) }
        }
    }

    fun imeDeleteSurrounding(beforeUtf16: Int, afterUtf16: Int) {
        if (isNativeLoaded) {
            runCatching { nativeImeDeleteSurrounding(beforeUtf16, afterUtf16) }
        }
    }

    fun imeSetSelection(startUtf16: Int, endUtf16: Int) {
        if (isNativeLoaded) {
            runCatching { nativeImeSetSelection(startUtf16, endUtf16) }
        }
    }

    fun imeContextMenuAction(actionId: Int) {
        if (isNativeLoaded) {
            runCatching { nativeImeContextMenuAction(actionId) }
        }
    }

    fun imeGetRevision(): Long {
        if (!isNativeLoaded) return 0L
        return runCatching { nativeImeGetRevision() }.getOrDefault(0L)
    }

    fun imeGetSnapshot(): String? {
        if (!isNativeLoaded) return null
        return runCatching { nativeImeGetSnapshot() }.getOrNull()
    }

    fun setResolutionScale(scalePercent: Int) {
        if (isNativeLoaded) {
            runCatching { nativeSetResolutionScale(scalePercent.coerceIn(10, 200)) }
        }
    }

    fun initShaderFlags(builtinShader: Boolean, dynamicShadows: Boolean, vhsFisheye: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeInitShaderFlags(builtinShader, dynamicShadows, vhsFisheye) }
        }
    }

    fun getShaderFlags(): Int {
        if (!isNativeLoaded) return 0
        return try {
            nativeGetShaderFlags()
        } catch (_: Throwable) {
            0
        }
    }

    fun setVirtualMouse(enabled: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSetVirtualMouse(enabled) }
        }
    }

    fun setShaderFlags(builtinShader: Boolean, dynamicShadows: Boolean, vhsFisheye: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSetShaderFlags(builtinShader, dynamicShadows, vhsFisheye) }
        }
    }

    fun encodeShaderMask(
        enabled: Boolean,
        shadowStrength: Int = 75,
        bloomStrength: Int = 65,
        vibranceStrength: Int = 70,
        waterReflections: Boolean = true,
    ): Int {
        if (!enabled) return 0
        val s = ((shadowStrength.coerceIn(0, 100) * 15 + 50) / 100).coerceIn(0, 15)
        val b = ((bloomStrength.coerceIn(0, 100) * 15 + 50) / 100).coerceIn(0, 15)
        val v = ((vibranceStrength.coerceIn(0, 100) * 15 + 50) / 100).coerceIn(0, 15)
        val w = if (waterReflections) 1 else 0
        return 1 or (s shl 1) or (b shl 5) or (v shl 9) or (w shl 13)
    }

    fun applyCustomShaderConfig(
        enabled: Boolean,
        shadowStrength: Int = 75,
        bloomStrength: Int = 65,
        vibranceStrength: Int = 70,
        waterReflections: Boolean = true,
    ) {
        val mask = encodeShaderMask(enabled, shadowStrength, bloomStrength, vibranceStrength, waterReflections)
        if (isNativeLoaded) {
            runCatching {
                nativeSetShaderFlags(enabled, enabled && shadowStrength > 0, false)
                nativeSetBuiltinShader(enabled, mask)
            }
        }
    }

    fun setBuiltinShader(enabled: Boolean, strengthPercent: Int = 100) {
        if (isNativeLoaded) {
            runCatching { nativeSetBuiltinShader(enabled, strengthPercent.coerceAtLeast(0)) }
        }
    }

    fun setHudHidden(hidden: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSetHudHidden(hidden) }
        }
    }

    fun setWindowAspect(aspectMilli: Int, stretchToFullscreen: Boolean) {
        if (isNativeLoaded) {
            runCatching { nativeSetWindowAspect(aspectMilli.coerceAtLeast(0), stretchToFullscreen) }
        }
    }

    fun isCursorCaptured(): Boolean {
        if (!isNativeLoaded) return false
        return try {
            nativeIsCursorCaptured()
        } catch (_: Throwable) {
            false
        }
    }

    fun isImeWanted(): Boolean {
        if (!isNativeLoaded) return false
        return try {
            nativeIsImeWanted()
        } catch (_: Throwable) {
            false
        }
    }

    fun pollTtsRequest(): String? {
        if (!isNativeLoaded) return null
        return try {
            nativePollTtsRequest()
        } catch (_: Throwable) {
            null
        }
    }

    fun isRiding(): Boolean {
        if (!isNativeLoaded) return false
        return runCatching { nativeIsRiding() }.getOrDefault(false)
    }

    fun pollClipboardWrite(): String? {
        if (!isNativeLoaded) return null
        return runCatching { nativePollClipboardWrite() }.getOrNull()
    }

    fun pollOpenUrl(): String? {
        if (!isNativeLoaded) return null
        return runCatching { nativePollOpenUrl() }.getOrNull()
    }

    fun syncClipboardRead(text: String) {
        if (isNativeLoaded) {
            runCatching { nativeSyncClipboardRead(text) }
        }
    }

    fun setGameVersion(protocolId: Int) {
        if (isNativeLoaded) {
            runCatching { nativeSetGameVersion(protocolId) }
        }
    }

    fun setActiveVersion(protocolId: Int, activeVersionId: String) {
        if (!isNativeLoaded) return
        try {
            nativeSetActiveVersion(protocolId, activeVersionId)
        } catch (_: UnsatisfiedLinkError) {
            runCatching { nativeSetGameVersion(protocolId) }
        } catch (_: Throwable) {
        }
    }

    fun getGameVersion(): Int {
        if (!isNativeLoaded) return -1
        return runCatching { nativeGetGameVersion() }.getOrDefault(-1)
    }

    fun mixAudio(out: FloatArray, channels: Int, rate: Int) {
        if (isNativeLoaded) {
            runCatching { nativeMixAudio(out, channels, rate) }
        }
    }

    fun isBootDrawn(): Boolean {
        if (!isNativeLoaded) return false
        return try {
            nativeIsBootDrawn()
        } catch (_: Throwable) {
            false
        }
    }

    fun isGameLoaded(): Boolean {
        if (!isNativeLoaded) return false
        return try {
            nativeIsGameLoaded()
        } catch (_: Throwable) {
            false
        }
    }

    fun getEngineBanner(): String {
        return if (isNativeLoaded) {
            try {
                nativeGetEngineInfo()
            } catch (_: Throwable) {
                "Diamond Rust Engine (JNI)"
            }
        } else {
            "Native library not loaded"
        }
    }

    fun prepareResourcesNative(
        minecraftDir: String,
        outputDir: String,
        versionId: String,
    ): Int {
        if (!isNativeLoaded) return -99
        return try {
            nativePrepareResources(minecraftDir, outputDir, versionId)
        } catch (_: Throwable) {
            -98
        }
    }

    fun configureLaunchEnv(
        gameHomeDir: String,
        sessionFile: String,
        graphicsApi: String,
        resourcesDir: String,
    ): Boolean {
        if (!isNativeLoaded) return false
        return try {
            nativeLaunchClient(gameHomeDir, sessionFile, graphicsApi, resourcesDir) == 0
        } catch (_: Throwable) {
            false
        }
    }

    fun configureLaunchEnv(
        gameHomeDir: String,
        sessionFile: String,
        graphicsApi: String,
        resourcesDir: String,
        activeVersionId: String,
        protocolId: Int,
    ): Boolean {
        if (!isNativeLoaded) return false
        return try {
            nativeLaunchClientWithVersion(
                gameHomeDir,
                sessionFile,
                graphicsApi,
                resourcesDir,
                activeVersionId,
                protocolId,
            ) == 0
        } catch (_: UnsatisfiedLinkError) {
            runCatching {
                nativeSetGameVersion(protocolId)
                nativeLaunchClient(gameHomeDir, sessionFile, graphicsApi, resourcesDir) == 0
            }.getOrDefault(false)
        } catch (_: Throwable) {
            false
        }
    }

    fun verifyDmodFile(filePath: String): String? =
        if (isNativeLoaded) runCatching { nativeDmodVerifyFile(filePath) }.getOrNull() else null

    fun scanAndResolveModsDir(modsDir: String): String? =
        if (isNativeLoaded) runCatching { nativeDmodScanAndResolve(modsDir) }.getOrNull() else null

    fun loadModConfigSchema(gameDir: String, dmodPath: String): String? =
        if (isNativeLoaded) runCatching { nativeDmodLoadConfigSchema(gameDir, dmodPath) }.getOrNull() else null

    fun saveModConfigValue(
        gameDir: String,
        dmodPath: String,
        modId: String,
        key: String,
        value: String,
    ): String? =
        if (isNativeLoaded) {
            runCatching { nativeDmodSaveConfigValue(gameDir, dmodPath, modId, key, value) }.getOrNull()
        } else {
            null
        }

    fun resetModConfig(gameDir: String, dmodPath: String): String? =
        if (isNativeLoaded) runCatching { nativeDmodResetConfig(gameDir, dmodPath) }.getOrNull() else null

    fun listDynamicSettingsPages(modsDir: String): String? =
        if (isNativeLoaded) runCatching { nativeDmodListSettingsPages(modsDir) }.getOrNull() else null

    fun getDmodAbiInfo(): String? =
        if (isNativeLoaded) runCatching { nativeDmodGetAbiInfo() }.getOrNull() else null

    fun setDeviceTelemetry(refreshHz: Int, thermalHeadroom: Float, totalRamMb: Int) {
        if (isNativeLoaded) {
            runCatching { nativeSetDeviceTelemetry(refreshHz, thermalHeadroom, totalRamMb) }
        }
    }
}
