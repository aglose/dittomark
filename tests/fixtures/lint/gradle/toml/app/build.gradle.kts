plugins {
    alias(libs.plugins.android.application)
}

android {
    namespace = "test.pkg"
    compileSdk = 37
    defaultConfig {
        minSdk = 24
        targetSdk = 36
    }
    lint {
        checkOnly += "UseTomlInstead"
        abortOnError = false
        xmlReport = true
    }
}

fun platformName(): String = System.getProperty("os.name")

val local = when {
    platformName().startsWith("Mac") -> "mac"
    else -> "other"
}

val custom by configurations.creating

dependencies {
    implementation(libs.androidx.core)
    custom(libs.androidx.core.get().toString() + ":" + platformName())
    custom(libs.androidx.core.get().toString() + ":" + local)
    custom("${libs.androidx.core.get().group}:extra:" + platformName())
    custom("${platformName()}:extra")
    custom("org.example:name-${local}")
    custom(libs.androidx.core.get().toString() + ":" + "literal")
    custom(libs.androidx.core.get().toString())
    custom(platform("${platformName()}:bom"))
    constraints {
        implementation("${platformName()}:constrained")
    }
}
