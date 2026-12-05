package p.kdoc

/** See [Void]. */
val a: Int = 1
fun f() {
    val x: dynamic = null
    val y: @Unknown Void? = null
    val z: @Unknown() List<Void>? = null
}
context(a: Void)
fun g() {}
