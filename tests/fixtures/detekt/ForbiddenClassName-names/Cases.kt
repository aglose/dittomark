package cases

class Manager {} // violation
class Provider {} // violation
class Holder
class manager
class TestManagerUtil {}
class ManagerX
class XManager
class `Manager`
object Provider
interface Manager
enum class Manager { Provider, Other }
annotation class Provider
data class Manager(val x: Int)
typealias Manager = String

@Suppress("ForbiddenClassName")
class Manager

/** Documented. */
@Deprecated("x")
internal abstract class Provider

// Inside a class or object nothing is visited.
class Outer {
    class Manager
    object Provider
    companion object Manager
    fun f() {
        class Provider
    }
}
object OuterObject {
    class Manager
    companion object {}
}

// A companion object without a name is called Companion, unless it is at top level.
companion object {}
class WithCompanion { companion object {} }
fun local() {
    class Manager
    object Provider
    companion object {}
    val o = object { inner class Manager }
    val l = { class Provider }
}
val literal = object {}
object Companion
