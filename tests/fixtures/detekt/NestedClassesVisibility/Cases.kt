package cases

internal class Outer {
    /** Doc comment: the finding is at the comment. */
    public interface A
    // A plain comment directly above.
    public object B

    // Not directly above: a blank line follows.

    public class C
    @Deprecated("x") public data class D(val x: Int)
    public enum class E { One }
    public companion object Comp
    public fun notAClass() {}
    public val notAClassEither = 1
    public typealias T = Int
    class Inner { public class Deep }
    @Suppress("NestedClassesVisibility")
    public class Suppressed
    public inner class In
    public annotation class Ann
    public fun interface Fi { fun f() }
    public sealed class S
}

internal object OuterObject {
    public class NotReported
}

internal interface OuterInterface {
    public class NotReported
}

internal enum class OuterEnum {
    A { }, B;
    public class C
    public object O
}

internal fun interface OuterFun {
    fun f()
    public class NotReported
}

class PublicOuter { public class C }
private class PrivateOuter { public class C }
internal abstract class Abs { public class C }
internal data class Data(val x: Int) { public class C }
fun f() {
    internal class Local { public class C }
}
