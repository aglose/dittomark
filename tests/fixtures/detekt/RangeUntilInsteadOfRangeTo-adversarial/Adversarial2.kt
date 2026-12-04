package ru

fun f(n: Int, a: IntArray) {
    for (i in 0..n - 1) {}
    for (i in 0 .. n-1) {}
    for (i in 0..(n - 1)) {}
    for (i in 0..n - 1 - 1) {}
    for (i in 0..n - 2) {}
    for (i in 0..n - 1L) {}
    for (i in 0..n + 1) {}
    for (i in 0..-1) {}
    for (i in 0..<n - 1) {}
    for (i in 0..n - 0x1) {}
    for (i in 0..n - (1)) {}
    for (i in 0..n /* c */ - /* d */ 1) {}
    for (i in 0..
        n - 1) {}
    val r1 = 0.rangeTo(n - 1)
    val r2 = 0.rangeTo(that = n - 1)
    val r3 = 0 rangeTo n - 1
    val r4 = 0.`rangeTo`(n - 1)
    val r5 = rangeTo(n - 1)
    val r6 = 0.rangeTo(n - 1) { }
    val r7 = 0.rangeTo<Int>(n - 1)
    val r8 = 0.rangeTo(*a)
    val r9 = 0?.rangeTo(n - 1)
    val r10 = 0::rangeTo
    val r11 = 0.rangeTo(n - 1, 2)
    val r12 = 0.rangeTo((n - 1))
    val r13 = a.size - 1..n - 1
    val r14 = { 0..n - 1 }
    val r15 = "${0..n - 1}"
    val r16 = 0..n - 1 step 2
    val r17 = (0..n) - 1
    val r18 = 0.0..n - 1.0
    val r19 = 'a'..'z' - 1
    val r20 = 0.rangeTo { n - 1 }
    val r21 = 0.rangeTo(n.minus(1))
    val r22 = 0..n.minus(1)
    val r23 = 0..n - +1
    val r24 = @Suppress("RangeUntilInsteadOfRangeTo") 0..n - 1
    when (n) {
        in 0..n - 1 -> {}
        !in 1..n - 1 -> {}
        else -> {}
    }
    val r25 = 0..n-1+1
    val r26 = 0..-n - 1
    val r27 = x@ 0..n - 1
    val r28 = 0..n - 1 ?: 2
    val r29 = 0 .rangeTo (n - 1)
    val r30 = 0.rangeTo(n - 1,)
    val r31 = 0.rangeTo()
}
val top = 0..10 - 1
class C(val p: IntRange = 0..5 - 1)
@Suppress("RangeUntilInsteadOfRangeTo")
val supp = 0..10 - 1
