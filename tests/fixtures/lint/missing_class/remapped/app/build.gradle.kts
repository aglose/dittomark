plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.app"
    compileSdk = 35
    defaultConfig {
        minSdk = 24
    }
    lint {
        checkDependencies = true
        checkOnly += "MissingClass"
    }
}

dependencies {
    implementation(project(":feature"))
    implementation(project(":deep"))
}
