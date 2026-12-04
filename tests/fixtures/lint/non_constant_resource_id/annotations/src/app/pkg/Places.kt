@file:Res(R.string.a)
package app.pkg

import some.lib.Unknown

annotation class Res(val value: Int)
annotation class Var(vararg val ids: Int)
annotation class Nest(val r: Res)
annotation class Two(val a: Int, val b: Int)

class A1(@Res(R.string.c) val p: Int, @param:Res(R.string.d) q: Int)

@Var(R.string.e, R.string.f)
class A2

@Nest(Res(R.string.g))
class A3

@Nest(r = Res(R.string.h))
class A4

enum class En {
    @Res(R.string.i) ONE,
}

class A5 @Res(R.string.j) constructor() {
    val v: @Res(R.string.k) Int = 1
    var w: Int = 0
        @Res(R.string.l) get
    fun <@Res(R.string.m) T> t() {
        val x = @Res(R.string.n) 1
        val l = @Res(R.string.o) { }
    }
}

typealias TA = Int

@Two(b = R.string.s, a = R.string.t)
object A6

@Res(value = (R.string.u))
object A7

@Res(R.string.v as Int)
object A8

@Res(R.string.w!!)
object A9

@[Res(R.string.x) Var(R.string.y)]
object A10

@Res(this.R.string.z)
object A11

@Res(R.string.`aa`)
object A12

@Res(R. string . bb)
object A13

@Res(R.string?.cc)
object A14
