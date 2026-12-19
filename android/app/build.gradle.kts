plugins {
    id("com.android.application")
    id("kotlin-android")
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "io.github.anthkeller.yaas.xr"
    compileSdk = 35
    ndkVersion = "27.0.12077973"

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = JavaVersion.VERSION_17.toString()
    }

    defaultConfig {
        applicationId = "io.github.anthkeller.yaas.xr"
        // Samsung Galaxy XR runs Android XR (API 34+) on Snapdragon XR2+ Gen 2
        minSdk = 34
        targetSdk = 35
        versionCode = flutter.versionCode
        versionName = flutter.versionName

        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    packaging {
        jniLibs {
            // Extract libhub.so and bundled arm64 CLI helpers (libadb.so, librclone.so, lib7zz.so)
            // into nativeLibraryDir so SELinux permits execve() on Android 14/15 XR.
            useLegacyPackaging = true
        }
    }

    buildTypes {
        release {
            // Debug-signed for immediate adb install / sideloading on Galaxy XR
            signingConfig = signingConfigs.getByName("debug")
            isMinifyEnabled = false
            isShrinkResources = false
        }
    }
}

flutter {
    source = "../.."
}

// Rinf / Cargokit cross-compilation hook for native/hub (aarch64-linux-android)
apply(from = "../../native/hub/cargokit/gradle/plugin.gradle")
cargokit {
    manifestDir = "../../native/hub"
    libname = "hub"
}
