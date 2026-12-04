plugins {
    id("com.android.library")
}

// Libraries have no generateLocaleConfig: this script variable takes the assignment below.
var generateLocaleConfig = false

android {
    namespace = "test.lib"
    compileSdk = 36
    androidResources {
        generateLocaleConfig = true
    }
}
