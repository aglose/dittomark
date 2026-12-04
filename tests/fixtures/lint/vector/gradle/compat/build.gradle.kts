plugins {
    id("com.android.application")
}

android {
    namespace = "test.compat"
    compileSdk = 36
    defaultConfig {
        minSdk = 19
        vectorDrawables.useSupportLibrary = true
    }
}
