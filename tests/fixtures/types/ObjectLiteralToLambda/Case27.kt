package c27

fun interface Sam {
    fun foo()
}

class Target {
    init {
        object : Sam {
            override fun foo() {
                this@Target
            }
        }
    }
}
