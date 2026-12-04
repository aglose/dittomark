package app.pkg

annotation class Res(val value: Int)

const val C0 = R.string.a
val V0 = R.string.b
private val P0 = R.string.c
@JvmField val J0 = R.string.d
var W0 = R.string.e
private const val PC0 = R.string.f

const val D1 = C0
const val D2 = D1
const val D3 = D2
const val D4 = D3
const val D5 = D4

const val E1 = V0
const val E2 = P0
const val E3 = J0
const val E4 = W0
const val E5 = PC0
const val E7 = Holder.HC
const val E8 = Holder.HV

object Holder {
    const val HC = R.string.g
    val HV = R.string.h
    private val HP = R.string.i
    @JvmField val HJ = R.string.j
    const val H1 = HC
    const val H2 = HV
    const val H3 = HP
    const val H4 = HJ
    const val H5 = C0
}

class Outer {
    val inst = R.string.k
    private val pinst = R.string.l
    companion object {
        const val CC = R.string.m
        val CV = R.string.n
        const val O1 = CC
        const val O2 = CV
    }

    @Res(CC) fun a() {}
    @Res(CV) fun b() {}
    @Res(inst) fun c() {}
    @Res(pinst) fun d() {}

    fun e() {
        val local = R.string.o
        @Res(local) class Local
        @Res(local) fun lf() {}
    }
}

@Res(C0) fun f1() {}
@Res(D4) fun f2() {}
@Res(D5) fun f3() {}
@Res(V0) fun f4() {}
@Res(P0) fun f5() {}
@Res(J0) fun f6() {}
@Res(PC0) fun f7() {}
@Res(Holder.HC) fun f8() {}

class Scope {
    @Res(INNER) fun own() {}
    @Res(INNER) class Nested
    companion object {
        const val INNER = R.string.y
    }
}

@Res(p) fun annotatedOutside(p: Int = R.string.x) {}
