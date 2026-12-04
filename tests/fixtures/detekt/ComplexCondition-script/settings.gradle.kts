pluginManagement {
    repositories {
        if (System.getenv("A") != null && System.getenv("B") != null) mavenLocal()
        gradlePluginPortal()
    }
}
fun helper(x: Int): Int = if (x > 0) helper(x - 1) else 0
