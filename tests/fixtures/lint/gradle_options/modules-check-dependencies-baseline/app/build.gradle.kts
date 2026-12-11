plugins { id("com.android.application") }
android {
    namespace = "com.ex.app"
    compileSdk = 37
    defaultConfig { minSdk = 24; targetSdk = 37 }
    lint {
        xmlReport = true
        textReport = false
        htmlReport = false
checkDependencies = true; warningsAsErrors = true
        baseline = file("lint-baseline.xml")
    }
}
dependencies { implementation(project(":lib")); testImplementation("junit:junit:4.13.2") }
