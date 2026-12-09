// What real lint reports and greenlight leaves out: coordinates with a template, version ranges,
// a Unicode escape.
plugins {
    id("com.android.application")
}

android {
    namespace = "test.gap"
    compileSdk = 37
    lint {
        checkOnly += listOf("GradleDynamicVersion", "UseOfBundledGooglePlayServices", "InstantAppDeprecation")
        abortOnError = false
        xmlReport = true
    }
}

val probe by configurations.creating
val dep = "11.0.0"
val grp = "com.google.android.gms"

dependencies {
    probe("com.google.android.gms:play-services:[6.0,8.0)")
    probe("com.google.android.gms:play-services:[7.0,8.0)")
    probe("com.google.android.gms:play-services:(,8.0)")
    probe("com.google.android.gms:play-services:$dep")
    probe("com.google.android.gms:play-services:${dep}")
    probe("$grp:play-services:8.1.0")
    probe("com.google.android.gms:play-services-instantapps:$dep")
    probe("com.example:$dep:2.+")
    probe("com.example:m:$dep+")
    probe("com.example:esc:1.+")
    // Reported by both.
    probe("com.google.android.gms:play-services:8.0.0")
}
