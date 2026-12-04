package cases

class Foo {
    fun bar() {}
    fun baz() {}
    val next: Foo? = null
}

fun noAlso(a: Int) {
    a.let {
        it.plus(5)
        it.minus(10)
    }
}

fun onlyIt(a: Int) {
    a.also {
        it.plus(5)
    }
}

fun nullable(a: Int?) {
    a?.also {
        it.plus(5)
    }
}

fun inParentheses(a: Int?) {
    a?.also({
        it.plus(5)
    })
}

fun namedArgument(a: Int) {
    a.also(block = { it.plus(5) })
}

fun notUsed(a: Int?, b: Int) {
    a?.also {
        b.plus(5)
    }
}

fun renamed(x: Int, y: Int) {
    x.also { named ->
        named.plus(5)
        named.minus(y)
    }
}

fun explicitIt(x: Int) {
    x.also { it ->
        it.plus(5)
    }
}

fun oneLine(a: Int) {
    a.also { it.plus(5); it.minus(10) }
}

fun nested(a: Int) {
    a.also { x -> x.also { it.plus(10) } }
}

fun nestedBoth(a: Int) {
    a.also { it.also { it.plus(10) } }
}

fun mixed(foo: Foo) {
    foo.also {
        it.bar()
        println(it)
        it.baz()
    }
}

fun noStatements(foo: Foo) {
    foo.also {
    }
    foo.also { /* nothing */ }
}

fun safeCalls(foo: Foo) {
    foo.also {
        it?.bar()
        it.baz()
    }
}

fun chained(foo: Foo) {
    foo.also {
        it.next?.bar()
    }
    foo.also {
        it.next!!.bar()
    }
    foo.also {
        (it).bar()
    }
    foo.also {
        it.next
    }
}

fun assignment(foo: Foo) {
    val list = mutableListOf<Int>()
    list.also {
        it.size
        it[0] = 1
    }
    list.also {
        it += 1
    }
}

fun labeled(foo: Foo) {
    foo.also label@{
        it.bar()
    }
    foo.also(label@{ it.bar() })
}

fun also(block: (Foo) -> Unit) {}

fun withoutReceiver() {
    also {
        it.bar()
    }
    also({ it.bar() })
}

fun twoArguments(foo: Foo) {
    fun Foo.also(n: Int, block: (Foo) -> Unit) {}
    foo.also(1) { it.bar() }
    foo.also(1, { it.bar() })
}

fun twoLambdas(foo: Foo) {
    fun Foo.also(a: (Foo) -> Unit, b: (Foo) -> Unit) {}
    foo.also({ it.bar() }) { it.baz() }
    foo.also({ it.bar() }, { it.baz() })
}

fun backticks(foo: Foo) {
    foo.`also` { it.bar() }
}

fun typeArguments(foo: Foo) {
    foo.also<Foo> { it.bar() }
}

fun reference(foo: Foo) {
    foo.also(Foo::bar)
    val f = { it: Foo -> it.bar() }
    foo.also(f)
}

fun declarationInside(foo: Foo) {
    foo.also {
        val x = it.next
        it.bar()
    }
}

fun annotated(foo: Foo) {
    foo.also @Suppress("UNUSED") { it.bar() }
}
