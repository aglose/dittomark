package app.pkg

import org.junit.Ignore
import org.junit.Test

const val REASON = "flaky on CI"
const val BLANK = "  "
const val TODO_REASON = "TODO"

class Cases {
    @Ignore
    @Test
    fun noReason() {}

    @Ignore()
    @Test
    fun emptyParens() {}

    @Ignore("")
    @Test
    fun emptyString() {}

    @Ignore("   ")
    @Test
    fun blankString() {}

    @Ignore("TODO")
    @Test
    fun todo() {}

    @Ignore("todo")
    @Test
    fun lowerTodo() {}

    @Ignore("Flaky")
    @Test
    fun withReason() {}

    @Ignore(value = "Flaky")
    @Test
    fun named() {}

    @Ignore(value = "")
    @Test
    fun namedEmpty() {}

    @Ignore(REASON)
    @Test
    fun constRef() {}

    @Ignore(BLANK)
    @Test
    fun constBlank() {}

    @Ignore(TODO_REASON)
    @Test
    fun constTodo() {}

    @Ignore("TO" + "DO")
    @Test
    fun concatTodo() {}

    @Ignore("a" + "b")
    @Test
    fun concat() {}

    @Ignore("""raw""")
    @Test
    fun raw() {}

    @Ignore("""""")
    @Test
    fun rawEmpty() {}

    @Ignore("$REASON")
    @Test
    fun template() {}

    @Ignore // trailing comment
    @Test
    fun trailingComment() {}

    // leading comment
    @Ignore
    @Test
    fun leadingComment() {}

    // comment separated by blank line

    @Ignore
    @Test
    fun blankLineComment() {}

    /** KDoc */
    @Ignore
    @Test
    fun kdoc() {}

    @Test
    @Ignore
    fun second() {}

    @Test // after test
    @Ignore
    fun commentAfterOther() {}

    @Test
    @Ignore /* block */ fun blockAfter() {}

    @Test @Ignore
    fun sameLine() {}

    @org.junit.Ignore
    @Test
    fun qualified() {}

    companion object {
        @Ignore
        fun inCompanion() {}
    }
}

@Ignore
class IgnoredClass {
    @Test
    fun t() {}
}

@Ignore("reason")
class IgnoredClassWithReason

@Ignore
object IgnoredObject

class Outer {
    @Ignore
    companion object Named

    @Ignore
    class Nested

    @Ignore
    interface I
}

fun local() {
    @Ignore
    fun inner() {}
}
