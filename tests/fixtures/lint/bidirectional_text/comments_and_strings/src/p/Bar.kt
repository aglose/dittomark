package p

/* block ‮ */
/** kdoc ‮
 */
/**
 * ‮ */
class Bar {
    // inner ‮
    fun g() { /* in body ‮ */ }
    val r1 = """‮
"""
    val r2 = """a"‮"""
    val r3 = """x\‮"""
    val r4 = """y$‮"""
    val r5 = "z$‮ $ ‮"
    val r6 = """‮⁩
⁦"""
    val r7 = "‮‬"
    val r8 = "⁦⁩‮"
    val r9 = "a‮\u202C"
    val r10 = """‮
‮"""
    val r11 = "\t‮"
    @Suppress("‮")
    val r12 = 1
    val r13 = "‮"
    val r14 = "‮"
    val r15 = "‮ "
    val r16 = "$r1‮"
    val r17 = "${"x‮"}"
}
