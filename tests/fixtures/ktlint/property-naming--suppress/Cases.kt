package a

class A {
    @Suppress("PropertyName")
    val Bad1 = 1

    @Suppress("ConstPropertyName")
    val Bad2 = 2

    @Suppress("ObjectPropertyName")
    val Bad3 = 3

    @Suppress("PrivatePropertyName")
    val Bad4 = 4

    @Suppress("ClassName")
    val Bad5 = 5

    val Bad6 = 6

    companion object {
        @Suppress("PropertyName")
        const val bad7 = 7
        const val bad8 = 8
    }
}
