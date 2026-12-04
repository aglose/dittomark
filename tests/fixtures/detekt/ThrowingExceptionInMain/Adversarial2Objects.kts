object O {
    object N { @JvmStatic fun main() { throw IllegalStateException("n") } }
    val x = object { @JvmStatic fun main() { throw IllegalStateException("x") } }
}
val l = { object L { @JvmStatic fun main() { throw IllegalStateException("l") } } }
class K(val a: Any = object { @JvmStatic fun main() { throw IllegalStateException("k") } })
interface I { companion object { @JvmStatic fun main() { throw IllegalStateException("i") } } }
enum class E { A; companion object { @JvmStatic fun main() { throw IllegalStateException("e") } } }
try {} catch (e: Exception) {}
try {} finally { throw IllegalStateException("f") }
try {} catch (e: IllegalStateException) { throw e }
when (1) { else -> object M { @JvmStatic fun main() { throw IllegalStateException("m") } } }
