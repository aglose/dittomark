package c8

fun test(x: Map<Int, String>?) {
    val a = x ?: mapOf()
}
