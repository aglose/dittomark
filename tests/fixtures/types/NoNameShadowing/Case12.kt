package c12

class MySettingsPlugin {
    fun apply(settings: Any) {
        settings.beforeProject {
            val f = listOf<String>()
            f.map { java.io.File(it) }
        }
    }
        
    fun Any.beforeProject(block: Any.() -> Unit) {
        this.block()
    }
}
