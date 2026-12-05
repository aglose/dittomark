package cases

val a = listOf(1).map { it }.filter { it > 0 }.first()

val b = listOf(1).map { it }.filter { it > 0 }.first().toString()

val c =
    listOf(1)
        .map { it }.filter { it > 0 }

val d = listOf(1).
    map { it }

val e = listOf(1)
    .map {
        it
    }
    .filter { it > 0 }

val f = listOf(1).map {
    it
}.filter { it > 0 }

val g = foo(
    1,
)
    .bar()

val h = com.example.foo.Bar

val i = String::class.java.name

val j = "abc".length

val k = """
    abc
""".trimIndent().length

val l = a?.b?.c?.d?.e

val m = a /* c */ .b

val n = a. /* c */ b

val o = a // c
    .b

val p = x[0].y.z.w.v

val q = !a.b.c.d.e

val r = a.b().c().d()

fun s() {
    if (listOf(1).map { it }.filter { it > 0 }.isEmpty() && true) {
        return
    }
    val t = "${a.b.c.d.e}"
    val u = 1 + listOf(1).map { it }.filter { it > 0 }.first()
}

val v = someVeryLongReceiverName.someVeryLongFunctionName().anotherVeryLongFunctionName().yetAnotherFunction { it }

val w = someVeryLongReceiverName.someVeryLongFunctionName().anotherVeryLongFunctionName().yetAnotherFunctionName()

val x = listOf(1)?.map { it }

val y = listOf(1)
    .map { it }.size

val z = foo()
    .bar().baz()

val aa = foo().
    bar()

val bb = (a + b).c.d().e()

val cc = foo { }
    .bar()
    .baz()

val dd = foo {
}.bar().baz()

val ee = listOf(1)!!.map { it }!!.first()

class Ff {
    val now = 1
    fun g() = someVeryLongFunctionName(this.now, someOtherVeryLongName = this.now, third = super.hashCode(), this@Ff.now)
}
