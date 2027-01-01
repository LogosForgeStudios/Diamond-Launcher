plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

val enableAbiSplits = (project.findProperty("enableAbiSplits")?.toString()?.toBoolean() ?: false)
val microsoftClientId = (
    project.findProperty("MICROSOFT_CLIENT_ID")?.toString()?.trim()?.takeIf { it.isNotBlank() }
        ?: System.getenv("MICROSOFT_CLIENT_ID")?.trim().orEmpty()
)
val microsoftAzureAppApproved = (
    project.findProperty("MICROSOFT_AZURE_APP_APPROVED")?.toString()?.trim()?.equals("true", ignoreCase = true)
        ?: System.getenv("MICROSOFT_AZURE_APP_APPROVED")?.trim()?.equals("true", ignoreCase = true)
        ?: false
)

android {
    namespace = "com.logosforgestudios.diamond"
    compileSdk = 36

    defaultConfig {
        applicationId = "com.logosforgestudios.diamond"
        minSdk = 26
        targetSdk = 36
        versionCode = (project.findProperty("appVersionCode")?.toString()?.toIntOrNull() ?: 105)
        versionName = (project.findProperty("appVersionName")?.toString()?.trim()?.takeIf { it.isNotBlank() } ?: "1.0.0.221")
        buildConfigField("String", "MICROSOFT_CLIENT_ID", "\"${microsoftClientId.replace("\"", "")}\"")
        buildConfigField("boolean", "MICROSOFT_AZURE_APP_APPROVED", microsoftAzureAppApproved.toString())

        vectorDrawables { useSupportLibrary = true }
        if (!enableAbiSplits) {
            ndk {
                abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64", "x86")
            }
        }
    }

    if (enableAbiSplits) {
        splits {
            abi {
                isEnable = true
                reset()
                include("arm64-v8a", "armeabi-v7a", "x86_64", "x86")
                isUniversalApk = true
            }
        }
    }

    signingConfigs {
        create("customDebug") {
            val envPath = System.getenv("KEYSTORE_PATH")
            val storePass = System.getenv("KEYSTORE_PASSWORD")
            val alias = System.getenv("KEY_DEBUG_ALIAS")
            val keyPass = System.getenv("KEY_DEBUG_PASSWORD")
            if (!envPath.isNullOrBlank() && !storePass.isNullOrBlank() && !alias.isNullOrBlank() && !keyPass.isNullOrBlank()) {
                val ksFile = file(envPath)
                if (ksFile.exists()) {
                    storeFile = ksFile
                    storePassword = storePass
                    keyAlias = alias
                    keyPassword = keyPass
                }
            }
        }
        create("customRelease") {
            val envPath = System.getenv("KEYSTORE_PATH")
            val storePass = System.getenv("KEYSTORE_PASSWORD")
            val alias = System.getenv("KEY_RELEASE_ALIAS") ?: System.getenv("KEY_ALIAS")
            val keyPass = System.getenv("KEY_RELEASE_PASSWORD") ?: System.getenv("KEY_PASSWORD")
            if (!envPath.isNullOrBlank() && !storePass.isNullOrBlank() && !alias.isNullOrBlank() && !keyPass.isNullOrBlank()) {
                val ksFile = file(envPath)
                if (ksFile.exists()) {
                    storeFile = ksFile
                    storePassword = storePass
                    keyAlias = alias
                    keyPassword = keyPass
                }
            }
        }
    }

    buildTypes {
        debug {
            val debugConfig = signingConfigs.getByName("customDebug")
            if (debugConfig.storeFile != null && debugConfig.storeFile!!.exists()) {
                signingConfig = debugConfig
            }
        }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            val releaseConfig = signingConfigs.getByName("customRelease")
            if (releaseConfig.storeFile != null && releaseConfig.storeFile!!.exists()) {
                signingConfig = releaseConfig
            }
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}

kotlin {
    jvmToolchain(21)
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.ui)
    implementation(libs.androidx.ui.graphics)
    implementation(libs.androidx.ui.tooling.preview)
    implementation(libs.androidx.material3)
    implementation(libs.androidx.material.icons.core)
    implementation(libs.androidx.material.icons.extended)
    debugImplementation(libs.androidx.ui.tooling)
    testImplementation("junit:junit:4.13.2")
}

tasks.matching { it.name.contains("AarMetadata") }.configureEach {
    enabled = false
}
