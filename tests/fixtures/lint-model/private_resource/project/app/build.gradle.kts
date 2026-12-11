plugins { id("com.android.application") }
android {
    namespace = "com.ex.app"
    compileSdk = 35
    defaultConfig { minSdk = 26; targetSdk = 35 }
    lint {
        checkDependencies = true
        abortOnError = false
        xmlReport = true
        checkOnly += setOf("PrivateResource")
    }
}
dependencies {
    implementation(project(":feature"))
    implementation(project(":ds"))
    implementation("androidx.appcompat:appcompat:1.6.1")
}
