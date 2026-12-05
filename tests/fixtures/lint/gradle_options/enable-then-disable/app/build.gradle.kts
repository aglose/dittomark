plugins { id("com.android.application") }
android {
    namespace = "com.ex"
    compileSdk = 37
    defaultConfig { minSdk = 24; targetSdk = 37 }
    lint {
        xmlReport = true
        textReport = false
        htmlReport = false
enable += "LogConditional"; disable += "LogConditional"; disable += "HardcodedText"; enable += "HardcodedText"
    }
}
dependencies { testImplementation("junit:junit:4.13.2") }
