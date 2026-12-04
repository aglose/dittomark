package cases

abstract class AbstractClass {
    abstract fun foo()
}
val foo = object : AbstractClass() {
    override fun foo() {}
}

class MyClassWithNumbers5

class NamingConventions {
}

class `NamingConventionsQuoted`

class _NamingConventions

class namingConventions {}

@Suppress("ClassNaming")
class suppressedNaming {}

@Suppress("ClassName")
class suppressedByAlias {}

@Suppress("naming")
class suppressedByRuleSet {}

data class D(val i: Int, val j: Int)
fun doStuff() {
    val (_, HOLY_GRAIL) = D(5, 4)
}

// Every kind of class or object.
object badObject
object GoodObject
interface badInterface
interface GoodInterface
enum class badEnum { A }
annotation class badAnnotation
data class bad_data(val x: Int)
value class badValue(val x: Int)
fun interface badFun { fun run() }
typealias badAlias = String
class With_Underscore
class `with spaces`
class `lowerQuoted`
class Ünicode
class Cläss
class X
class x
class X1
class A_
class `$Dollar`
/** Documented. */
class documented_bad
@Deprecated("x") internal class annotated_bad
sealed class sealed_one { class nested_in_sealed : sealed_one() }

// Inside a class or object nothing is visited.
class Outer {
    class nested_bad
    object nested_object_bad
    interface nested_interface_bad
    companion object bad_companion
    inner class inner_bad
    fun member() {
        class local_in_member_bad
    }
    val p = object { }
    enum class nested_enum_bad { A_B, c }
    init {
        class in_init_bad
    }
}
object OuterObject {
    class in_object_bad
}
interface OuterInterface {
    class in_interface_bad
}
enum class Entries { FOO_BAR, lower, Fine; }
enum class EntriesWithBody {
    FOO_BAR { override fun f() {} };
    abstract fun f()
    class in_enum_bad
}
class Outer2 { companion object {} }
class Outer3 { companion object Named }

// Local classes of top-level functions and properties are visited.
fun top() {
    class local_bad
    class LocalGood
    object local_object_bad
    val o = object { fun g() { class in_literal_bad } }
    val l = { class in_lambda_bad }
    fun inner() { class in_local_fun_bad }
    class LocalOuter { class deep_bad }
    companion object {}
    companion object local_companion_bad
}
val prop = object : Any() { }
val prop2: Any get() { class in_getter_bad; return 1 }
val lambda = { class in_top_lambda_bad }
val initialised = run { class in_initializer_bad; 1 }
fun withDefault(x: Any = object { }, y: () -> Unit = { class in_default_bad }) {}
fun expr() = object { inner class in_expr_literal_bad }
