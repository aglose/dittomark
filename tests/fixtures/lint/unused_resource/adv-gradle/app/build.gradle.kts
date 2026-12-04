plugins { id("com.android.application") }
android {
    namespace = "test.pkg"
    compileSdk = 35
    defaultConfig {
        applicationId = "test.pkg"; minSdk = 24; targetSdk = 35
        manifestPlaceholders["ph"] = "@string/g_placeholder"
    }
    lint { checkDependencies = true; checkOnly += setOf("UnusedResources", "UnusedIds"); abortOnError = false; xmlReport = true }
}
dependencies {
    implementation(project(":lib"))
    testImplementation("junit:junit:4.13.2")
}
