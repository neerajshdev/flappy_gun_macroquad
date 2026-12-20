import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.rust.plugin)
}

val localProperties = Properties().apply {
    val file = rootProject.file("local.properties")
    if (file.exists()) file.inputStream().use { load(it) }
}

android {
    namespace = "com.chikuapps.game.flappygun"
    compileSdk {
        version = release(37) {
            minorApiLevel = 1
        }
    }

    defaultConfig {
        applicationId = "com.chikuapps.game.flappygun"
        minSdk = 24
        targetSdk = 37
        versionCode = 4
        versionName = "1.0.0"
    }

    ndkVersion = "30.0.14904198"

    signingConfigs {
        create("release") {
            localProperties.getProperty("storeFile")?.let {
                storeFile = file(it)
                storePassword = localProperties.getProperty("storePassword")
                keyAlias = localProperties.getProperty("keyAlias")
                keyPassword = localProperties.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            // New AGP 9.3+ optimization DSL: enables R8 code shrinking/obfuscation
            // and optimized resource shrinking, and includes the default Android
            // keep rules (proguard-android-optimize.txt) automatically.
            // Custom rules live in src/main/keepRules/*.keep
            optimization {
                enable = true
            }
            signingConfig = signingConfigs.getByName("release")
        }
    }

    sourceSets {
        getByName("main") {
            assets.srcDir("../../assets")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
}

val rustJniLibsDir = layout.buildDirectory.dir("rustJniLibs/android").get()
tasks.matching { it.name.matches(Regex("merge.*JniLibFolders")) }.configureEach {
    inputs.dir(rustJniLibsDir)
    dependsOn("cargoBuild")
}

cargo {
    module = "../.."
    libname = "flappygun"
    pythonCommand = "python3"
    profile = "release"

    // Targets compiled for Android
    var activeTargets = listOf("arm64", "arm", "x86_64", "x86")

    if (project.hasProperty("android.injected.build.abi")) {
        val injectedAbi = project.property("android.injected.build.abi").toString()
        val target = when {
            injectedAbi.contains("arm64-v8a") -> "arm64"
            injectedAbi.contains("armeabi-v7a") -> "arm"
            injectedAbi.contains("x86_64") -> "x86_64"
            injectedAbi.contains("x86") -> "x86"
            else -> null
        }
        if (target != null) {
            activeTargets = listOf(target)
        }
    }

    targets = activeTargets
}

dependencies {
    implementation("androidx.annotation:annotation:1.9.1")
    implementation("androidx.core:core-splashscreen:1.0.1")

    // Appodeal mediation SDK (rewarded video only — no banners/interstitials).
    // Network adapters can be trimmed/extended per the Appodeal dashboard config.
    // NOTE: the `iab` adapter provides the internal VAST/MRAID networks. Without it
    // the rewarded waterfall's "Test ad (Vast)" line item fails with ADAPTER NOT FOUND (8).
    implementation("com.appodeal.ads.sdk:core:4.4.0")
    implementation("com.appodeal.ads.sdk.adapters:iab:1.8.1.1")
    implementation("com.appodeal.ads.sdk.adapters:bidmachine:3.7.1.0")
    implementation("com.appodeal.ads.sdk.adapters:applovin:13.6.3.0")
    implementation("com.appodeal.ads.sdk.adapters:ironsource:9.4.4.0")
    implementation("com.appodeal.ads.sdk.adapters:unity_ads:4.17.0.0")
    implementation("com.appodeal.ads.sdk.adapters:yandex:7.17.0.0")
}
