plugins {
    id("com.android.library")
}

android {
    namespace = "test.lib"
    compileSdk = 36
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = false
        }
    }
}
