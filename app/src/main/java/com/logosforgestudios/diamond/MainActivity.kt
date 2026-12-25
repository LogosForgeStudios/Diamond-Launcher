package com.logosforgestudios.diamond

import android.content.Intent
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import com.logosforgestudios.diamond.controls.TouchControlsManager
import com.logosforgestudios.diamond.crash.CrashDetector
import com.logosforgestudios.diamond.ui.LauncherScreen
import com.logosforgestudios.diamond.ui.LogosForgeIntroOverlay
import com.logosforgestudios.diamond.ui.theme.DiamondLauncherTheme
import com.logosforgestudios.diamond.ui.theme.GothicPitchBlack

class MainActivity : ComponentActivity() {
    private val editorTriggerTick = mutableIntStateOf(0)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.decorView.setBackgroundColor(0xFF050505.toInt())
        applyHighestRefreshRate()
        CrashDetector.installUncaughtExceptionHandler(this)
        val openEditorOnLaunch = intent?.getBooleanExtra("extra_open_control_editor", false) == true
        if (openEditorOnLaunch) {
            editorTriggerTick.intValue++
        }
        Thread {
            TouchControlsManager.ensureInitialized(this)
        }.start()
        val darkBarStyle = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(
            statusBarStyle = darkBarStyle,
            navigationBarStyle = darkBarStyle,
        )
        setContent {
            var showIntro by rememberSaveable { mutableStateOf(!openEditorOnLaunch) }
            DiamondLauncherTheme(
                darkTheme = true,
                dynamicColor = false,
                amoledDark = true,
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(GothicPitchBlack),
                ) {
                    LauncherScreen(openControlEditorTrigger = editorTriggerTick.intValue)
                    if (showIntro) {
                        LogosForgeIntroOverlay(onFinished = { showIntro = false })
                    }
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        if (intent.getBooleanExtra("extra_open_control_editor", false)) {
            editorTriggerTick.intValue++
        }
    }

    override fun onResume() {
        super.onResume()
        applyHighestRefreshRate()
    }

    private fun applyHighestRefreshRate() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            runCatching {
                val currentDisplay = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    display
                } else {
                    @Suppress("DEPRECATION")
                    windowManager.defaultDisplay
                }
                val bestMode = currentDisplay?.supportedModes?.maxByOrNull { it.refreshRate }
                if (bestMode != null) {
                    val lp = window.attributes
                    if (lp.preferredDisplayModeId != bestMode.modeId) {
                        lp.preferredDisplayModeId = bestMode.modeId
                        window.attributes = lp
                    }
                }
            }
        }
    }
}
