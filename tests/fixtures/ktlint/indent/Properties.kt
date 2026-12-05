package indent.properties

val a = 1

val b =
    1

val c =
1

val d =
        1

val e
    = 1

val f: Int
    get() = 1

val g: Int
get() = 1

val h: Int
        get() = 1

val i: Int get() = 1

val j: Int
    get() =
        1

val k: Int
    get() =
    1

val l: Int
    get() {
        return 1
    }

val m: Int
    get()
    {
        return 1
    }

var n: Int = 1
    get() = field
    set(value) {
        field = value
    }

var o: Int = 1
    private set

var p: Int = 1
    @Foo
    set

var q: Int = 1
    @Foo
    private
    set(value) {
        field = value
    }

var r: Int = 1
    set(
        value
    ) {
        field = value
    }

var s: Int
    get() =
        1
    set(value) =
        Unit

var t: Int =
    1
    get() = field

val u: Int by lazy {
    1
}

val v: Int by
    lazy {
        1
    }

val w: Int
    by lazy {
        1
    }

val x: Int by
lazy { 1 }

val y:
    Int = 1

val z: Map<
    String,
    Int,
> = mapOf()

val aa: Int = foo(
    1,
)

val bb: Int =
    foo(
        1,
    )

val cc
    : Int = 1

val dd: Int
    // comment
    get() = 1

val ee: Int // comment
    get() = 1

val ff: Int
    /** doc */
    get() = 1

val gg = foo
    .bar

val hh =
    foo
        .bar

val ii = if (a == 1) {
    1
} else {
    2
}

val jj =
    if (a == 1) {
        1
    } else {
        2
    }

val kk = if (a == 1)
    1
else
    2

val ll = try {
    1
} catch (e: Exception) {
    2
}

val <T> T.ext: Int
    get() = 1

val <T> List<T>.ext2: Int
    where T : Any
    get() = 1

val String.ext3
    get() = 1

val Int
    .ext4: Int
    get() = 1

lateinit var late: String

const val CONST =
    "a" +
        "b"

const val CONST2 = "a" +
    "b"

class Props {
    val a = 1
    val b =
        1
    val c: Int
        get() = 1
    val d: Int
    get() = 1
    var e: Int = 1
        set(value) {
            field = value
        }
    val f by lazy {
        1
    }
    val g
        by lazy { 1 }
    override val h: Int
        get() =
            1
    abstract val i: Int
    val j = object : Foo {
        val k = 1
    }
    val l = listOf(
        1,
    )
        .map { it }
    val m = 1
        .toString()
}

fun destructuring(pair: Pair<Int, Int>) {
    val (a, b) = pair
    val (
        c,
        d,
    ) = pair
    val (
        e,
        f,
        ) = pair
    val (g, h) =
        pair
    val (i,
        j) = pair
    val (
      k,
          l,
    ) =
        pair
    val (m, n)
        = pair
    val (o: Int, p: Int) = foo(
        1,
    )
    for ((q, r) in list) {
    }
}

fun locals() {
    val a =
        1
    val b
        = 1
    var c: Int
    c =
        1
    val d: Int by lazy {
        1
    }
    val e: Int
        by lazy { 1 }
    val f = 1 +
        2
    val g:
        Int = 1
    val h = foo(
        1,
    ) + foo(
        2,
    )
}

typealias T1 = Int

typealias T2 =
    Int

typealias T3 =
Int

typealias T4
    = Int

typealias T5<T> =
    Map<
        T,
        Int,
    >

typealias T6 = (
    Int,
) -> Unit

typealias T7 =
    (
        Int,
    ) -> Unit

typealias T8 = Map<
    String,
    Int,
>
