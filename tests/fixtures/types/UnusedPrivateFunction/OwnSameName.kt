package own.samename

class First {
    private fun shared() = 1
}

class Second {
    private fun shared() = 2
    fun use() = shared()
}

class Third {
    private fun lone() = 1
}

class Fourth {
    fun use(t: Third) = t.toString().also { lone() }
    private fun lone(a: Int = 0) = a
}

class Ext {
    private fun Int.ext() = this
    private fun String.ext() = length
    fun use() = "a".ext()
}

class Recursive {
    private fun rec(n: Int): Int = if (n == 0) 0 else rec(n - 1)
    private fun rec(s: String): Int = s.length
}

class Refs {
    private fun r() = 1
    private fun r(a: Int) = a
    fun use(): () -> Int = this::r
}

class Lib {
    private fun println(a: Int) = a
    private fun println(a: String) = a
    fun use() = kotlin.io.println("x")
}
