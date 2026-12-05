package c14

fun tidyUpButReturnInt(): Int {
    println("Tidying up...")
    return 3
}

fun foo(): Int = try {
    1 + 2
} finally {
    tidyUpButReturnInt()
}
