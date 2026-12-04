plugins {
    id("com.android.application")
}

android {
    namespace = "test.qualified"
    compileSdk = 36
    buildTypes.getByName("release").isMinifyEnabled = true
    buildTypes {
        getByName("debug") {
            isShrinkResources = false
        }
    }
}
