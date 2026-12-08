package test.other

// Same names as test.pkg's annotated declarations, none annotated.
val top: Int get() = 1

fun topFun(): Int = 1

val top2: Int get() = 1

fun topFun2(): Int = 1

// An annotation of the same simple name in another package.
annotation class FrequentlyChangingValue

class Fake {
    @get:FrequentlyChangingValue val a: Int get() = 1
    @FrequentlyChangingValue fun c(): Int = 1
}
