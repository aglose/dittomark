package kinds

/**
 * Documented and unused.
 */
private class Documented

// A comment above
private class Commented

@Deprecated("x")
private class Annotated

private interface UnusedInterface
private enum class UnusedEnum { A }
private annotation class UnusedAnnotation
private data class UnusedData(val x: Int)
private sealed class UnusedSealed
private abstract class UnusedAbstract
private value class UnusedValue(val x: Int)
private fun interface UnusedFunInterface { fun f() }
private object UnusedObject
private typealias UnusedAlias = Int

@Suppress("unused")
private class SuppressedByAlias

@Suppress("UnusedPrivateClass")
private class SuppressedById

@Suppress("UNUSED")
private class NotSuppressed

class Outer {
    private class Nested
    private inner class Inner
    private interface NestedInterface
    protected class Protected
    internal class Internal
    companion object {
        private class InCompanion
    }
    object Named {
        private class InObject
    }
    fun local() {
        private class Local
        class NotPrivateLocal
    }
    val literal = object {
        private class InLiteral
    }
    private class UsedNested
    val u = UsedNested()
}

private
class SplitModifier

public class NotPrivate
internal class InternalTop
private class `Backticked And Unused`
enum class Entries {
    A, private B, C {
        private class InEntry
    }
}
