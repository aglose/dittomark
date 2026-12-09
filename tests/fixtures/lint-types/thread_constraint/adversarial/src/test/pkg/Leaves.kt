package test.pkg

import androidx.annotation.AnyThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class L {
    @WorkerThread fun w(): Int = 1
    @UiThread fun u(): Int = 2
    @WorkerThread fun ov(x: Int): Int = x
    fun ov(x: String): Int = x.length
    @WorkerThread fun <T> gen(t: T): T = t
    @WorkerThread inline fun inl(f: () -> Unit) { f() }
    @WorkerThread infix fun inf(o: Int): Int = o
    @WorkerThread operator fun plus(o: Int): Int = o
    @WorkerThread operator fun get(i: Int): Int = i
    @WorkerThread suspend fun susp(): Int = 1
    @WorkerThread fun named(a: Int = 0, b: Int = 1): Int = a + b
    @WorkerThread fun trailing(f: () -> Unit) { f() }
    @get:WorkerThread val prop: Int get() = 1
    @AnyThread @WorkerThread fun mixed() {}
    @MainThread @UiThread fun sameSet() {}
}

@WorkerThread fun L.extW(): Int = 1
@WorkerThread fun sameName() {}

interface Repo {
    @WorkerThread fun load(): Int
}

open class Base {
    @WorkerThread open fun bw() {}
}

class Derived : Base() {
    override fun bw() {}
}

@WorkerThread
class WorkerClass {
    fun implicitW() {}
}

typealias UiAlias = UiThread
typealias WorkAlias = WorkerThread

class AliasLeaves {
    @WorkAlias fun aw() {}
}

@UiThread annotation class MyUi
@WorkerThread annotation class MyWork

class MetaLeaves {
    @MyWork fun mw() {}
}
