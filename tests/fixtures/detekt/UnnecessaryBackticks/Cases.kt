@file:`Suppress`("x")

package `backticks`.`sub pkg`.`in`.plain

import kotlin.`let`
import kotlin.`Foo Bar`
import kotlin.collections.`map` as `alias`
import `kotlin`.io.*

class `Foo` {
    val x: `Foo` = `Foo`()
    val y = ::`Foo`
}

fun `foo`() = 1
val x1 = `foo`()
val y1 = ::`foo`

val `bar` = ""
val x2 = `bar`
val y2 = ::`bar`
val z2 = `bar`.length

val foo = ""
val x3 = "$`foo`"
val y3 = "$`foo` bar"
val z3 = "${`foo`}bar"

class `Foo Bar`
val x4: `Foo Bar` = `Foo Bar`()
val y4 = ::`Foo Bar`

fun `foo bar`() = 1
val x5 = `foo bar`()
val y5 = ::`foo bar`

val `foo baz` = ""
val x6 = `foo baz`
val z6 = `foo baz`.length

val `is` = 1
val `fun` = 2
val `_` = 1
val `__` = 2
val `___x` = 2
val `_x_` = 2

val x7 = "$`foo`bar"
val `bar baz` = ""
val y7 = "$`bar baz`"

// Every hard keyword needs its backticks.
val `package` = 0; val `as` = 0; val `typealias` = 0; val `class` = 0; val `this` = 0; val `super` = 0
val `val` = 0; val `var` = 0; val `for` = 0; val `null` = 0; val `true` = 0; val `false` = 0
val `in` = 0; val `throw` = 0; val `return` = 0; val `break` = 0; val `continue` = 0; val `object` = 0
val `if` = 0; val `try` = 0; val `else` = 0; val `while` = 0; val `do` = 0; val `when` = 0
val `interface` = 0; val `typeof` = 0

// The debug names of the operator keywords.
val `NOT_IN` = 0; val `NOT_IS` = 0; val `AS_SAFE` = 0; val `not_in` = 0; val `NOT_IN_` = 0

// Soft keywords and modifiers do not.
val `get` = 0; val `set` = 0; val `by` = 0; val `where` = 0; val `field` = 0; val `value` = 0
val `open` = 0; val `data` = 0; val `inner` = 0; val `constructor` = 0; val `init` = 0; val `it` = 0
val `dynamic` = 0; val `import` = 0; val `file` = 0; val `out` = 0; val `suspend` = 0; val `context` = 0

// Characters.
val `a1` = 0; val `1a` = 0; val `a-b` = 0; val `a.b` = 0; val `a$b` = 0; val `$a` = 0; val `a b` = 0
val ` a` = 0; val `a ` = 0; val `A` = 0; val `a_1` = 0; val `0` = 0; val `a+` = 0; val `a:b` = 0

// Strings.
val s1 = "$`foo`"
val s2 = "$`foo`_"
val s3 = "$`foo`1"
val s4 = "$`foo`-"
val s5 = "$`foo`$foo"
val s6 = "$`foo`${foo}"
val s7 = "$`foo`\n"
val s8 = "$`foo`A"
val s9 = "$`foo`$"
val s10 = "$`foo`.length"
val s11 = "$`foo` $`foo`x $`bar baz`x"
val s12 = """$`foo`"""
val s13 = """$`foo`bar"""
val s14 = """$`foo`
bar"""
val s15 = """$`foo`"bar"""
val s16 = """$`foo`\bar"""
val s17 = "$`is`"
val s18 = "$`_`"
val s19 = "pre$`foo`"
val s20 = "${`foo` + `bar`}x"
val s21 = "$`foo`$`bar`x"
val s22 = "$foo`bar`"

/**
 * A doc comment with [`foo`] and [`Foo`.`bar`] links, `code` and @param `p` things.
 */
fun `documented`(`p`: Int, `q r`: Int = `p`) = `p` + `q r`

// A comment with `foo` in it.
/* And `another` one. */

fun labels() {
    `loop`@ for (i in 1..2) {
        break@`loop`
    }
    listOf(1).forEach `lbl`@{ return@`lbl` }
    `spaced label`@ for (i in 1..2) { continue@`spaced label` }
}

class Outer<`T`, `U V`> {
    inner class `Inner`
    fun <`R`> generic(`r`: `R`): `R` = `r`
    val t: `T`? = null
    fun self() = this@`Outer`
    companion object `Named`
    enum class E { `A`, `B C`, D }
    annotation class `Ann`(val `v`: Int)
    @`Ann`(`v` = 1) val annotated = 1
    @field:`Ann`(1) val targeted = 1
    val q = kotlin.`Int`.MAX_VALUE
    val named = generic<`Int`>(`r` = 1)
    val (`d1`, `d 2`) = Pair(1, 2)
    val lambda = { `it`: Int -> `it` }
    typealias `Alias` = `Int`
    var prop: Int
        get() = `field`
        set(`value`) { `field` = `value` }
    fun String.`ext`() = this.`length`
    val safe = "x"?.`length`
    val ref = String::`length`
    val infix = 1 `shl` 2
}

@Suppress("UnnecessaryBackticks")
class Suppressed {
    val `a` = 1
    fun f(`b`: Int) = `b`
}

class NotSuppressed {
    @Suppress("UnnecessaryBackticks") val `a` = 1
    val `b` = 1
    fun f() {
        @Suppress("UnnecessaryBackticks")
        val `c` = `b`
        val `d` = `b`
    }
    val s = @Suppress("UnnecessaryBackticks") "$`b`"
}

val unicode1 = 1
val `über` = 1
val `naïve name` = 1
val `日本` = 1
val `a²` = 1
