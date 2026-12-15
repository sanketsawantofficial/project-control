// The phone app, in Kotlin with Compose Multiplatform (docs/rebuild.md).
// shared: the messages, the signing and the screens (Android now, iPhone later).
// androidApp: the Android app around them.
// wearApp: the watch deck, a Wear OS app that talks only to the phone app.
pluginManagement {
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google {
            content {
                includeGroupByRegex("com\\.android.*")
                includeGroupByRegex("com\\.google.*")
                includeGroupByRegex("androidx.*")
            }
        }
        mavenCentral()
    }
}

rootProject.name = "phone"
include(":shared", ":androidApp", ":wearApp")
