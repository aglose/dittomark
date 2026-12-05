package fixtures.angle

class Ok<T>(val t: T)

class SpaceBefore <T>(val t: T)

class SpaceAfter< T>(val t: T)

class SpaceBeforeClose<T >(val t: T)

class AllSpaces < T , R >(val t: T, val r: R)

class Multiline<
    T,
    R,
>(val t: T, val r: R)

class DoubleNewline<

    T,

>(val t: T)

fun <T> funOk(t: T) = t

fun  <T> funTwoSpaces(t: T) = t

fun < T > funInner(t: T) = t

val <T> T.valOk: Int get() = 1

var <T> T.varOk: Int
    get() = 1
    set(value) {}

val a: List<String> = listOf()
val b: List <String> = listOf()
val c: List< String> = listOf()
val d: List<String > = listOf()
val e: Map<String, List<Int>> = mapOf()
val f: Map< String, List< Int > > = mapOf()
val g = listOf <Int>()
val h = listOf< Int >()
val i = listOf<
    Int,
    >()

interface I <in T, out R>

typealias Alias <T> = List<T>

fun /* c */ <T> commented(t: T) = t

fun <T : Comparable<T>> bounded(t: T) = t

fun call() {
    val x = mapOf<String, Int>()
    val y = emptyList< String >()
    val z = Pair <Int, Int>(1, 2)
}
