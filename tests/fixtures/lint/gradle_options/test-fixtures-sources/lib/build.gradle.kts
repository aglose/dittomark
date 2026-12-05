plugins { id("com.android.library") }
android {
    testFixtures { enable = true }
    namespace = "com.ex.lib"
    compileSdk = 37
    defaultConfig { minSdk = 24 }
    lint {
        xmlReport = true
        textReport = false
        htmlReport = false
ignoreTestFixturesSources = true
    }
}
dependencies { testFixturesImplementation("junit:junit:4.13.2"); testImplementation("junit:junit:4.13.2") }
