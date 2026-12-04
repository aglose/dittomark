class Box {
    fun a() {}
}

val box = Box()
box.also { it.a() }
val y = box.also { it.a() }
fun f() = box.also { it.a() }
box.also {
    it.a()
    println(it)
}
