plugins { id("com.android.application") }
android {
    namespace = "com.ex.app2"
    compileSdk = 35
    defaultConfig { minSdk = 21; targetSdk = 35 }
    compileOptions { isCoreLibraryDesugaringEnabled = true }
    lint {
        checkDependencies = true
        abortOnError = false
        xmlReport = true
        checkOnly += setOf("NewApi", "InlinedApi", "PrivateResource", "UseKtx")
    }
}
dependencies {
    implementation(project(":lib2"))
    implementation(project(":plain"))
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs:2.1.5")
}
