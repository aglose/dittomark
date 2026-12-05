plugins {
    id("conv.android.application")
}

android {
    namespace = "test.app"
    compileSdk = 37
    defaultConfig {
        minSdk = 24
    }
    lint {
        checkOnly += listOf("UseTomlInstead", "GradleDynamicVersion")
        abortOnError = false
        xmlReport = true
    }
}

val custom by configurations.creating
fun group() = "org.example"

dependencies {
    custom("${group()}:app")
    custom("org.example:app:1.+")
}
