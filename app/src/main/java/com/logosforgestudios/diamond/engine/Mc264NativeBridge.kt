package com.logosforgestudios.diamond.engine

import android.view.Surface

object Mc264NativeBridge {
    @Volatile
    private var nativeLoaded: Boolean = false

    @Volatile
    private var loadError: String? = null

    init {
        try {
            System.loadLibrary("mc264_android")
            nativeLoaded = true
        } catch (t: Throwable) {
            nativeLoaded = false
            loadError = t.message ?: t.javaClass.simpleName
        }
    }

    fun isLoaded(): Boolean = nativeLoaded

    fun getLoadError(): String? = loadError

    fun getEngineBanner(): String {
        if (!nativeLoaded) {
            return "mc264-engine unavailable (${loadError ?: "library not loaded"})"
        }
        return runCatching { nativeGetEngineBanner() }
            .getOrElse { "mc264-engine error: ${it.message}" }
    }

    fun initSession(jarPath: String, instanceDir: String): Int {
        if (!nativeLoaded) return -1
        return runCatching { nativeInitSession(jarPath, instanceDir) }.getOrDefault(-2)
    }

    fun attachSurface(surface: Surface, width: Int, height: Int): Int {
        if (!nativeLoaded) return -1
        return runCatching { nativeAttachSurface(surface, width, height) }.getOrDefault(-2)
    }

    fun resizeSurface(width: Int, height: Int) {
        if (nativeLoaded) {
            runCatching { nativeResizeSurface(width, height) }
        }
    }

    fun onSurfaceCreated(width: Int, height: Int) {
        if (nativeLoaded) {
            runCatching { nativeOnSurfaceCreated(width, height) }
        }
    }

    fun onSurfaceDestroyed() {
        if (nativeLoaded) {
            runCatching { nativeOnSurfaceDestroyed() }
        }
    }

    fun setMoveInput(strafe: Float, forward: Float, jump: Boolean, sneak: Boolean) {
        if (nativeLoaded) {
            runCatching { nativeSetMoveInput(strafe, forward, jump, sneak) }
        }
    }

    fun setSelectedBlock(blockId: Int) {
        if (nativeLoaded) {
            runCatching { nativeSetSelectedBlock(blockId) }
        }
    }

    fun saveWorld(worldName: String): Int {
        if (!nativeLoaded) return -1
        return runCatching { nativeSaveWorld(worldName) }.getOrDefault(-2)
    }

    fun blockAction(isPlace: Boolean): Boolean {
        if (!nativeLoaded) return false
        return runCatching { nativeBlockAction(isPlace) }.getOrDefault(false)
    }

    fun pushTouchEvent(action: Int, pointerId: Int, x: Float, y: Float) {
        if (nativeLoaded) {
            runCatching { nativePushTouchEvent(action, pointerId, x, y) }
        }
    }

    fun pushKeyEvent(keyCode: Int, pressed: Boolean) {
        if (nativeLoaded) {
            runCatching { nativePushKeyEvent(keyCode, pressed) }
        }
    }

    fun pushPointerDelta(dx: Float, dy: Float) {
        if (nativeLoaded) {
            runCatching { nativePushPointerDelta(dx, dy) }
        }
    }

    fun stepFrame(): Long {
        if (!nativeLoaded) return -1L
        return runCatching { nativeStepFrame() }.getOrDefault(-1L)
    }

    fun spawnSingleplayerWorld(seed: Long): Int {
        if (!nativeLoaded) return -1
        return runCatching { nativeSpawnSingleplayerWorld(seed) }.getOrDefault(-2)
    }

    fun getDebugHudText(): String {
        if (!nativeLoaded) return getEngineBanner()
        return runCatching { nativeGetDebugHudText() }.getOrDefault("")
    }

    private external fun nativeGetEngineBanner(): String
    private external fun nativeInitSession(jarPath: String, instanceDir: String): Int
    private external fun nativeAttachSurface(surface: Surface, width: Int, height: Int): Int
    private external fun nativeResizeSurface(width: Int, height: Int)
    private external fun nativeOnSurfaceCreated(width: Int, height: Int)
    private external fun nativeOnSurfaceDestroyed()
    private external fun nativeSetMoveInput(strafe: Float, forward: Float, jump: Boolean, sneak: Boolean)
    private external fun nativeSetSelectedBlock(blockId: Int)
    private external fun nativeSaveWorld(worldName: String): Int
    private external fun nativeBlockAction(isPlace: Boolean): Boolean
    private external fun nativePushTouchEvent(action: Int, pointerId: Int, x: Float, y: Float)
    private external fun nativePushKeyEvent(keyCode: Int, pressed: Boolean)
    private external fun nativePushPointerDelta(dx: Float, dy: Float)
    private external fun nativeStepFrame(): Long
    private external fun nativeSpawnSingleplayerWorld(seed: Long): Int
    private external fun nativeGetDebugHudText(): String
}
