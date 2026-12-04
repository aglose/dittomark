package cases

fun f(a: Int, b: Int) {
    for (i in 0..10 - 1) {}
    for (i in 0..10) {}
    for (i in 0..<10) {}
    for (i in 0 until 10 - 1) {}
    val r1 = 0..a - 1
    val r2 = 0..(a - 1)
    val r3 = 0..a - 1L
    val r4 = 0..a - 1 - 1
    val r5 = 0..a - 2
    val r6 = 0..a + 1
    val r7 = 0..a - 0x1
    val r8 = a - 1..b - 1
    val r9 = (0..a - 1)..b
    val r10 = 0.rangeTo(a - 1)
    val r11 = 0.rangeTo(a)
    val r12 = 0.rangeTo((a - 1))
    val r13 = 0.rangeTo(other = a - 1)
    val r14 = rangeTo(a - 1)
    val r15 = 0.rangeTo(a - 1, b)
    val r16 = 0.rangeTo(a - 1) { }
    val r17 = 0.rangeTo { a - 1 }
    val r18 = 0?.rangeTo(a - 1)
    val r19 = 0.rangeUntil(a - 1)
    val r20 = 0.`rangeTo`(a - 1)
    val r21 = 0..a -
        1
    val r22 = 0..a - 1_0
    val r23 = 0..a - '1'
    val r24 = 0..a - 1u
    val r25 = 0..-1
    val r26 = 0.rangeTo(*a - 1)
    @Suppress("RangeUntilInsteadOfRangeTo")
    val r27 = 0..a - 1
    val r28 = (0..a - 1).rangeTo((0..a - 1) - 1)
    when (a) { in 0..b - 1 -> {} }
}
