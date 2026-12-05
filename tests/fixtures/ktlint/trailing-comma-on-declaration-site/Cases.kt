package fixture

class Single(val a: Int, val b: Int,)

class Multi(
    val a: Int,
    val b: Int
)

class MultiOk(
    val a: Int,
    val b: Int,
)

class Generic<A, B,>

class GenericMulti<
    A,
    B
    >

fun <T,> single(a: Int, b: (Int, String,) -> Unit,) {}

fun multi(
    a: Int,
    b: Int // comment
) {}

fun multiBlock(
    a: Int,
    b: Int /* block
    */) {}

fun multiNoParams(
) {}

fun inner(
    a: Int,
    b: (
        Int,
        String
    ) -> Unit,
) {}

fun catches() {
    try {
    } catch (
        e: Exception
    ) {
    }
}

var prop: Int = 1
    set(
        value
    ) {
        field = value
    }

fun destructuring(p: Pair<Int, Int>, l: List<Pair<Int, Int>>) {
    val (a, b,) = p
    val (
        c,
        d
    ) = p
    val (
        e,
        f,
    ) = p
    for ((g, h,) in l) {}
    for ((
        i,
        j
    ) in l) {}
}

fun lambdas() {
    val one = { a: Int, b: Int, -> a + b }
    val two = { a: Int,
        b: Int -> a + b }
    val three = {
            a: Int,
            b: Int
        ->
        a + b
    }
    val four = {
            a: Int,
            b: Int,
        ->
        a + b
    }
    val five = { a: Int,
        b: Int, -> a + b }
    val six = { -> 1 }
    val seven = {
        1
    }
    val eight = { (a, b): Pair<Int, Int>,
        c: Int -> a }
}

fun whens(x: Int, y: Any) {
    when (x) {
        1, 2, -> {}
        3,
        4 -> {}
        5,
        6,
        -> {}
        7,
        8, -> {}
        9 -> {}
        else -> {}
    }
    when {
        x == 1 ||
            x == 2 -> {}
        else -> {}
    }
    when (val z = x) {
        1,
        2 -> {}
        else -> {}
    }
}

enum class OneLine { A, B, }

enum class OneLineNoComma { A, B }

enum class Lines {
    A,
    B
}

enum class LinesOk {
    A,
    B,
}

enum class SameLine {
    A, B
}

enum class SameLineComma {
    A, B,
}

enum class Semi {
    A,
    B;

    fun x() = 1
}

enum class SemiComma {
    A,
    B,
    ;

    fun x() = 1
}

enum class SemiSameLine {
    A,
    B,;
}

enum class OneEntry {
    A
}

enum class Body {
    A {
        override fun x() = 1
    },
    B {
        override fun x() = 2
    };

    abstract fun x(): Int
}

/**
 * Doc.
 */
enum class Documented { A }

enum class Empty {
    ;

    fun x() = 1
}

enum class EntryComment {
    A,
    B // trailing
}
