package com.logosforgestudios.diamond

import com.logosforgestudios.diamond.engine.HorizonNativeBridge
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class DiamondLauncherUnitTest {

    @Test
    fun encodeShaderMaskPacksSlidersAndWaterBitCorrectly() {
        val disabledMask = HorizonNativeBridge.encodeShaderMask(
            enabled = false,
            shadowStrength = 80,
            bloomStrength = 70,
            vibranceStrength = 60,
            waterReflections = true,
        )
        assertEquals(0, disabledMask)

        val enabledMask = HorizonNativeBridge.encodeShaderMask(
            enabled = true,
            shadowStrength = 100,
            bloomStrength = 100,
            vibranceStrength = 100,
            waterReflections = true,
        )
        assertTrue((enabledMask and 1) != 0)
        assertEquals(15, (enabledMask ushr 1) and 15)
        assertEquals(15, (enabledMask ushr 5) and 15)
        assertEquals(15, (enabledMask ushr 9) and 15)
        assertTrue((enabledMask and 8192) != 0)
    }
}
