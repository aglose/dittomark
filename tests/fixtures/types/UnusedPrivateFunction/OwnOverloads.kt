package own.overloads

class Arity {
    private fun f() = 1
    private fun f(a: Int) = a
    private fun f(a: Int, b: Int) = a + b

    fun use() = f(1)
}

class SameArity {
    private fun g(a: Int) = a
    private fun g(a: String) = a.length

    fun use() = g("x")
}

class Defaults {
    private fun h(a: Int, b: Int = 0) = a + b
    private fun h(a: String) = a.length

    fun use() = h(1)
}

class Named {
    private fun k(first: Int) = first
    private fun k(second: String) = second.length

    fun use() = k(second = "x")
}

class Vararg {
    private fun v(vararg a: Int) = a.size
    private fun v(a: String) = a.length

    fun use() = v(1, 2, 3)
}

class Lambda {
    private fun l(block: () -> Unit) = block()
    private fun l(a: Int) = a

    fun use() = l { }
}

class TwoClassesA {
    private fun same() = 1
    fun use() = same()
}

class TwoClassesB {
    private fun same() = 2
}

class OtherReceiver {
    private fun append() = 1
    private fun append(a: Int) = a
    fun use(s: StringBuilder) = s.append(1)
}

private fun top(a: Int) = a
private fun top(a: String) = a

class Inner {
    private fun top(a: Int) = a + 1
    fun use() = top(1)
}

fun useTop() = top("x")
