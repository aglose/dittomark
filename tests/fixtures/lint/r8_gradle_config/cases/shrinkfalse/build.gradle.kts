plugins {
    id("com.android.application")
}

android {
    namespace = "test.shrinkfalse"
    compileSdk = 36
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = false
        }
        debug {
            isShrinkResources = false
        }
    }
}
