plugins {
    id("com.android.application")
}

android {
    namespace = "test.minifylast"
    compileSdk = 36
    buildTypes {
        release {
            isMinifyEnabled = true
        }
        create("staging") {
            isMinifyEnabled = true
        }
        getByName("debug") {
            isMinifyEnabled = false
        }
    }
}
