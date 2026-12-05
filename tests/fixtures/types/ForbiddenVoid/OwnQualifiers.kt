package p.cls

val a = Array<Void>::class
val b = List<Void>::class.java
val c = Map<String, Void>::size
val d = Class<Void>::getName
fun <T> g(): T = null!!
val e = g<Void>().toString()
val f = unknown.x<Void>
val h = Foo<Void>::bar
fun i() {
    val x = this@i<Void>
}
val j = listOf<Void>().map<Void, Void> { it }
val k: List<Void> get() = emptyList<Void>()
