package app.pkg

annotation class Var(vararg val ids: Int)
annotation class Mixed(val a: Int, vararg val ids: Int)
annotation class Res(val value: Int)

@Var(R.string.a)
class B1

@Var(R.string.b, R.string.c)
class B2

@Var(ids = [R.string.d])
class B3

@Var(*[R.string.e])
class B4

@Mixed(R.string.f, R.string.g)
class B5

@Mixed(R.string.h, R.string.i, R.string.j)
class B6

@Var(ids = R.string.k)
class B7

@Var
class B8

@[Var(R.string.l, R.string.m)]
class B9

@Res(R.string.n) @Var(R.string.o)
class B10

class B11(@get:Res(R.string.p) val x: Int, @set:Res(R.string.q) var y: Int)

@Res(value = R.string.r, )
class B12

