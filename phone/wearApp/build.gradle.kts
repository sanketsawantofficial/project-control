// The watch deck (owner's pick, 16 Dec): a Wear OS app, Wear OS 3 (Android 11) and newer.
// It is the phone's deck on the wrist: it talks only to the app on the paired phone, so it
// has the phone app's id and signing key, which Google's Wear OS data layer requires.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// The name and version come from the one place they live: product.toml
val home = rootProject.file("../product.toml").readText()

fun value(name: String): String =
    Regex("""(?m)^$name = "([^"]+)"""").find(home)?.groupValues?.get(1)
        ?: error("$name is missing from product.toml")

android {
    namespace = "dev.projectcontrol.deck.wear"
    compileSdk = 37

    defaultConfig {
        // The phone app's id: the data layer only joins apps with the same id and key
        applicationId = value("APP_ID")
        minSdk = 30 // Wear OS 3
        targetSdk = 36
        // Its own numbers, apart from the phone app's, as one store listing holds both
        versionCode = 1_000_000_000 + (System.getenv("GITHUB_RUN_NUMBER") ?: "1").toInt()
        versionName = value("VERSION")
        resValue("string", "app_name", value("APP_NAME"))
    }

    buildFeatures { resValues = true }

    signingConfigs {
        // The phone app's keys, for the reason above
        create("testBuilds") {
            storeFile = rootProject.file("test-signing.p12")
            storeType = "pkcs12"
            storePassword = "test-builds-only"
            keyAlias = "test"
            keyPassword = "test-builds-only"
        }
        val releaseStore = System.getenv("RELEASE_KEYSTORE")?.let { file(it) }?.takeIf { it.isFile }
        if (releaseStore != null) {
            create("release") {
                storeFile = releaseStore
                storeType = "pkcs12"
                storePassword = System.getenv("RELEASE_KEY_PASSWORD")
                keyAlias = System.getenv("RELEASE_KEY_ALIAS") ?: "release"
                keyPassword = System.getenv("RELEASE_KEY_PASSWORD")
            }
        }
    }

    buildTypes {
        debug { signingConfig = signingConfigs.getByName("testBuilds") }
        release {
            isMinifyEnabled = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("testBuilds")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // Android Lint, as the phone app's: calls Wear OS 3 doesn't have stop the check
    lint {
        checkReleaseBuilds = false
        abortOnError = true
        error += setOf("NewApi", "InlinedApi", "MissingPermission", "WrongConstant")
        textReport = true
        textOutput = file("build/reports/lint.txt")
    }
}

kotlin {
    compilerOptions { jvmTarget.set(JvmTarget.JVM_17) }
}

dependencies {
    // The watch's words and what it shows: the same code as the phone (watch/Watch.kt)
    implementation(project(":shared"))
    implementation(libs.activity.compose)
    implementation(libs.compose.foundation)
    implementation(libs.compose.ui)
    implementation(libs.serialization.json)
    implementation(libs.play.services.wearable)
}
