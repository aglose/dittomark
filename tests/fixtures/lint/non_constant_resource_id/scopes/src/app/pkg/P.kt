package app.pkg

annotation class Res(val value: Int)

private val pg = R.string.a
    get() = field
private var pv = R.string.b
internal val iv = R.string.c
private val pg2: Int = R.string.d
    get

open class Base {
    protected val pr = R.string.e
    private val pp = R.string.f
    @Res(pr) fun a() {}
    @Res(pp) fun b() {}
    inner class Inner {
        @Res(pp) fun c() {}
    }
    class Nested {
        @Res(pp) fun d() {}
    }
}

@Res(pg) fun f1() {}
@Res(pv) fun f2() {}
@Res(iv) fun f3() {}
@Res(pg2) fun f4() {}

fun g(p: Int = R.string.g) {
    @Res(p) class L
    var lv = R.string.h
    @Res(lv) class L2
    val pg = 5
    @Res(pg) class L3
    run {
        val inLambda = R.string.i
        @Res(inLambda) class L4
    }
    listOf(1).forEach { pv ->
        @Res(pv) class L5
    }
}


const val SELF = SELF
@Res(lateV) fun f5() {}
