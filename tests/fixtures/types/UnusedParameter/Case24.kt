package c24

fun foo(modifier: Int) {
    bar(modifier = 1)
}

fun bar(modifier: Int) {
    println(modifier)
}
