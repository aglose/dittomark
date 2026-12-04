plugins { alias(libs.plugins.android.application) }
android {
    namespace = "test.pkg"
    compileSdk = 37
    defaultConfig { minSdk = 24; targetSdk = 36 }
    buildTypes {
        release { isMinifyEnabled = true; proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro", "release-only.pro") }
        debug { proguardFiles("debug-only.pro") }
    }
    lint { checkOnly += setOf("Proguard", "ProguardSplit"); abortOnError = false; xmlReport = true }
}
