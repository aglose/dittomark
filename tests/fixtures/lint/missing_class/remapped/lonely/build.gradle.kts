plugins {
    id("com.android.library")
}

android {
    namespace = "com.example.lonely"
    compileSdk = 35
    defaultConfig {
        minSdk = 24
    }
    lint {
        checkOnly += "MissingClass"
    }
}
