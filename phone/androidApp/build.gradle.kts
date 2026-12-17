// The Android app: Android 6 and newer. Everything it shows lives in :shared.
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

val appName = value("APP_NAME")

android {
    namespace = "dev.projectcontrol.deck"
    compileSdk = 37

    defaultConfig {
        // Our own id (plan 8.7): a new id installs beside the old app, which is removed once
        applicationId = value("APP_ID")
        minSdk = 23 // Android 6
        targetSdk = 36
        // Each GitHub build gets a higher number, so a new APK installs over the last one
        versionCode = (System.getenv("GITHUB_RUN_NUMBER") ?: "1").toInt()
        versionName = value("VERSION")
        resValue("string", "app_name", appName)
        buildConfigField("String", "APP_NAME", "\"$appName\"")
        buildConfigField("String", "PUBLISHER", "\"${value("PUBLISHER")}\"")
        buildConfigField("String", "WEBSITE", "\"${value("WEBSITE")}\"")
    }

    buildFeatures {
        buildConfig = true
        resValues = true
    }

    signingConfigs {
        // For test builds only, so each new build installs over the last one.
        // A Google Play build uses a secret key kept out of this repository.
        create("testBuilds") {
            storeFile = rootProject.file("test-signing.p12")
            storeType = "pkcs12"
            storePassword = "test-builds-only"
            keyAlias = "test"
            keyPassword = "test-builds-only"
        }
        // Our own release key (plan 8.8): only when the build is given it (GitHub secrets,
        // written to a file by builds.yml). Never in this repository. Without it: the test key.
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
            // Drops the pictures and layouts Google Play services brings that the app never uses
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            val ownKey = signingConfigs.findByName("release")
            signingConfig = ownKey ?: signingConfigs.getByName("testBuilds")
            println(if (ownKey != null) "Signing with our own release key" else "Signing with the test key (no release key given)")
        }
    }

    // The app speaks English and Hindi (its words live in Words.kt); this leaves out the other
    // languages' words that libraries bring, which kept the download under its size budget (plan 8.13)
    androidResources { localeFilters += listOf("en", "hi") }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // Android Lint (plan 8.17): GitHub's checks run lintRelease. A call that Android 6 to 9
    // doesn't have crashes there, so those are errors that stop the check; the rest is
    // printed for a person to read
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
    implementation(project(":shared"))
    implementation(libs.activity.compose)
    implementation(libs.androidx.core)
    implementation(libs.serialization.json)
    // The scanner without its newer zxing core, which Android 6 can't run
    implementation(libs.zxing.embedded) { isTransitive = false }
    implementation(libs.zxing.core)
    // The watch deck's link to the watch app; without Google Play services it does nothing
    implementation(libs.play.services.wearable)
    // ...which brings an old Fragment; this lifts it to one the scanner's activity result works with
    implementation(libs.fragment)
}
