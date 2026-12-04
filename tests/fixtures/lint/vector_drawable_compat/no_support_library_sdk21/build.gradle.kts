plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.app"
    compileSdk = 35

    defaultConfig {
        minSdk = 21
        targetSdk = 35
        vectorDrawables.useSupportLibrary = false
    }
}
