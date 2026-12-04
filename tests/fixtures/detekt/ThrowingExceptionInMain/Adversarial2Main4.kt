package adv

object O1 {
    @[JvmStatic Deprecated("")] fun main() { throw Exception() }
    @kotlin.jvm.JvmStatic fun main(a: Array<String>) { throw Exception() }
    @get:JvmStatic fun main(b: Array<String>) { throw Exception() }
    @JvmStatic() fun main(vararg c: String) { throw Exception() }
    @`JvmStatic` fun main(c: Array<String >) { throw Exception() }
    object Nested { @JvmStatic fun main() { throw Exception() } }
    data object D { @JvmStatic fun main() { throw Exception() } }
    @JvmStatic external fun main(x: Array<String>, y: Int)
    @JvmStatic fun main(x: Array<String>?) { throw Exception() }
    @JvmStatic fun main(x: Array<kotlin.String>) { throw Exception() }
    @JvmStatic fun main(x: (Array<String>)) { throw Exception() }
    @JvmStatic fun main(vararg x: String?) { throw Exception() }
    @JvmStatic fun main(x: Array<String> = arrayOf()) { throw Exception() }
    @JvmStatic fun main(x: Array< String>) { throw Exception() }
    @JvmStatic inline fun main(crossinline x: Array<String>) { throw Exception() }
}
interface I1 { companion object { @JvmStatic fun main() { throw Exception() } } }
@Target(AnnotationTarget.CLASS) annotation class W(val v: Int)
@W(object { @JvmStatic fun main() { throw Exception() } }.hashCode())
class K1
class K2 {
    @W(object { @JvmStatic fun main() { throw Exception() } }.hashCode())
    fun x() {}
}
class K3(val y: Any = object { @JvmStatic fun main() { throw Exception() } })
class K4 : Base(object { @JvmStatic fun main() { throw Exception() } })
open class Base(x: Any)
val k5 = object { @JvmStatic fun main() { throw Exception() } }
object K6 { val k = object { @JvmStatic fun main() { throw Exception() } } }
enum class K7(x: Any) { A(object { @JvmStatic fun main() { throw Exception() } }) }
object K8 {
    @JvmStatic fun main() {
        val l = { throw Exception() }
    }
}
object K9 { @JvmStatic fun main() = run { if (true) throw Exception() } }
object K10 { @JvmStatic private fun main() { throw Exception() } }
object K11 { @JvmStatic protected fun main() { throw Exception() } }
object K12 { @JvmStatic internal public fun main() { throw Exception() } }
object K13 { @JvmStatic override fun main() { throw Exception() } }
object K14 { @JvmStatic public fun main() { throw Exception() } }
