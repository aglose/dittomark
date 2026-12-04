package adversarial

annotation class Ann

enum class Soft { open, data, value, inner, annotation, enum, companion, get, set, field, by, where, out, vararg }
enum class Upper { Open, Data, VALUE }
enum class Quoted { `a`, `A b`, `A`, `ok_NAME` }
enum class Annotated { @Ann bad_annotated, @Deprecated("x") Good, @Suppress("EnumNaming") suppressed_bad, @Suppress("EnumEntryName") alias_bad }
enum class WithArgs(val x: Int) { bad_arg(1), Good(2), also_bad(3) { }, }
enum class WithBody {
    first_bad {
        override fun f() {}
    },
    Second {
        override fun f() {
            // An enum declared inside an entry is not visited.
            enum class Deep { deep_bad }
        }
    };
    abstract fun f()
    enum class Nested { nested_bad }
    class C { enum class InClass { in_class_bad } }
    companion object { enum class InCompanion { in_companion_bad } }
    fun g() { enum class Local { local_bad } }
}
enum class Trailing { a, b, }
enum class Semi { a; }
enum class SemiOnly { ; fun f() {} }
enum class Empty
enum class EmptyBody { }
enum class OneLine { a, B, c; fun f() = 1 }
enum class Commented {
    /** doc */ doc_bad,
    // line
    line_bad,
    /* block */ block_bad
}
enum class Unicode { É, é, Ünï, A_B, _A, A1, a1, `1a` }
@Suppress("EnumNaming") enum class SuppressedEnum { suppressed_a }
enum class SuppressedInside { @Suppress("naming") by_set, @Suppress("all") by_all, not_suppressed }
fun local() {
    enum class LocalEnum { local_entry }
    val o = object { }
}
val lambda = { enum class InLambda { in_lambda } }
class Outer { enum class Inner { inner_bad; enum class Deeper { deeper_bad } } }
object Obj { enum class InObject { in_object_bad } }
interface Iface { enum class InInterface { in_interface_bad } }
enum class WithInit { a; init { println() } }
enum class WithConstructor { a; constructor() }
enum class EntryWithNested {
    outer_bad {
        val x = object { }
        inner class InEntry
    },
    Fine
}
class NotEnum { val a = 1 }
enum class Generic<T> { a }
enum class Implements : Runnable { run_bad { override fun run() {} } }
