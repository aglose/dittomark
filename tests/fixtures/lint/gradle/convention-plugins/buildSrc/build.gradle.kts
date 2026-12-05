plugins {
    `java-gradle-plugin`
}

gradlePlugin {
    plugins {
        create("androidApplication") {
            id = "conv.android.application"
            implementationClass = "AndroidApplication"
        }
    }
}
