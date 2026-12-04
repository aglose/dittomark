@file:Suppress("a‮")
package p

annotation class Ann(val v: String, val w: Array<String> = [])

@Deprecated("dep‮")
class Baz @Ann("ctor‮") constructor() {
    @Ann("m‮", ["arr‮"])
    fun g(@Ann("p‮") x: Int) {
        @Ann("local‮") val y = 1
        val z = listOf("call‮")
        when (x) { else -> "when‮" }
    }
    val q: @Ann("type‮") Int = 1
}
/**/
