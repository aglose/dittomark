plugins { id("com.android.library") }
android {
    namespace = "com.ex.lib"
    compileSdk = 37
    defaultConfig { minSdk = 24 }
    lint {
        xmlReport = true
        textReport = false
        htmlReport = false
abortOnError = false; error += "HardcodedText"
    }
}
dependencies { testImplementation("junit:junit:4.13.2") }
