package c44

class A
class B
class C(val elements: Set<B>, val flag: Boolean)

class Test {
    private fun A.someMethod(
          param1: B,
          param2: Boolean = true
      ) = someMethod(setOf(param1), param2)

    private fun A.someMethod(
          param1: Set<B>,
          param2: Boolean = true
      ) = C(param1, param2)

    fun main() {
        val aInstance = A()
        aInstance.someMethod(B(), true)
        aInstance.someMethod(setOf(B(), B()), false)
    }
}
