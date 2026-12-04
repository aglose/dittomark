package adversarial

annotation class Ann(val f: () -> Unit = {})

class Foo
class Bar
class FooBar
class FooBarBaz
class FOO
class foo
class fOO
class Xifoo
class ServiceImpl
class Impl
class AA
class AAA
class A
class AB
class ABCD
class `A.B`
class `A+`
class `a.b`
class UserManager
class Manager
class ManagerFactory
class TestCase
class TestXCases
class TestCases
class Any
class Local
class LocalThing
class in_snake
class Quoted
class `Quoted`
class `Quoted Name`
class `$Dollar`
class X
class YZ
class W
class WVV
class WVVV
class Q1
class Q12
class `Double"Quote`
class D42
class Plain
class PlainOldGlob
class `123`
class Companion
class `object`
class Fine_name
class fine

object Foo2 { class Foo }
object `Foo`
interface Bar
enum class Foo { Foo, Bar; class Bar }
annotation class Foo
data class Foo(val Foo: Int)
value class Bar(val x: Int)
fun interface Foo { fun Foo() }
sealed interface Foo
data object Bar
typealias Foo = String
fun Foo() {}
val Foo = 1
fun <Foo> generic(Foo: Foo) {}
class Generic<Foo>
class Outer {
    class Foo
    object Bar
    interface Foo
    companion object
    companion object Foo
    inner class Bar
    fun member() { class Foo }
    val p = object { }
    init { class Foo }
}
companion object
companion object Foo
fun local() {
    class Foo
    object Bar
    interface Foo
    companion object {}
    companion object Foo
    val o = object { inner class Foo }
    val l = { class Bar }
    fun inner() { class Foo }
    class LocalOuter { class Foo }
    @Suppress("ForbiddenClassName") class Bar
    @Ann class Foo
    data class Foo(val x: Int)
    enum class Bar { Foo }
}
val prop = run { class Foo }
val getter: Int get() { class Bar; return 1 }
fun withDefault(x: () -> Unit = { class Foo }) {}
@Ann({ class Foo }) fun annotatedFun() {}
@Ann({ class Foo }) class AnnotatedClass
@Suppress("ForbiddenClassName") class Foo
@Suppress("naming") class Foo
@Suppress("ClassNaming") class Foo
/** doc */ class Foo
class /* c */ Foo
class
    Foo
private class Foo
internal abstract class Foo<T> : Any()
expect class Foo
