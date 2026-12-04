// A comment at the top.

/** Doc. */
fun top() {}
fun top(p0: Int) {}
fun top(p0: Int, p1: Int) {}
fun top(p0: Int, p1: Int, p2: Int) {}
fun top(p0: Int, p1: Int, p2: Int, p3: Int) {}
fun top(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
fun top(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}

fun holder() {
    fun local() {}
    fun local(p0: Int) {}
    fun local(p0: Int, p1: Int) {}
    fun local(p0: Int, p1: Int, p2: Int) {}
    fun local(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun local(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun local(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
}
