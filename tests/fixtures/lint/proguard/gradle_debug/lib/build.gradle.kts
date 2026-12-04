plugins { alias(libs.plugins.android.library) }
android {
    namespace = "test.lib"
    compileSdk = 37
    defaultConfig { minSdk = 24; consumerProguardFiles("consumer-rules.pro") }
    buildTypes { release { proguardFiles("lib-rules.pro") } }
    lint { checkOnly += setOf("Proguard", "ProguardSplit"); abortOnError = false; xmlReport = true }
}
