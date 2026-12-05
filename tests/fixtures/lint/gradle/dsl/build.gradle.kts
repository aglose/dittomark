plugins {
    id("com.android.application") version "9.6.0-alpha02" apply false
}

val probe by configurations.creating
dependencies { probe("com.example:root:1.+") }
