package demo.lib

class Helper {
    fun compute(a: Int): Int {
        when (a) {
            1 -> { println("one") }
            else -> println("many")
        }
        return a * 365
    }
}
