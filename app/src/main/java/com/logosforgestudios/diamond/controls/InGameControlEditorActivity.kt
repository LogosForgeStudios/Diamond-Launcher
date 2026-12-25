package com.logosforgestudios.diamond.controls

import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.logosforgestudios.diamond.engine.HorizonEngine
import com.logosforgestudios.diamond.ui.theme.DiamondLauncherTheme

class InGameControlEditorActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        applyCutoutModeBeforeContent()
        super.onCreate(savedInstanceState)
        window.decorView.setBackgroundColor(0xFF050508.toInt())
        applyImmersiveFullscreen()
        val globalSettings = TouchControlsManager.loadGlobalSettings(this)
        val layout = TouchControlsManager.loadLayout(this, globalSettings.activeLayoutName)
        val appSettings = HorizonEngine(this).loadSettings()
        setContent {
            DiamondLauncherTheme(
                darkTheme = true,
                dynamicColor = false,
                amoledDark = true,
                accentColorName = "Monochrome",
                expressiveMotion = appSettings.expressiveMotion,
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(Color(0xFF050508)),
                ) {
                    TouchControlEditorScreen(
                        initialLayout = layout,
                        isInGameMode = true,
                        onSavedLayout = { saved ->
                            TouchControlsManager.saveCustomLayout(this@InGameControlEditorActivity, saved, allowOverwriteExistingCustom = true)
                            val updated = TouchControlsManager.loadGlobalSettings(this@InGameControlEditorActivity).copy(
                                activeLayoutName = saved.name,
                            )
                            TouchControlsManager.saveGlobalSettings(this@InGameControlEditorActivity, updated)
                            finish()
                        },
                        onExitEditor = { finish() },
                    )
                }
            }
        }
    }

    override fun onResume() {
        super.onResume()
        applyImmersiveFullscreen()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            applyImmersiveFullscreen()
        }
    }

    private fun applyCutoutModeBeforeContent() {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            val lp = window.attributes
            val desiredMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            } else {
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            }
            if (lp.layoutInDisplayCutoutMode != desiredMode) {
                lp.layoutInDisplayCutoutMode = desiredMode
                window.attributes = lp
            }
        }
    }

    private fun applyImmersiveFullscreen() {
        applyCutoutModeBeforeContent()
        val controller = WindowCompat.getInsetsController(window, window.decorView)
        controller.hide(WindowInsetsCompat.Type.systemBars())
        controller.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
    }
}
