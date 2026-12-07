package test.pkg

class ToggleCase {
    val a = 1
    fun f(x: Int): Int {
        val v =
            when (x) {
                1 -> {
                    println(1)
                    10
                }

                else -> {
                    println(0)
                    20
                }
            }
        return v
    }
}
