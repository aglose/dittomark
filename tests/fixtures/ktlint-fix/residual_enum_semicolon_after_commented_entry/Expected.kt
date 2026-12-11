package p

enum class EnumA {
    A,

    B,

    ;

    fun f() = 1
}

enum class EnumB {
    /** a */
    A,

    /** b */
    B,

    ;

    fun f() = 1
}

enum class EnumC {
    A,

    // b
    B,

    ;

    fun f() = 1
}

enum class EnumD(
    val x: Int,
) {
    A(1),

    @Deprecated("x")
    B(2),
    ;

    fun f() = 1
}

enum class EnumE {
    A,

    /**
     * b
     */
    B,

    ;

    companion object {
        const val X = 1
    }
}

enum class EnumF {
    A,

    // b
    B,

    ;

    fun f() = 1
}

enum class EnumG {
    A,

    // b
    B {
        override fun f() = 2
    }, ;

    open fun f() = 1
}

enum class EnumH(
    val x: Int,
) {
    A(1),

    // b
    B(
        2,
    ),
    ;

    fun f() = 1
}
