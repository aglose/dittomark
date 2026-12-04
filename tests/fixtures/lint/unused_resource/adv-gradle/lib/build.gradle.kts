plugins { id("com.android.library") }
android {
    namespace = "test.lib"
    compileSdk = 35
    defaultConfig { minSdk = 24 }
    lint { checkOnly += setOf("UnusedResources", "UnusedIds"); abortOnError = false; xmlReport = true }
}
