package c17

fun foo() {
    bar(2, {
        val x = 3
        it * x
    })
}

fun bar(a: Int, b: (Int) -> Int) {
    b(a)
}
