package own.localclasses

fun a() {
    class LocalClass {
        suspend fun member() { println(1) }
        fun other() {
            suspend fun deeper() { println(1) }
        }
    }
    val o = object {
        suspend fun member() { println(1) }
    }
    object Named {
        suspend fun member() { println(1) }
    }
    fun local() {
        class InLocal {
            suspend fun member() { println(1) }
        }
    }
}

val property = object {
    suspend fun member() { println(1) }
}

class Outer {
    val prop = object {
        suspend fun member() { println(1) }
    }
    fun method() = object {
        suspend fun member() { println(1) }
    }
    val lambda = {
        suspend fun inLambda() { println(1) }
    }
    init {
        suspend fun inInit() { println(1) }
    }
    val getter: Int
        get() {
            suspend fun inGetter() { println(1) }
            return 1
        }
}

interface Face {
    fun m() {
        suspend fun inInterface() { println(1) }
    }
    val p: Int get() {
        suspend fun inGetter() { println(1) }
        return 1
    }
}

suspend fun top() {
    class Inner {
        suspend fun member() { println(1) }
    }
}

fun lambdaMember() {
    run {
        class InLambda {
            suspend fun member() { println(1) }
        }
        object : Runnable {
            override fun run() {}
            suspend fun extra() { println(1) }
        }
    }
}
