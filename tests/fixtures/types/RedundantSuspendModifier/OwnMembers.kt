package own.members

import kotlinx.coroutines.delay

interface Dao {
    suspend fun a(): Int = 0
    suspend fun b()
    private suspend fun c() { println(1) }
    suspend fun d() { delay(1) }
    suspend fun String.e() = length
}

abstract class Repo {
    abstract suspend fun a()
    open suspend fun b() { println(1) }
    suspend fun c() { println(1) }
    protected suspend fun d() { println(1) }
    private suspend fun e() { println(1) }
    final suspend fun f() { println(1) }
    suspend fun g() { b() }
    suspend fun h() { a() }
    suspend fun i() { c() }
    suspend fun j() { this.b() }
    suspend fun k() { e() }
    suspend fun l() { d() }
    suspend operator fun invoke() { println(1) }
    suspend operator fun get(i: Int): Int = 1
    suspend operator fun plus(o: Repo): Repo = this
    suspend infix fun and(o: Repo): Repo = this
    suspend fun m(r: Repo) = r + r
    suspend fun n(r: Repo) = r[1]
    suspend fun o(r: Repo) = r()
    suspend fun p(r: Repo) = r and r
    suspend fun q(r: Repo) = r.invoke()
    suspend fun r(r: Repo) { r[1] }
    suspend fun s(r: Repo) { val x = r + r }
}

class Impl : Repo() {
    override suspend fun a() { println(1) }
    override suspend fun b() { println(2) }
    suspend fun x() { a() }
    suspend fun y() { super.b() }
    suspend fun z() { println(3) }
}

object Singleton {
    suspend fun a() { println(1) }
    suspend fun b() { a() }
}

class Holder {
    companion object {
        suspend fun a() { println(1) }
    }
    suspend fun b() { a() }
    suspend fun c() { Holder.a() }
}

enum class En {
    A { override suspend fun f() { println(1) } };
    abstract suspend fun f()
    suspend fun g() { println(1) }
}

open class Open {
    suspend fun a() { println(1) }
    open suspend fun b() { println(1) }
}

@Suppress("RedundantSuspendModifier")
suspend fun suppressed() { println(1) }

class Suppress1 {
    @Suppress("RedundantSuspendModifier")
    suspend fun a() { println(1) }
    suspend fun b() { println(1) }
}

class ReturnsUnitSuspend {
    suspend fun a() = delay(1)
    suspend fun b() = println(1)
    suspend fun c(): Unit = delay(1)
    suspend fun d() = run { delay(1) }
    suspend fun e() = run { println(1) }
    suspend fun f() = this.a()
    suspend fun g() = ReturnsUnitSuspend().b()
}

class Overloads {
    suspend fun x() { println(1) }
    fun x(a: Int) { println(a) }
    suspend fun y() { x(1) }
    suspend fun z() { x() }
    fun w() { }
    suspend fun w(a: Int) { delay(a.toLong()) }
    suspend fun v() { w() }
    suspend fun u() { w(1) }
}
