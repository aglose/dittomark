package c25

fun foo(modifier: Int) {
    bar(modifier = modifier)
}

fun bar(modifier: Int) {
    println(modifier)
}
