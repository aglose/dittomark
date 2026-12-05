package c12

fun foo() {
    bar({ it }) { it }
}

fun bar(p1: (Int) -> Int, p2: (Int) -> Int) {}
