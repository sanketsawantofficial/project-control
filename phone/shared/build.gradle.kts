// The phone app's own code, shared by Android now and iPhone later: the link to the PC
// and the screens. The jvm target runs the tests on any computer.
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.android.kmp.library)
    alias(libs.plugins.kotlin.compose)
}

kotlin {
    android {
        namespace = "dev.projectcontrol.deck.shared"
        compileSdk = 37
        minSdk = 23 // Android 6
        compilerOptions { jvmTarget.set(JvmTarget.JVM_17) }
    }
    jvm {
        compilerOptions { jvmTarget.set(JvmTarget.JVM_17) }
    }

    sourceSets {
        commonMain.dependencies {
            implementation(libs.compose.runtime)
            implementation(libs.compose.foundation)
            implementation(libs.compose.ui)
            // The link's messages are JSON (docs/rebuild-architecture.md)
            implementation(libs.serialization.json)
        }
        // The link's socket, shared by Android and the jvm tests (OkHttp runs on both)
        val jvmAndroidMain by creating {
            dependsOn(commonMain.get())
            dependencies { implementation(libs.okhttp) }
        }
        jvmMain.get().dependsOn(jvmAndroidMain)
        androidMain.get().dependsOn(jvmAndroidMain)
        // Back closes a sheet first (plan 4.6): the same activity-compose the app uses
        androidMain.dependencies { implementation(libs.activity.compose) }
        commonTest.dependencies {
            implementation(kotlin("test"))
            implementation(libs.serialization.json)
        }
        // Pictures of the screens for the website (scripts/phone_shots), drawn on this
        // computer: Skia's Linux library, for the tests only, never in the app
        jvmTest.dependencies {
            implementation(libs.skiko.linux)
            // Every screen size, 200% text and Hindi, measured (build guide, section 10)
            implementation(libs.compose.ui.test)
        }
    }
}

// The worked examples Node, Rust and Kotlin must all agree on
val vectors = rootProject.file("../tests/vectors")
tasks.named<Test>("jvmTest") {
    inputs.dir(vectors)
    systemProperty("deck.vectors", vectors.absolutePath)
    // The real PC link with nothing behind it (pc/link/examples/stand_in_pc.rs)
    systemProperty("deck.shots", System.getProperty("deck.shots") ?: "")
    systemProperty("deck.standInPc", rootProject.file("../pc/target/debug/examples/stand_in_pc").absolutePath)
    // A failed check prints its whole message in GitHub's log, which is all we can read there
    testLogging {
        events("failed")
        exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
    }
}
