package c14

class MySettingsPlugin {
    fun apply(settings: Any) {
        settings.beforeProject {
            val f = listOf<String>()
            f.map { java.io.File("soem path") }
        }
    }
        
    fun Any.beforeProject(block: (Any) -> Unit) {
        block(this)
    }
}
