package app.pkg

import android.text.TextUtils.isEmpty

class JList : java.util.ArrayList<Int>() {
    fun calls() {
        assert(isEmpty())
        assert(isNotEmpty())
        assert(contains(1))
        assert(indexOf(1) > 0)
        assert(size > 0)
        assert(this.isEmpty())
        assert(StringBuilder() != null)
        assert(maxOf(1, 2) > 0)
        assert(run { true })
        assert(isEmpty("a"))
        assert({ true }())
    }
}

class Shapes(val arr: IntArray, val list: List<Int>) {
    fun shapes(x: Int, s: String?, a: Any) {
        assert(x > 0)
        assert(true)
        assert(s == null)
        assert(s!! == "a")
        assert((s ?: "") == "a")
        assert(s == "a$x")
        assert(s == "${list.size}")
        assert(s == "${maxOf(1, 2)}")
        assert(a is String)
        assert(a as Boolean)
        assert(a as? Boolean ?: false)
        assert(arr[x] > 0)
        assert(arr[x + 1] > 0)
        assert(arr[maxOf(x, 1)] > 0)
        assert(list[x] > 0)
        assert(when (x) { 1 -> true else -> false })
        assert(if (x > 0) true else false)
        assert(lbl@ true)
        assert(-x > 0)
        assert(!(x > 0))
        assert(this.arr.size > 0)
        assert(this == a)
        assert(@Suppress("x") (x > 0))
        assert(Shapes::arr != null)
        assert(Shapes::class != null)
        assert(object : Any() {} != null)
        assert(try { true } finally { })
    }

    fun depth(x: Int, s: String?) {
        assert(x == 0 == (x == 0 == (x == 0)))
        assert(x == 0 == (x == 0 == (x == 0 == true)))
        assert(x == 0 == (x == 0 == (s == "c")))
        assert(x == 0 == (s == "c"))
        assert(x == 0 == (x == 0 == (s == "$x")))
        assert(x == 0 == (x == 0 == (s == "")))
        assert(x == 0 == (x == 0 == (s == """c""")))
        assert(x == 0 == (x == 0 == (x == -1)))
        assert(x == 0 == (x == -1))
        assert(x == 0 == (x == 0 == (s == null)))
        assert(x == 0 == (x == 0 == (s == @Suppress("x") s)))
        assert(x == 0 == (x == 0 == (x == arr[x])))
        assert(x == 0 == (x == 0 == (x == ((x)))))
        assert(x == 0 == (x == 0 == (s is String)))
        assert(x == 0 == (x == 0 == (s as String == "")))
        assert(x == 0 == (x == 0 == (x == this.arr.size)))
        assert(((((((x > 0)))))))
    }

    fun statusChecks(x: Int) {
        if (javaClass.desiredAssertionStatus()) {
            assert(run { true })
        }
        if (x > 0) {
        } else if (javaClass.desiredAssertionStatus()) {
            assert(run { x > 4 })
        } else {
            assert(run { x > 5 })
        }
        if (x > 0) {
            assert(run { x > 6 })
        }
        when {
            javaClass.desiredAssertionStatus() -> assert(run { true })
            else -> assert(run { false })
        }
        when (x) {
            1 -> assert(run { x > 2 })
        }
        when (x) {
            1, 2 -> assert(run { x > 3 })
        }
        assert(javaClass.desiredAssertionStatus() || run { true })
        if (javaClass.desiredAssertionStatus()) listOf(1).forEach { assert(run { it > 0 }) }
    }

    fun arguments(x: Int) {
        assert(run { true }) { "m" }
        assert(lazyMessage = { "m" }, value = run { true })
        assert((run { true }))
        kotlin.assert(run { true })
    }

    companion object {
        fun inCompanion() {
            assert(run { true })
        }
    }

    fun local() {
        class Local {
            fun f() {
                assert(run { true })
            }
        }
        val o = object {
            fun f() {
                assert(run { true })
            }
        }
        val l = { assert(run { true }) }
    }
}

object Singleton {
    fun f() {
        assert(run { true })
    }
}

enum class E {
    A {
        override fun f() {
            assert(run { true })
        }
    };
    abstract fun f()
}

interface I {
    fun f() {
        assert(run { true })
    }
}

fun topLevel(x: Int) {
    assert(run { true })
    assert(x > 0)
    val l = { assert(run { true }) }
}

val property = run {
    assert(run { true })
    1
}
