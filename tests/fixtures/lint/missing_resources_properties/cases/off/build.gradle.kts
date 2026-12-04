plugins {
    id("com.android.application")
}

android {
    namespace = "test.off"
    compileSdk = 36
    androidResources {
        generateLocaleConfig = false
    }
}
