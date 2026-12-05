package c37

@JvmInline
value class A(private val x: Int) {
    constructor(x: Int, unused: Int) : this(x)
}
