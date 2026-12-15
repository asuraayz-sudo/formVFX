import groovy.json.JsonSlurper

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("com.chaquo.python")
}

val repoRoot: File = rootDir.parentFile
val tauriVersion = (JsonSlurper().parse(File(repoRoot, "src-tauri/tauri.conf.json")) as Map<*, *>)["version"] as String
val appVersion = (findProperty("formvfxVersion") as String?)?.takeIf { it.isNotBlank() } ?: tauriVersion
val numbers = appVersion.substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 } + listOf(0, 0, 0)
val stagedPython = File(rootDir, "staged/python")
val stagedPrograms = File(rootDir, "staged/jniLibs")
val wheels = File(rootDir, "staged/wheels")
fun secret(name: String): String? = (System.getenv("FORMAI_ANDROID_$name") ?: System.getenv("FORMVFX_ANDROID_$name") ?: System.getenv("FORMPDF_ANDROID_$name"))?.takeIf { it.isNotBlank() }
val keystore = secret("KEYSTORE")?.takeIf { File(it).isFile }

android {
    namespace = "ai.nodemode.formvfx"
    compileSdk = 35

    defaultConfig {
        applicationId = "ai.nodemode.formvfx"
        minSdk = 34
        targetSdk = 35
        versionCode = numbers[0] * 1_000_000 + numbers[1] * 1_000 + numbers[2]
        versionName = appVersion
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    signingConfigs {
        if (keystore != null) {
            create("release") {
                storeFile = File(keystore)
                storePassword = secret("KEYSTORE_PASSWORD")
                keyAlias = secret("KEY_ALIAS")
                keyPassword = secret("KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName(if (keystore != null) "release" else "debug")
        }
    }

    buildFeatures {
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDir(stagedPrograms)
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

chaquopy {
    defaultConfig {
        version = "3.13"
        pip {
            options("--find-links", wheels.absolutePath)
            install("-r", File(repoRoot, "backend/requirements_android.txt").absolutePath)
        }
        extractPackages("app")
    }
    sourceSets {
        getByName("main") {
            setSrcDirs(listOf(stagedPython.absolutePath))
        }
    }
}

dependencies {
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("androidx.webkit:webkit:1.14.0")
}
