package c11

class A {
    companion object {
        private const val MY_CONST = 42
    }

    fun a() {
        println("My const = " + MY_CONST.toLong())
    }
}
