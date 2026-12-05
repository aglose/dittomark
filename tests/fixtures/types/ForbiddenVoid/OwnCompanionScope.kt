package p.companion2

class C {
    private companion object Named {
        class Void
        val a: Void? = null
    }
    val b: Void? = null
    init {
        val c: Void? = null
    }
}
fun C.ext(v: Void?) {}
val after: Void? = null

class D {
    companion object {
        typealias Void = String
    }
    val b: Void? = null
}
class E {
    companion {
        class Void
    }
    val b: Void? = null
}
class F {
    typealias Void = String
    val b: Void? = null
}
