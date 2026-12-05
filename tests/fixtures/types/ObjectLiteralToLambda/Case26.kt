package c26

fun interface Sam {
    fun foo()
}

fun aa() {
    object : Sam {
        override fun foo() {
            object : Sam {
                override fun foo() {
                    this
                }
            }
        }
    }
}
