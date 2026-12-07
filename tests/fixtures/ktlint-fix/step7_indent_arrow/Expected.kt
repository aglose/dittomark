package test.arrow

fun choose(
    x: Int,
    fn: (Int, Int) -> Int,
): Int {
    val a =
        when (x) {
            1
                -> {
                    10
                }

            else
                -> {
                    20
                }
        }
    val b =
        fn(1, 2)
    val items = listOf(1, 2)
    val c =
        items.fold(0) {
            acc,
            v
            ->
            acc + v
        }
    return a + b + c
}
