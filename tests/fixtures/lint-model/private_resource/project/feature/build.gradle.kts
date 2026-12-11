plugins { id("com.android.library") }
android {
    namespace = "com.ex.feature"
    compileSdk = 35
    defaultConfig { minSdk = 21 }
}
dependencies {
    implementation(project(":ds"))
    implementation("androidx.appcompat:appcompat:1.6.1")
}
