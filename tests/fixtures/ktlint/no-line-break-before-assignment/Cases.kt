val a: Int
    = 1

val b
    = 2

fun f(): Int
    = 3

fun g(
    x: Int
        = 4,
    y: Int = 5,
) = x + y

typealias T
    = Int

class C {
    var p: Int = 0
        get()
            = field
        set(value)
            { field = value }
    val q: Int // comment
        = 6
    val r: Int /* c */
        = 7
}

fun h() {
    var z = 0
    z =
        1
    val (m, n)
        = Pair(1, 2)
    g(x
        = 1)
    annotated()
}

@Suppress(names
    = ["x"])
fun annotated() {}

fun k(x: Int = 1) {
    var arr = intArrayOf(1)
    arr[0] = 2
}
