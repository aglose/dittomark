plugins {
    id("com.android.application")
}

android {
    namespace = "test.minify"
    compileSdk = 36
    buildTypes {
        release {
            isMinifyEnabled = true
        }
    }
}
