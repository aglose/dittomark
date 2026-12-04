package app.pkg

import org.junit.Ignore
import org.junit.Test
import org.junit.Ignore as Skip

class More @Ignore constructor() {
    val acc: Int
        @Ignore get() = 2

    var x: Int = 0
        @Ignore set(v) { field = v }

    @[Ignore Test]
    fun bracket() {}

    @Skip
    fun aliased() {}

    /** doc */

    @Ignore
    fun kdocBlank() {}

    // c1
    // c2
    @Ignore
    fun twoComments() {}

    @Ignore("\t\n")
    fun escapes() {}

    @Ignore(" ")
    fun unicodeEsc() {}

    @Ignore(value = ["a"])
    fun arr() {}

    @Ignore(Consts.R)
    fun objConst() {}

    @Ignore(Consts.E)
    fun objConstEmpty() {}

    @Ignore("${Consts.E}")
    fun tmplEmpty() {}

    @Ignore(More.IN_COMPANION)
    fun companionConst() {}

    @Ignore(IN_COMPANION)
    fun companionConstSimple() {}

    @Suppress("x") @Ignore
    fun afterSuppress() {}

    @Ignore
    constructor(s: String) : this()

    @Ignore /* c */ @Test fun blockBetween() {}

    @Ignore
    // after
    fun commentAfterNewline() {}

    @Ignore
    abstract class Abs

    @Ignore
    data class D(val x: Int)

    @Ignore
    annotation class Ann

    @Ignore
    private fun priv() {}

    @Ignore
    @JvmOverloads
    fun overloads(a: Int = 1) {}

    @Ignore
    inner class Inner

    val o = object {
        @Ignore
        fun inObj() {}
    }

    companion object {
        const val IN_COMPANION = " "

        @Ignore
        @JvmStatic
        fun e() {}
    }
}

object Consts {
    const val R = "reason"
    const val E = ""

    @Ignore
    @JvmStatic
    fun inObject() {}
}

interface I {
    @Ignore
    fun a()

    @Ignore
    fun b() {}
}

@Ignore
fun topFun() {}

@Ignore
fun String.ext() {}

@Ignore
enum class E {
    X {
        @Ignore
        override fun toString() = ""
    }
}
