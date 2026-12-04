plugins {
    id("com.android.application")
}

android {
    namespace = "test.shrinktrue"
    compileSdk = 36
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
        }
    }
}
