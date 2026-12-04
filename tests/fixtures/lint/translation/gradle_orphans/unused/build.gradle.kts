plugins { alias(libs.plugins.android.library) }
android {
    namespace = "test.unused"
    compileSdk = 37
    defaultConfig { minSdk = 24 }
}
