package p.sup2

val a: List<@Suppress("ForbiddenVoid") String> = emptyList()
val b: Map<@Suppress("ForbiddenVoid") String, Void>? = null
class C<@Suppress("ForbiddenVoid") T : Void>
fun d(x: Any) = x as @Suppress("ForbiddenVoid") Void
class E : @Suppress("ForbiddenVoid") Comparable<Void>
fun f() {
    listOf<@Suppress("ForbiddenVoid") Void>()
}
val g: @receiver:Suppress("ForbiddenVoid") Void? = null
