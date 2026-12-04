package cases

fun f() {
    if (1 == 1) throw NotImplementedError()
    throw NotImplementedError()
}

fun g() {
    TODO("not implemented")
    TODO()
}

fun h() {
    // TODO
}

fun expression(): Int = TODO()

fun expression2(): Int = throw NotImplementedError("later")

val property: Int = TODO("property")

val getter: Int
    get() = TODO()

class C(val x: Int = TODO()) : Base(TODO("super argument")) {
    val member: String = TODO("member")

    init {
        TODO("init")
    }

    fun method(): Nothing = throw kotlin.NotImplementedError()
}

fun variants(a: Any, b: Any) {
    TODO { "a trailing lambda is one argument" }
    TODO("two", "arguments")
    TODO("one") { "and a lambda" }
    a.TODO()
    a?.TODO("safe")
    kotlin.TODO()
    `TODO`()
    todo()
    TODO
    val reference = ::TODO
    throw (NotImplementedError())
    throw NotImplementedError
    throw a.b.NotImplementedError()
    throw a NotImplementedError b
    throw label@ NotImplementedError()
    throw @Suppress("x") NotImplementedError()
    throw NotImplementedError()()
    throw `NotImplementedError`()
    throw NotImplemented()
    throw IllegalStateException(NotImplementedError())
    throw a.NotImplementedError
    throw a?.NotImplementedError()
    throw NotImplementedError() as Throwable
    throw !NotImplementedError()
    throw NotImplementedError()!!
    throw NotImplementedError::class
    throw NotImplementedError[0]
    throw if (a == b) NotImplementedError() else NotImplementedError()
}

// Nothing inside a call or a throw is visited.
fun inside(list: List<Int>) {
    run { TODO() }
    list.forEach { TODO("in lambda") }
    println(TODO())
    foo(bar = TODO())
    with(list) {
        throw NotImplementedError()
    }
    list.map { it }.TODO()
    list.map { TODO() }.TODO()
    throw IllegalStateException(TODO())
    throw run { TODO() }
    val lambda = { TODO("a lambda that is not an argument") }
    val lambda2 = { throw NotImplementedError() }
    val anonymous = fun() { TODO() }
    val obj = object : Base(TODO()) {
        fun x() = TODO()
    }
    val obj2 = make(object : Base() {
        fun x() = TODO()
    })
    TODO()()
    TODO().foo()
    TODO()[TODO()]
    val array = list[TODO()]
    val s = "${TODO()}"
    val t = "${run { TODO() }}"
    if (TODO()) TODO() else TODO()
    when (TODO()) {
        TODO() -> TODO()
        else -> throw NotImplementedError()
    }
    for (i in TODO()) TODO()
    try {
        TODO()
    } catch (e: Exception) {
        throw NotImplementedError()
    } finally {
        TODO()
    }
    return TODO()
}

@Anno(TODO())
class Annotated

enum class E(val x: Int) {
    A(TODO()),
    B(run { TODO() })
}

class Delegating : Base by TODO() {
    constructor(x: Int) : this(TODO())
    val lazyValue by lazy { TODO() }
    val delegated by TODO()
}

@Suppress("NotImplementedDeclaration")
fun suppressed() {
    TODO()
}
