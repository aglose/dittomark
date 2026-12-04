package app.pkg

import java.io.File

class SideEffects {
    var field = 0
    val arr = IntArray(3)

    fun unary(i: Int, s: String?, l: List<Int>) {
        var y = i
        assert(y++ > 0)
        assert(--y > 0)
        assert(++y > 0)
        assert(0 < y--)
        assert((y++) > 0)
        assert((((y++ > 0))))
        assert(arr[y]++ > 0)
        assert(y > 0)
        assert(!(y++ > 0))
        assert(-(y++) > 0)
        assert(!true && y-- > 0)
        assert(s!!.length > 0 && y++ > 0)
    }

    fun operands(i: Int, s: String?, l: List<Int>) {
        var y = i
        assert("${y++}" == s)
        assert("a${y++}" == s)
        assert(s == "$y" && y++ > 0)
        assert((i to y++) == null)
        assert(i in l && y-- > 0)
        assert(y++ in l)
        assert((s ?: y++) == null)
        assert(lbl@ (y++ > 0))
        assert(@Suppress("x") y++ > 0)
        assert(l.size > 0 && l.isEmpty() && y++ > 0)
        assert(maxOf(1, 2) > 0 && y++ > 0)
        assert(StringBuilder().length > 0 && y++ > 0)
        assert(when { else -> true } && y++ > 0)
        assert({ y++ > 0 }())
        assert(s is String && y++ > 0)
        assert((s as Any) != null && y++ > 0)
    }

    fun blocks(i: Int) {
        var y = i
        assert(if (y > 0) { val z = y++; true } else false)
        assert(if (y > 0) { while (y > 0) { y-- }; true } else false)
        assert(if (y > 0) { field = 3; true } else { y++; false })
        assert(if (y > 0) { true } else { y += 2; false })
        assert(if (y > 0) y++ > 1 else false)
        assert(if (y++ > 0) true else false)
        assert(try { y++ > 0 } finally { y = 2 })
        assert(try { y > 0 } catch (e: Exception) { y++ > 0 } finally { y = 2 })
        assert(try { y > 0 } catch (e: Exception) { y++ > 0 })
        assert(if (y > 0) { for (k in 0..2) y-- ; true } else false)
        assert(if (y > 0) { do { y *= 2 } while (y < 9); true } else false)
        assert(if (y > 0) { if (y > 1) { y %= 3 }; true } else false)
        assert(if (y > 0) { return } else false)
        assert(if (y > 0) { { y++ }; true } else false)
    }

    fun arguments(i: Int) {
        var y = i
        assert(y > 0) { "message ${y++}" }
        assert(value = y > 0, lazyMessage = { "no ${y++}" })
        assert(lazyMessage = { "no" }, value = y++ > 0)
        kotlin.assert(y++ > 0)
        assert(y++ > 0, { "m" })
    }

    @Suppress("AssertionSideEffect")
    fun suppressed(i: Int) {
        var y = i
        assert(y++ > 0)
    }

    fun library(f: File) {
        var y = 0
        assert(f.exists() && y++ > 0)
        assert(f.canRead())
    }
}

fun topLevel(i: Int) {
    var y = i
    assert(y++ > 0)
}

val property = run {
    var y = 0
    assert(y++ > 0)
    y
}
