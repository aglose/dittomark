package c44

abstract class Base { abstract fun foo() }
fun outer(used: Int) {
    val obj = object : Base() {
        override fun foo() { println(used) }
    }
    println(obj)
}
