// Declares the Android plugin for the modules; lint does not lint this script.
plugins {
    id("com.android.application") version "9.6.0-alpha02" apply false
}

val custom by configurations.creating
fun group() = "org.example"

dependencies {
    custom("${group()}:root")
    custom("org.example:root:1.+")
}
