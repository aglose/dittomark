pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "agp1"
include(":app", ":feature", ":ds", ":plain", ":lib2", ":app2")
