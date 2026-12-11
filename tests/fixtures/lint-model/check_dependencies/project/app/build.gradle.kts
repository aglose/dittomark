plugins { id("com.android.application") }
android {
    namespace = "com.ex.app"
    compileSdk = 35
    defaultConfig { minSdk = 26; targetSdk = 35 }
    compileOptions { isCoreLibraryDesugaringEnabled = true }
    lint {
        checkDependencies = true
        abortOnError = false
        xmlReport = true
        baseline = file("lint-baseline.xml")
        checkOnly += setOf("NewApi", "InlinedApi", "PrivateResource", "UseKtx")
    }
}
dependencies {
    implementation(project(":feature"))
    implementation(project(":ds"))
    implementation("androidx.core:core-ktx:1.13.0")
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs:2.1.5")
}
