package c17

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.asCoroutineDispatcher
import java.util.concurrent.Executors
import kotlin.random.Random

// Names that are no dispatchers.
enum class Mode { Default, IO }

fun notDispatchers(m: Mode) {
    println(Random.Default.nextInt())
    println(Mode.Default)
    println(Mode.IO)
    if (m == Mode.Default) println(m)
}

// A subtype of CoroutineDispatcher.
val IO = Executors.newSingleThreadExecutor().asCoroutineDispatcher()

fun useSubtype() = println(IO)

// An argument's name.
fun g(IO: CoroutineDispatcher) = IO
fun h() = g(IO = Dispatchers.Default)

// A companion property.
class Holder {
    companion object {
        val Default: CoroutineDispatcher = Dispatchers.IO
    }
    fun f() = println(Default)
}

fun i() = println(Holder.Default)

// A nullable top-level dispatcher.
val Unconfined: CoroutineDispatcher? = null
fun j() = println(Unconfined)
