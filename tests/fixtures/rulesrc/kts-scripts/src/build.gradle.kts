plugins {
    id("java")
}

dependencies {
    implementation("com.example:lib:1.2.3")
    implementation(project(":other"))
}

tasks.register("hello") {
    doLast {
        println("hello from the build")
    }
}
