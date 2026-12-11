plugins {
    kotlin("jvm")
}

dependencies {
    compileOnly("dev.detekt:detekt-api:2.0.0-alpha.7")
    implementation(project(":shared"))
    testImplementation(project(":not-a-module"))
}
