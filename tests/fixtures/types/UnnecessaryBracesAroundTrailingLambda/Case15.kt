package c15

fun foo() {
    bar({ it })
}

fun bar(b: (Int) -> Int, option: Int = 0) {}
