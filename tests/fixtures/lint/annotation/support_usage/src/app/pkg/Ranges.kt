package app.pkg

import androidx.annotation.IntRange

@IntRange(from = 10, to = 5) fun r4(): Int = 1
@IntRange(from = 5, to = 10) fun r5(): Long = 1
@IntRange(from = -5, to = -10) fun r7(): Int = 1
@IntRange(from = R4, to = 5) fun r8(): Int = 1
@IntRange(from = Consts.HIGH, to = Consts.LOW) fun r9(): Int = 1
@IntRange(from = 10L, to = 5L) fun r10(): Int = 1
@IntRange(10, 5) fun r11(): Int = 1
@IntRange(to = -1) fun r12(): Int = 1
@IntRange(from = 0x10, to = 0b1) fun r13(): Int = 1
const val R4 = 10
object Consts { const val HIGH = 100L; const val LOW = 1L }
