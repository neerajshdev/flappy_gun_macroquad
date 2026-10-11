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
        version = release(36) {
            minorApiLevel = 1
        }
    }

    defaultConfig {
        applicationId = "com.chikuapps.game.flappygun"
        minSdk = 24
        targetSdk = 36
        versionCode = 3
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
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
            signingConfig = signingConfigs.getByName("release")
        }
        debug {
            isMinifyEnabled = false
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
}
