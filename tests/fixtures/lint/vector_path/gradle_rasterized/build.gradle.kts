plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.app"
    defaultConfig {
        minSdk = 19
        vectorDrawables.generatedDensities("hdpi")
    }
}
