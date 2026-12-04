package p

class Foo(@get:JvmName("Foo") val x: Int, @param:JvmName("Foo") val y: Int, @get:JvmName("Foo") z: Int) {
    internal fun Foo() {}
    @PublishedApi internal fun Foo(a: Int) {}
    @JvmName("Foo") internal fun a(a: Long) {}
    fun Foo(x: UInt) {}
    @JvmName("baz") fun Foo(s: String) {}
    @JvmName(name = "Foo") fun b() {}
    @JvmName("F" + "oo") fun c() {}
    @kotlin.jvm.JvmName("Foo") fun d() {}
    @JvmName("Bar") fun e() {}
    @get:JvmName("Foo") val bar: Int get() = 1
    @get:JvmName("Foo") val bar2: Int = 1
    @get:JvmName("Foo") @set:JvmName("Foo") var r: Int = 1
    internal val q: Int @JvmName("Foo") get() = 1
    var baz: Int
        @JvmName("Foo") get() = 1
        set(v) {}
    val baz2: Int
        /** doc */ @JvmName("Foo") get
    @set:JvmName("Foo") var qux: Int = 1
    @JvmSynthetic fun Foo(c: CharSequence) {}
    inline fun <reified T> Foo(t: T) {}
    private fun Foo(a: Short) {}
    protected fun Foo(a: Byte) {}
    fun Foo(r: Result<Int>) {}
}
private class P { internal fun P() {} }
interface I { fun I() {} }
