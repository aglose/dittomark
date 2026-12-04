package p

// Without a containing class with a name, the pattern is never compiled.
lateinit var top: String

object O {
    lateinit var inObject: String

    fun f() {
        lateinit var local: String
    }
}

fun g() {
    lateinit var local: String
    val o = object {
        lateinit var inLiteral: String
    }
}

class {
    lateinit var inNameless: String
}
