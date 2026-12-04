class A {

    val x = 1
}
class B {
    // c

    val y = 2
}
class C {
  
    fun f() {

        val o = object {

            val z = 1
        }
    }
}
enum class E {

    X {

        override fun toString() = "x"
    },
}
object O { /* c */

    val w = 1
}
interface I {


    fun g()
}
