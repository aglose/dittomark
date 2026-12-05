package own1

typealias Callback = () -> Unit
typealias Handler<T> = (T) -> Unit

fun interface Listener {
    fun on(x: Int)
}

annotation class Ann

fun plain(f: () -> Unit) {}
fun nullable(f: (() -> Unit)?) {}
fun receiver(f: String.() -> Unit) {}
fun aliased(f: Callback) {}
fun aliasedGeneric(f: Handler<Int>) {}
fun listener(l: Listener) {}
fun runnable(r: Runnable) {}
fun suspending(f: suspend () -> Unit) {}
fun twoFns(a: () -> Unit, b: () -> Unit) {}
fun withDefaults(a: Int = 1, f: () -> Unit) {}
fun defaultsAfter(f: () -> Unit, a: Int = 1) {}
fun varargFns(vararg f: () -> Unit) {}
fun varargBefore(vararg a: Int, f: () -> Unit) {}
fun <T> generic(t: T) {}
fun <T : Any> genericBound(t: T) {}
fun <T : () -> Unit> genericFn(t: T) {}
fun <T> genericList(a: List<T>, f: (T) -> Unit) {}
fun refs(a: () -> Unit, b: () -> Unit) {}
fun overloaded(f: () -> Unit) {}
fun overloaded(f: (Int) -> Unit) {}
fun overloaded(f: Int) {}
fun other() {}

class Holder(val cb: () -> Unit, val n: Int = 0) {
    constructor(a: Int, f: () -> Unit) : this(f, a)
    constructor(s: String) : this({ })
    operator fun invoke(f: () -> Unit) {}
    fun member(f: () -> Unit) {}
    val prop: (() -> Unit) -> Unit = {}
    fun test() {
        member({ })
        this.member({ })
        this({ })
        prop({ })
        Holder({ })
        Holder(1, { })
        Holder({ }, 1)
        Holder(cb = { })
    }
}

class Derived : Holder({ })
class Derived2 : Holder(1, { })

enum class E(val f: () -> Unit) {
    A({ }),
    B({ });
}

fun String.ext(f: () -> Unit) {}

fun test(h: Holder, cb: () -> Unit, nul: (() -> Unit)?) {
    plain({ })
    plain(({ }))
    plain((({ })))
    plain(@Ann { })
    plain(l@{ })
    plain(a@ b@{ })
    plain(cb)
    plain(::other)
    nullable({ })
    receiver({ })
    aliased({ })
    aliasedGeneric({ })
    aliasedGeneric({ it })
    listener({ })
    listener(Listener({ }))
    runnable({ })
    runnable(Runnable({ }))
    suspending({ })
    twoFns({ }, { })
    twoFns(cb, { })
    twoFns(::other, { })
    twoFns({ }, ::other)
    refs(::other, { })
    withDefaults(1, { })
    withDefaults(f = { })
    defaultsAfter({ })
    defaultsAfter({ }, 2)
    varargFns({ })
    varargFns({ }, { })
    generic({ })
    generic<() -> Unit>({ })
    genericBound({ })
    genericFn({ })
    genericList(listOf(1), { })
    overloaded({ })
    overloaded({ it })
    "x".ext({ })
    h({ })
    h.cb({ })
    h.prop({ })
    h.member({ })
    cb()
    nul?.invoke()
    unknown({ })
    h.unknown({ })
    repeat(3, { })
    listOf(1).map({ it })
    listOf(1).forEach({ println(it) })
    lazy({ 1 })
    run({ })
    with(h, { })
    h.apply({ })
    h.let({ })
    Thread({ })
    Comparator({ a: Int, b: Int -> 0 })
    mutableMapOf<Int, Int>().getOrPut(1, { 2 })
    listOf(1).sortedBy({ it })
    kotlin.run({ })
    java.lang.Thread({ })
    fun local(f: () -> Unit) {}
    local({ })
    val fn: (() -> Unit) -> Unit = {}
    fn({ })
    val fn2 = { f: () -> Unit -> }
    fn2({ })
}
