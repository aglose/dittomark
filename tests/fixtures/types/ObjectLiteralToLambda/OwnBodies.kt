package own1

import java.util.Comparator
import java.util.concurrent.Callable
import java.util.function.Supplier

fun interface Sam {
    fun foo(x: Int): Int
    fun helper(): Int = 1
    val prop: Int get() = 2
}

fun interface Other {
    fun other()
}

typealias Alias = Sam

fun Sam.ext(): Int = 3
fun topLevel(): Int = 4
val topProp = 5
fun helper(): Int = 6
val prop = 7

class Outer {
    val member = 8
    fun outerFun() = 9
    fun helper() = 10
    val prop = 11

    fun test(param: Int, helper: Int) {
        val local = 12
        object : Sam {
            override fun foo(x: Int): Int = x
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x + local + param
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x + topLevel() + topProp + outerFun() + member
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return helper()
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return prop
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x + helper
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                val prop = 1
                val helper = { 2 }
                return x + prop + helper()
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return this@Outer.member + x
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return ext()
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x.hashCode() + toString().length
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x.toString().hashCode()
            }
        }
        object : Sam {
            override fun foo(x: Int): Int = with(x) { this + 1 }
        }
        object : Sam {
            override fun foo(x: Int): Int = x.run { this + 1 }
        }
        object : Sam {
            override fun foo(x: Int): Int = super.helper()
        }
        object : Sam {
            override fun foo(x: Int): Int = (::helper)()
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return listOf(x).map { it + 1 }.sum()
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                fun inner() = x
                return inner()
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                val o = object { val v = x }
                return o.v
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                val o = object : Other { override fun other() { println(this) } }
                return x
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                class Local { fun m() = this }
                return x
            }
        }
        object : Sam {
            override fun foo(x: Int): Int = Outer().member
        }
        object : Sam {
            override fun foo(x: Int): Int = x.coerceAtLeast(1)
        }
        object : Sam {
            override fun foo(x: Int): Int = Math.max(x, 1)
        }
        object : Sam {
            override fun foo(x: Int): Int = unknownFunction(x)
        }
        object : Sam {
            override fun foo(x: Int): Int = unknownProperty
        }
        object : Sam {
            override fun foo(x: Int): Int {
                println("x")
                return x
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                println(this.toString())
                return x
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x + "$x$member".length
            }
        }
        object : Sam {
            override fun foo(x: Int): Int {
                return x + "${helper()}".length
            }
        }
    }

    inner class Inner
    inner class Inner2 {
        fun test() {
            object : Sam {
                override fun foo(x: Int): Int = Inner().hashCode()
            }
        }
    }
}

fun java() {
    object : Runnable {
        override fun run() {
            println()
        }
    }
    object : Callable<Int> {
        override fun call(): Int = 1
    }
    object : Comparator<String> {
        override fun compare(a: String, b: String): Int = a.length - b.length
    }
    object : Comparator<String> {
        override fun compare(a: String, b: String): Int = compareTo(a)
    }
    object : Supplier<String> {
        override fun get(): String = "x"
    }
    object : java.util.function.Function<String, Int> {
        override fun apply(t: String): Int = t.length
    }
    object : Iterable<Int> {
        override fun iterator(): Iterator<Int> = listOf(1).iterator()
    }
    object : Iterator<Int> {
        override fun hasNext() = false
        override fun next() = 1
    }
    object : Alias {
        override fun foo(x: Int) = x
    }
    object : Thread() {
        override fun run() {}
    }
    object : Runnable by Runnable { } {
    }
    object : Sam, Other {
        override fun foo(x: Int) = x
        override fun other() {}
    }
    object : Cross {
        override fun cross() {}
    }
    val x: Sam? = null
    object : SuspendSam {
        override suspend fun run() {}
    }
    object : Generic<String> {
        override fun make(): String = ""
    }
    object : Abstract() {
        override fun make() {}
    }
}

fun interface SuspendSam {
    suspend fun run()
}

fun interface Generic<T> {
    fun make(): T
}

abstract class Abstract {
    abstract fun make()
}

class Suppressed {
    @Suppress("ObjectLiteralToLambda")
    val a = object : Runnable {
        override fun run() {}
    }
}
