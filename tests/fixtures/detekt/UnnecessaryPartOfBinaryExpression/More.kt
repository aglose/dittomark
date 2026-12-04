package cases

import kotlinx.coroutines.GlobalScope as GS
import java.lang.Integer as Int2

class Foo {
    fun bar() {}
    fun baz(): Foo = this
    var x = 1
}

// --- UnnecessaryTypeCasting / UseLet / UnnecessaryPartOfBinaryExpression mixes ---
fun mixes(any: Any?, a: Boolean) {
    val r1 = if (any as? String != null) null else 1
    val r2 = if (any as? String == null) null else 1
    val r3 = if (any != null) any else { null /* c */ }
    val r4 = if (any != null) any else { null; }
    val r5 = if (any != null) any else { ; null }
    val r6 = if (any != null) any else @Suppress("x") null
    val r7 = if (any == null) { @Suppress("x") null } else any
    val r8 = if (null == any as? String) null else any
    val r9 = if (any as? String != null || any as? String != null) 1 else 2
    val r10 = any as? String != null && any as? String != null
    val r11 = if (any == null) null else if (any == null) null else null
    val r12 = if (any === null) { null } else any
    val r13 = if (any == null) null!! else any
    val r14 = if (any == null) return else null
    val r15 = if (any == null) throw Exception() else null
    val r16 = if (any != null) { any } else { null as String? }
    val r17 = if (any != null) { any } else { (null) }
    val r18 = if (any == null) { { null } } else any
    val r19 = if (any == null) run { null } else any
    val r20 = if (any == null)
        // comment
        null
    else
        any
}
