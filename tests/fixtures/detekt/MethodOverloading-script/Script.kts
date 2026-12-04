// A script's functions are not the file's.
fun a() {}
fun a(i: Int) {}
fun String.a() {}
fun String.a(i: Int) {}

class InScript {
    fun a() {}
    fun a(i: Int) {}
}

fun local() {
    class Local {
        fun a() {}
        fun a(i: Int) {}
    }
}

run {
    object : Any() {
        fun a() {}
        fun a(i: Int) {}
    }
}
