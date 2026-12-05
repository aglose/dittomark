package c16

fun foo() {
    bar(2, l@{ it })
}

fun bar(a: Int, b: (Int) -> Int) {
    b(a)
}
