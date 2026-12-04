plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.app"
    compileSdk = 35

    defaultConfig {
        minSdk = 19
        targetSdk = 35
        vectorDrawables.useSupportLibrary = false
    }
}
