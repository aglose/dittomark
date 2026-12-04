// Cases beyond the Spec: what counts as a wrapped receiver, where the line break may be, what
// the message quotes.

class Chain {
    val self: Chain get() = this
    val maybe: Chain? get() = this
    fun next(vararg x: Any?): Chain = this
    fun maybeNext(): Chain? = this
    operator fun get(i: Int): Chain = this
    operator fun invoke(): Chain = this
    operator fun not(): Chain = this
    operator fun unaryMinus(): Chain = this
    operator fun inc(): Chain = this
}

fun receivers(c: Chain) {
    // Reported: the receiver is a wrapped qualified expression, possibly under a unary operator.
    c
        .next().next()
    c
        .self.self
    c
        ?.maybeNext()?.self
    c
        .next()!!.next()
    c.self
        .next().self.next()
    c
        .next().next().next()

    // Not reported: the receiver is something else that merely contains the wrapped call.
    (c
        .next()).next()
    c
        .next()[0].next()
    c
        .next()().next()
    (c
        .next() as Chain).next()
    c
        .next()
        .next()
    c.next().next()
        .next()
}

fun elvis(c: Chain?, d: Chain): Chain {
    val a = c
        ?.maybeNext() ?: d
    val b = c
        ?.maybeNext()!! ?: d
    val e = !d
        .next() ?: d
    val f = -d
        .next() ?: d
    val g = c
        ?.maybeNext() ?: c ?: d
    val h = (c
        ?.maybeNext()) ?: d
    val i = c
        ?.maybeNext()
        ?: d
    val j = c
        ?.maybeNext() ?: d.next().next(
        1
    )
    val k = c
        ?.maybeNext() ?: return d
    val l = c
        ?.maybeNext() ?:
        d
    val m = c?.maybeNext() ?: d
    var n = d
    val o = n
        .next()++ ?: d
    return c
        ?.maybeNext() ?: throw IllegalStateException(
        "none"
    )
}

fun comments(c: Chain) {
    // A line break inside a comment between receiver and selector is a line break.
    c
        .next() /* one
        two */ .next()
    c /* one
        two */ .next().next()
    c
        .next() // trailing
        .next()
    c // trailing
        .next().next()
    c
        .next() /* same line */ .next()
}

fun multiLineSelectors(c: Chain) {
    c
        .next(
            1
        )
        .let {
            it
        }.next(
            2
        )
    c
        .next(1).let {
            it
        }
    c
        .next().run { self }.also {
            println(it)
        }.self
    val s = "${c
        .next().self} and ${c.next().next()}"
    c.next(
        c
            .next().next()
    )
    c.
        next().next()
    c.next(
        1
    ).next()
}

fun keywords() {
    val x = object : Any() {
        fun a() = this
            .toString().length
        fun b() = super
            .toString().length
    }
    val y = kotlin
        .collections.emptyList<Int>()
    val z = kotlin
        .collections
        .emptyList<Int>().size
}

@Suppress("CascadingCallWrapping")
fun suppressed(c: Chain) {
    c
        .next().next()
}

fun suppressedAtSelector(c: Chain) {
    c
        .next().run {
            @Suppress("CascadingCallWrapping")
            self
                .next().next()
        }
}
