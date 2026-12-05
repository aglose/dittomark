package indent.suppress

class NotSuppressed {
  val a = 1
}

@Suppress("ktlint:standard:indent")
class Suppressed {
  val a = 1
      fun f() {
    println()
        }
}

class AfterSuppressed {
  val a = 1
}

@Suppress("ktlint")
class AllSuppressed {
  val a = 1
}

@Suppress("ktlint:standard:no-semi")
class OtherSuppressed {
  val a = 1
}

@Suppress("ktlint:standard:no-semi", "ktlint:standard:indent")
class BothSuppressed {
  val a = 1
}

@SuppressWarnings("ktlint:standard:indent")
class WarningsSuppressed {
  val a = 1
}

  @Suppress("ktlint:standard:indent")
  class SuppressedShifted {
  val a = 1
  }

  class AfterShifted {
  val a = 1
  }

class Members {
    @Suppress("ktlint:standard:indent")
  val a = 1

  val b = 1

    @Suppress("ktlint:standard:indent")
    fun f() {
  println()
      }

      fun g() {
  println()
      }

    fun h() {
        @Suppress("ktlint:standard:indent")
      val x = foo(
    1,
          )
      val y = foo(
    1,
          )
        @Suppress("ktlint:standard:indent")
        foo(
    1,
          )
        foo(
    1,
          )
        foo(
            @Suppress("ktlint:standard:indent")
          bar(
      1,
            ),
          bar(
      1,
            ),
        )
        val s = @Suppress("ktlint:standard:indent") """
            text
    """.trimIndent()
        val t = """
            text
    """.trimIndent()
        @Suppress("ktlint:standard:indent")
        val u = """
            text
    """.trimIndent()
    }

    fun parameters(
        @Suppress("ktlint:standard:indent")
      a: Int,
      b: Int,
    ) {
    }
}

@Suppress("ktlint:standard:indent")
fun suppressedFunction() {
  println()
      if (true) {
    println()
        }
}
  // after the suppressed function
  fun afterSuppressedFunction() {
  println()
}

@Suppress("ktlint:standard:indent") fun sameLine() {
  println()
}

@Suppress(
    "ktlint:standard:indent",
)
fun multiLineAnnotation() {
  println()
}

@Suppress("ktlint:standard:indent")
val suppressedProperty =
  1

val notSuppressedProperty =
  1

@Suppress("ktlint:standard:indent")
val lambda = {
  @Suppress("ktlint:standard:indent")
      1
}

val unbalanced = foo(
    @Suppress("ktlint:standard:indent")
    listOf(
  1,
    ),
  2,
    listOf(
  3,
    ),
)
