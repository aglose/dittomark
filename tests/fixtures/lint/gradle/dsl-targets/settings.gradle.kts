pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "fixture"
include(":app")
include(":dsl")
include(":man32")
include(":man36")
include(":mansup")
include(":sup")
include(":supfile")
include(":wear")
include(":weardep")
include(":wearlib")
