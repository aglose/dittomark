// STOPSHIP in a build script
plugins {
    id("com.android.application")
}
android {
    namespace = "app.pkg"
    compileSdk = 35
    defaultConfig { minSdk = 24; targetSdk = 35 }
    lint {
        checkOnly += setOf("StopShip", "EasterEgg")
        abortOnError = false
        xmlReport = true
        checkReleaseBuilds = true
    }
}
