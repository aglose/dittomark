package p

open class Base(val s: String)
class A1 internal constructor(p: String = "") : Base("a1‮") { init { "a1i‮" } }
abstract class A2 protected constructor(p: String = "") : Base("a2‮") { init { "a2i‮" } }
class Outer { inner class A3(p: String = "") : Base("a3‮") { init { "a3i‮" } } }
fun loc() { class A4(p: String = "") : Base("a4‮") { init { "a4i‮" } } }
@JvmInline value class A5(val p: String = "a5‮") { init { "a5i‮" } }
sealed class A6(p: String = "") : Base("a6‮") { init { "a6i‮" } }
class A7(p: String = "") { init { "a7i‮" }; init { "a7j‮" }; val x = "a7p‮" }
class A8(vararg p: String) { init { "a8i‮" } }
class A9(p: String = "", q: Int = 1) : Base(if (q > 0) "a9‮" else "") { init { listOf(1).map { "a9l‮" } } }
annotation class A10(val v: String = "a10‮")
class A11 constructor(p: String = "") { constructor(i: Int) : this("a11‮") ; init { "a11i‮" } }
class A12(private val p: String = "a12‮", var q: String = "a12q‮")
class Holder { val o = object : Base("a13‮") { } ; companion object { val c = "a14‮" } }
expect class A16(p: String = "")
data class A17(val p: String = "a17‮") { init { "a17i‮" } }
