package c28

fun interface Sam {
    fun foo()
}

fun a() {
    object : Sam {
        override fun foo() {
            foo()
        }
    }
}
