// A script's functions are not top-level: the file is never reported.
fun a() {}
fun b() {}
fun c() {}

class InScript {
    fun a() {}
    fun b() {}
}

object ObjInScript {
    fun a() {}
    fun b() {}
}

interface IfaceInScript {
    fun a()
    fun b()
}

enum class EnumInScript {
    X {
        fun a() {}
        fun b() {}
    };
    fun a() {}
    fun b() {}
}

fun local() {
    class NotSeen {
        fun a() {}
        fun b() {}
    }
}

val lit = object {
    fun a() {}
    fun b() {}
}

run {
    class InStatement {
        fun a() {}
        fun b() {}
    }
}

println(a())
