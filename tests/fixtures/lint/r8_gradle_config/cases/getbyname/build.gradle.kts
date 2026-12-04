plugins {
    id("com.android.application")
}

android {
    namespace = "test.getbyname"
    compileSdk = 36
    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
        }
        getByName("debug") {
            isShrinkResources = false
        }
    }
}
