plugins {
    id("com.android.library")
}

android {
    namespace = "com.example.feature.ui"
    defaultConfig {
        minSdk = 19
        vectorDrawables {
            // not the support library
            generatedDensities("hdpi")
        }
    }
    buildTypes {
        release {
            vectorDrawables.useSupportLibrary = true
        }
    }
}
