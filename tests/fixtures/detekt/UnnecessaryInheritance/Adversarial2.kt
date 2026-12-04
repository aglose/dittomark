package p

class A : Any/* c */()
class B : @Ann Any()
class C : Any( )
class D :
    Any()
enum class E : Any() { X }
interface I : Any()
annotation class Ann : Any()
object O : Object(), Any()
fun f() = object : Any() {}
val v by lazy { object : Any() {} }
class Gen<T> : Any() where T : Any
class F constructor() : Any()
class G() : Any() { }
sealed class S : Any()
class Ctx : context(Int) Any()
typealias Al = Any
class H : Al()
@Suppress("UnnecessaryInheritance") object Sup : Any()
private /* c */ object Priv : Any()
fun outer() {
    fun inner() {
        object : Any() {}
    }
    data class LocalData(val x: Int) : Object()
}
