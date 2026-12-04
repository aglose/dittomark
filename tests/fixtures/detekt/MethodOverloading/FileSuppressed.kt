@file:Suppress("MethodOverloading")

package fixtures.methodoverloading

fun top() {}
fun top(p0: Int) {}
fun top(p0: Int, p1: Int) {}
fun top(p0: Int, p1: Int, p2: Int) {}
fun top(p0: Int, p1: Int, p2: Int, p3: Int) {}
fun top(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
fun top(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}

class InSuppressedFile {
    fun x() {}
    fun x(p0: Int) {}
    fun x(p0: Int, p1: Int) {}
    fun x(p0: Int, p1: Int, p2: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
}
