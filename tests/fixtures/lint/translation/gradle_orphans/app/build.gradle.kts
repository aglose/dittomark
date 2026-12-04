plugins { alias(libs.plugins.android.application) }
android {
    namespace = "test.pkg"
    compileSdk = 37
    defaultConfig { minSdk = 24; targetSdk = 36 }
    lint { checkOnly += setOf("ExtraTranslation", "MissingTranslation"); abortOnError = false; xmlReport = true }
}
