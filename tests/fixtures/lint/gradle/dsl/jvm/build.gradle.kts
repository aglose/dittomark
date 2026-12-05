plugins {
    `java-library`
}

val probe by configurations.creating
dependencies { probe("com.example:jvm:1.+") }
