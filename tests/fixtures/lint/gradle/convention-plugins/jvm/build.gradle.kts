plugins {
    `java-library`
}

val custom by configurations.creating
fun group() = "org.example"

dependencies {
    custom("${group()}:jvm")
    custom("org.example:jvm:1.+")
}
