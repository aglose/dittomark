package cases

@Suppress("ARule\n")
fun escapeAfter() = Unit

@Suppress("ARule", "BRule")
fun escapeFirst() = Unit

@Suppress("ARule",)
fun trailingComma() = Unit

@Suppress("${"ARule"}")
fun nestedTemplate() = Unit

@Suppress("" + "ARule")
fun emptyFirst() = Unit

@Suppress(names = *arrayOf("BRule"))
fun spreadNamed() = Unit

class Ctor @Suppress("ARule") constructor(val a: Int)

fun inCatch() {
    try {
    } catch (@Suppress("ARule") e: Exception) {
    }
    when (@Suppress("BRule") val x = 1) {
        else -> x
    }
    val f = fun(@Suppress("ARule") a: Int) = a
    val o = object {
        @Suppress("BRule") val p = 1
    }
    @Suppress("ARule") class Local
}

val typed: List<@Suppress("ARule") Int> = emptyList()
val functionType: (@Suppress("BRule") Int) -> Unit = {}

enum class En {
    @Suppress("ARule") A,
    @Suppress("BRule") B { },
}

@Suppress(
    "ARule",
    "BRule",
)
fun multiline() = Unit

@Suppress /* c */ ("ARule")
fun commentBeforeArgs() = Unit

/** KDoc above. */
@Suppress("ARule")
fun withKdoc() = Unit
