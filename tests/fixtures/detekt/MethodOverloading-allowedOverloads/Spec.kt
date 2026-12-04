package fixtures.methodoverloading

class Test1 {
    fun x() {}
    fun x(i: Int) {}
    fun x(i: Int, j: Int) {}
}

class Test2 {
    fun x() { }
    fun x(i: Int) { }
}

class Outer1 {
    internal class Inner {
        fun f() {}
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    }
}

class Outer2 {

    fun f() {}

    internal class Inner {
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    }
}

object Test3 {
    fun f() {}
    fun f(i: Int) {}
    fun f(i: Int, j: Int) {}
}

object Test4 {
    fun f() {}
    fun f(i: Int) {}
}

class Test5 {
    companion object {
        fun f() {}
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    }
}

class Test6 {
    companion object {
        fun f() {}
        fun f(i: Int) {}
    }
}

class Test7 {

    fun f() {}

    companion object {
        fun f() {}
        fun f(i: Int) {}
    }
}

class A {
    fun f() {
        object : Runnable {
            override fun run() {}
            fun run(i: Int) {}
            fun run(i: Int, j: Int) {}
        }
    }
}

enum class Test8 {
    E1 {
        override fun f() {}
    },
    E2 {
        override fun f() {}
    },
    E3 {
        override fun f() {}
    };

    abstract fun f()
}

enum class Test9 {
    E {
        fun f(i: Int) {}
        fun f(i: Int, j: Int) {}
    };
    fun f() {}
}

enum class Test10 {
    E;

    fun f() {}
    fun f(i: Int) {}
    fun f(i: Int, j: Int) {}
}

class NoBody

class Test11 {
    fun f(i: Int) {}
    fun f(i: Int, j: Int) {}
}

fun top() {
    fun f() {}
    fun f(i: Int) {}
    fun f(i: Int, j: Int) {}
}
