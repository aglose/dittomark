package c23

fun interface Sam {
    fun foo()
}

fun aa() {
    object : Sam {
        override fun foo() {
            this
        }
    }
}
