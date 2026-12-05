package c8

fun test() {
    val commonVal = 1
    class LocalClass {
        private val commonVal: Int = 42
        fun foo() = println(commonVal)
    }
}
