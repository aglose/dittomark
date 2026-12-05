package indent.basics

import kotlin.collections.List

class Good {
    val a = 1

    fun f() {
        println(a)
    }
}

class Bad {
  val two = 1
      val six = 2
        fun eight() {
        println(two)
            println(six)
          }
    fun four() {
    println(two)
  }
 }

fun top() {
    if (true) {
        println(1)
      } else {
          println(2)
    }
    run {
            println(3)
    }
}

   fun three() = 1

fun expressionBody() =
    1

fun expressionBodyDeep() =
        1

fun expressionBodyFlat() =
1

fun withReturnType():
    Int = 1

fun withReturnTypeFlat():
Int = 1

fun withReturnTypeDeep():
        Int = 1

fun
named() = 1

fun
    namedIndented() = 1

fun body()
{
    println()
}

fun bodyIndented()
    {
        println()
    }

fun receiver(): String
    = ""

fun nested() {
    fun inner() {
        fun innermost() {
            println()
        }
      innermost()
    }
    inner()
}

fun blankLines() {

    println()

  println()

}

fun semicolons() {
    println(); println()
    ; println()
}

fun labeled() {
    loop@ for (i in 1..2) {
        continue@loop
    }
    run label@{
        return@label
    }
    run label@
    {
        return@label
    }
}

fun anonymous() {
    val f = fun(x: Int): Int {
        return x
    }
    val g = fun(x: Int): Int =
        x
    val h =
        fun(x: Int): Int {
            return x
        }
    val o = object : Runnable {
        override fun run() {
            println()
        }
    }
    val p =
        object : Runnable {
            override fun run() {
              println()
            }
        }
}

interface I {
    fun a()
  fun b()
      fun c()
}

enum class E {
    A,
  B,
      C;

    fun f() = 1
}

enum class WithBodies(val x: Int) {
    A(1) {
        override fun f() = 1
    },
    B(
        2,
    ) {
      override fun f() = 2
    },
    C(
      3
        );

    open fun f() = 0
}

object O {
    const val X = 1
  const val Y = 2
}

class Companion {
    companion object {
        val x = 1
          val y = 2
    }

    init {
        println()
      println()
    }
}

fun returns(): Int {
    return 1 +
        2
}

fun returnsFlat(): Int {
    return 1 +
    2
}

fun returnsNewLine(): Int {
    return
        1
}

fun throws() {
    throw
        IllegalStateException()
    throw IllegalStateException(
        "x"
    )
}
