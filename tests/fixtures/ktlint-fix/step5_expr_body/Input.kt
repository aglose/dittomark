package test.pkg

fun add(a: Int): Int {
    return a + 1
}

fun fail(): Nothing {
    throw IllegalStateException("boom")
}

@Suppress("ktlint:standard:function-expression-body")
fun kept(a: Int): Int {
    return a * 2
}
