package own.calls

// no expected type: a compile error, the call is still the library's
val inferred = listOf()
val inferredArray = arrayOf()
val inferredMap = mapOf()

// qualified
val qualified = kotlin.collections.listOf<Int>()
val qualifiedArray = kotlin.arrayOf<Int>()
val receiverLess = with(1) { listOf<Int>() }

// a lambda argument, a spread, an argument
val lambdaArg = listOf<Int> { 1 }
val withNamed = listOf(element = 1)
val spread = listOf(*arrayOf(1))

class Own {
    fun listOf(): Int = 1
    fun mapOf(): Int = 2
    fun ok() = listOf()
    fun fine() = mapOf()
}

class Other {
    fun <T> setOf(): Set<T> = TODO()
    fun ok() = setOf<Int>()
}

fun local() {
    fun listOf(): Int = 3
    val x = listOf()
    val setOf = { 1 }
    val y = setOf()
    val z = emptyList<Int>()
}

fun nested() {
    println(listOf<Int>())
    val a: Set<String> = setOf()
    val b = sequenceOf<String>()
    val c = listOfNotNull<Int>()
    val d = if (a.isEmpty()) listOf<Int>() else listOf(1)
}

@Suppress("UseEmptyCounterpart")
val suppressed = listOf<Int>()

@Suppress("UseEmptyCounterpart")
class Suppressed {
    val a = listOf<Int>()
}

val `escaped` = `listOf`<Int>()
