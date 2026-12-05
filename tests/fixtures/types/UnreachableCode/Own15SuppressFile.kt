@file:Suppress("UNREACHABLE_CODE", "UNNECESSARY_NOT_NULL_ASSERTION")

package p13

fun f1(x: String): Int {
    x?.length
    x!!
    x ?: bar()
    return 1
    bar()
}
