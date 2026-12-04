import java.io.*
import a.`b`.c

val `x` = 1
println("$`x`")
/** [`x`] */
fun f() = when (x) { 1 -> 1; else -> 2 }
class Inh : Any()
object Obj : Object()
class Util {
    companion object { fun g() = 1 }
}
annotation class A(val v: Array<String> = arrayOf())
@A(arrayOf("q"))
class Annotated
private class UnusedInScript
when { true -> 1 else -> 2 }
