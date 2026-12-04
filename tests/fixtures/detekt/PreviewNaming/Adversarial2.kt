package p

val a =
    // c
    @Preview @Composable fun() {}
val b = /** d */ @Preview @Composable fun() {}
val c = listOf(
    // c
    @Preview @Composable fun() {},
    /** d */ @Preview @Composable fun() {},
)
val d = run {
    /** d */
    @Preview @Composable fun() {}
}
val e = run {
    // c
    @Preview @Composable fun() {}
}
val f = run {
    1
    // c
    @Preview @Composable fun() {}
}
val g = run {
    1
    /* block */
    @Preview @Composable fun() {}
}
val h = (/** d */ @Preview @Composable fun() {})
val i = if (x) /** d */ @Preview @Composable fun() {} else null
val j = when (x) { 1 -> /* c */ @Preview @Composable fun() {} else -> null }
val k = x ?: // c
    @Preview @Composable fun() {}
val l = foo(p = /** d */ @Preview @Composable fun() {})
class Q /* c */ @Preview @Composable constructor()
class Q2 /** d */ @Preview @Composable constructor()
class R {
    // c
    @Preview @Composable constructor()
    /** d */
    @Preview @Composable constructor(x: Int)
    /* c */ @Preview @Composable constructor(x: Long)
}
fun host() {
    // c
    @Preview @Composable fun() {}
    x = /** d */ @Preview @Composable fun() {}
    return /** d */ @Preview @Composable fun() {}
}
val m = arrayOf(1, /** d */ @Preview @Composable fun() {})
val n = (
    // c
    @Preview @Composable fun() {}
)
val o = object { val p = /** d */ @Preview @Composable fun() {} }
val q = l@ /** d */ @Preview @Composable fun() {}
val r = "${ /** d */ @Preview @Composable fun() {} }"
