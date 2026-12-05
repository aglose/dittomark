@file:Suppress("Whatever")
package p.sup

val a: @Suppress("ForbiddenVoid") Void? = null
val b: List<@Suppress("ForbiddenVoid") Void>? = null
val c: @Suppress("ForbiddenVoid") List<Void>? = null
@Suppress("ForbiddenVoid") val d: Void? = null
fun e(@Suppress("ForbiddenVoid") x: Void) {}
val f: @Suppress("detekt.ForbiddenVoid") Void? = null
val g: @Suppress("detekt:all") Void? = null
val h: @Suppress("all") (Void) -> Unit = {}
fun i() {
    @Suppress("ForbiddenVoid")
    listOf<Void>()
}
