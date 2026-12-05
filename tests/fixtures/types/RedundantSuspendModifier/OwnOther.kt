package own.other

import kotlinx.coroutines.delay

suspend fun otherSuspend() { delay(1) }
fun otherPlain() {}
suspend fun String.otherExt() { delay(1) }
fun String.otherPlainExt() {}
typealias SuspendBlock = suspend () -> Unit
typealias PlainBlock = () -> Unit

class OtherClass {
    suspend fun member() { delay(1) }
    fun plainMember() {}
    val suspendCallback: suspend () -> Unit = { delay(1) }
    val plainCallback: () -> Unit = { }
    var mutable: suspend (Int) -> Int = { it }
    companion object {
        suspend fun create(): OtherClass { delay(1); return OtherClass() }
        fun plainCreate() = OtherClass()
    }
}

object OtherObject {
    suspend fun go() { delay(1) }
    fun stop() {}
    operator fun invoke() {}
}

interface OtherFace {
    suspend fun face()
    fun plainFace()
}

class SuspendInvoke { suspend operator fun invoke() { delay(1) } }
class SuspendIterable { operator fun iterator(): SuspendIterator = SuspendIterator() }
class SuspendIterator { suspend operator fun hasNext(): Boolean = false; operator fun next(): Int = 1 }
class SuspendPlus { suspend operator fun plus(o: SuspendPlus) = this }
class SuspendGet { suspend operator fun get(i: Int) = i }
class SuspendContains { suspend operator fun contains(i: Int) = true }
class SuspendDelegate { suspend operator fun getValue(a: Any?, p: Any?): Int = 1 }
class SuspendInc { suspend operator fun inc(): SuspendInc = this }
