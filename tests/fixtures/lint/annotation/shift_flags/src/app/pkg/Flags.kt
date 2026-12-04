package app.pkg

import androidx.annotation.IntDef
import androidx.annotation.LongDef

@IntDef(flag = true, value = [H1, H2, H3, H4])
annotation class Flags
const val H1 = 1
const val H2 = 2
const val H3 = 4
const val H4 = (8)
@IntDef(flag = true, value = [H2, H3, J1])
annotation class Flags2
const val J1 = -8
@IntDef(flag = true, value = [K1, K2, K3, M1])
annotation class Flags3
const val K1 = 16L.toInt()
const val K2 = 32
const val K3 = 3
const val M1 = 64
@IntDef(flag = true, value = [M1, N1, N2])
annotation class Flags4
const val N1 = 128
const val N2 = 0
@IntDef(value = [P1, P2, P3], flag = false)
annotation class NotFlag
const val P1 = 256
const val P2 = 512
const val P3 = 1024
@IntDef(flag = true, value = [P1, P2])
annotation class TooFew
@IntDef(P1, P2, P3, flag = true)
annotation class Positional
@IntDef(flag = true, value = [(Q1), Q2, Q3, 1 shl 5])
annotation class ParenRef
const val Q1 = 2048
const val Q2 = 0x1000
const val Q3 = 0b10000000000000
@LongDef(flag = true, value = [L1, L2, L3])
annotation class LongFlags
const val L1 = 1L shl 20
const val L2 = 0x200000L
const val L3 = 4194304L
class C {
    @IntDef(flag = true, value = [R1, R2, Obj.R3])
    annotation class Members
    companion object {
        const val R1 = 1 shl 30
        const val R2 = 0x20000000
    }
    object Obj { const val R3 = 268435456 }
}
