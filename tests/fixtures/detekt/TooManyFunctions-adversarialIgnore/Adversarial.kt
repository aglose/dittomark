package fixtures.toomanyfunctions.adversarial.ignore

// Every threshold is 0 and every ignore option is on: the number in each message is the
// number of functions that were not ignored.

annotation class Preview
annotation class Qualified
annotation class `Two Words`
annotation class Unrelated
annotation class Generic<T>

class Deprecated {
    annotation class Nested
}

class Nested {
    annotation class Deprecated
}

interface Api {
    fun x()
}

// ignoreDeprecated: the annotation's own name is `Deprecated`.
class Deprecateds {
    @kotlin.Deprecated("") fun a() = Unit
    @`Deprecated`("") fun b() = Unit
    @field:kotlin.Deprecated("") fun c() = Unit
    @[Unrelated kotlin.Deprecated("")] fun d() = Unit
    @Nested.Deprecated fun e() = Unit
    @Unrelated @Preview fun f() = Unit
    /** doc */
    @Unrelated
    // comment
    @kotlin.Deprecated(
        ""
    )
    public
    fun g() = Unit

    fun counted1() = Unit
    @fixtures.toomanyfunctions.adversarial.ignore.Deprecated.Nested fun counted2() = Unit
    @Generic<kotlin.Deprecated> fun counted3() = Unit
    @Unrelated fun counted4() = Unit
}

// Annotations elsewhere in the function are not the function's.
class NotOnTheFunction {
    fun counted1(@Preview a: Int) = Unit
    fun counted2(): @Preview Int = 1
    fun @Preview String.counted3() = Unit
    fun <@Preview T> counted4() = Unit
    fun counted5() {
        @Preview
        fun local() = Unit
    }
    fun counted6(a: Int = @Preview 1) = Unit
    @Unrelated fun counted7() = @Preview object {}
}

// ignoreAnnotatedFunctions compares the annotation's own name with each entry as written.
class Annotated {
    @Preview fun a() = Unit
    @fixtures.toomanyfunctions.adversarial.ignore.Preview fun b() = Unit
    @`Two Words` fun c() = Unit
    @[Preview] fun d() = Unit
    @[Unrelated Preview Unrelated] fun e() = Unit
    private @Preview inline fun f() = Unit
    @Preview() @Unrelated fun g() = Unit

    @Qualified fun counted1() = Unit
    @fixtures.toomanyfunctions.adversarial.ignore.Qualified fun counted2() = Unit
    @Generic<Preview> fun counted3() = Unit
}

// ignorePrivate, ignoreInternal, ignoreOverridden.
abstract class Modifiers : Api {
    private fun a() = Unit
    internal fun b() = Unit
    override fun x() = Unit
    private inline fun c() = Unit
    @Unrelated private fun d() = Unit
    inline internal fun e() = Unit
    final override fun toString() = ""
    @Unrelated
    internal
    fun f() = Unit

    protected fun counted1() = Unit
    public fun counted2() = Unit
    open fun counted3() = Unit
    abstract fun counted4()
    fun private() = Unit
    fun internal() = Unit
    fun override() = Unit
    fun counted8(private: Int, internal: Int, override: Int) = Unit
}

private class PrivateClass {
    fun counted1() = Unit
    fun counted2() = Unit
}

internal object InternalObject {
    fun counted1() = Unit
    private fun a() = Unit
}

interface AllIgnored {
    private fun a() = Unit
    @Preview fun b()
}

enum class E {
    A {
        override fun x() = Unit
        private fun a() = Unit
        fun counted1() = Unit
    };

    abstract fun x()
    internal fun a() = Unit
}

private fun topPrivate() = Unit
internal fun topInternal() = Unit
@Preview fun topPreview() = Unit
@kotlin.Deprecated("") fun topDeprecated() = Unit
fun topCounted1() = Unit
@Unrelated fun topCounted2() = Unit
fun String.topCounted3() = Unit
