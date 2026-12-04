package ncv

internal class C1 {
    /** doc */
    public class N1
    // plain
    public class N2
    /* block */ public object N3
    @Suppress("x") public interface N4
    public enum class N5 { A }
    public companion object
    public data class N6(val x: Int)
    public annotation class N7
    public fun interface N8 { fun f() }
    public sealed class N9 {
        public class Deep
    }
    private class N10
    class N11
    public inner class N12
    public data object N13
    public value class N14(val x: Int)
    public typealias T = Int
    fun f() {
        public class Local
    }
    val o = object {
        public class InLit
    }
}

internal enum class E1 {
    A, B {
        public class InEntry
    };
    public class N1
    public enum class Ne { X }
}

internal object O1 {
    public class N
}

internal interface I1 {
    public class N
}

internal sealed interface I2 {
    public class N
}

internal annotation class An {
    public class N
}

internal data class D(val x: Int) {
    public class N
    // comment

    public class N2
}

class NotInternal {
    public class N
}

internal abstract class Ab {
    @Deprecated("x")
    // c
    public class N
}

private class Priv {
    public class N
}

@Suppress("NestedClassesVisibility")
internal class Supp {
    public class N
}

internal class Supp2 {
    @Suppress("NestedClassesVisibility")
    public class N
}

internal expect class Ex {
    public class N
}

internal class Generic<T> where T : Any {
    public class N
}

internal class WithCompanion {
    public companion object Named {
        public class Deep
    }
}

internal inline class Inl(val x: Int)
internal fun interface FI { fun f() }
internal class Last { public class N }
