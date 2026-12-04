package app.pkg

import androidx.annotation.IntDef
import androidx.annotation.LongDef

class Holder {
    @IntDef(A, B, A)
    annotation class InHolder
    companion object {
        const val A = 1
        const val B = 2
    }
}

@IntDef(X.P, X.Q, X.R)
annotation class Own
object X { const val P = 1; const val Q = 2; const val R = 2 }

@IntDef((1), 1)
annotation class Paren
@IntDef(1, (1))
annotation class Paren2
@IntDef(-1, - 1)
annotation class Neg
@IntDef(1  shl  2, 4)
annotation class Spacing
@IntDef(1+3, 4)
annotation class Plus
@LongDef(1, 1L)
annotation class LongMix
@IntDef(D1, D2)
annotation class Dep
@Deprecated("x") const val D1 = 5
const val D2 = 5
@IntDef(E1, E2)
annotation class Alias
const val E1 = 7
const val E2 = E1
@IntDef(F1, F2)
annotation class NegInit
const val F1 = -3
const val F2 = -3
@IntDef(X.Q, Y.Q)
annotation class SameName
object Y { const val Q = 2 }
@IntDef(G1, G2)
annotation class HexInit
const val G1 = 0x10
const val G2 = 16
@IntDef(Holder.A, Holder.Companion.B, 2)
annotation class Comp
@IntDef(value = [1, 2], flag = true, open = false)
annotation class Named
@IntDef(value = [3, 4, 3])
annotation class NamedDup
@IntDef(1, 2, 3)
annotation class NoDup
@IntDef(D1, D2, 5)
annotation class DepLit
@IntDef(G2, G1)
annotation class HexInit2
@IntDef(H1, H2, H2)
annotation class Same
const val H1 = 10
const val H2 = 11
@IntDef(1 or 2, 3, 0x7FFFFFFF + 1)
annotation class Ops
@IntDef(I1, I2)
annotation class Chain
const val I1 = 8
const val I2 = I3
const val I3 = 4 * 2
@IntDef(0x7FFFFFFF + 1, -2147483648)
annotation class Wrap
@IntDef(K1, K2)
annotation class Nested
class Box { companion object Named { const val K = 6 } object In { const val L = 6 } }
const val K1 = Box.Named.K
const val K2 = Box.In.L
