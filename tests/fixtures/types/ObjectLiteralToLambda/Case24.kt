package c24

fun interface Sam {
    fun foo()
}

fun Sam.bar() {}

fun aa() {
    object : Sam {
        override fun foo() {
            bar()
        }
    }
}
