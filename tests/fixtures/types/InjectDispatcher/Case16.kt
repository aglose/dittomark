package c16

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.runBlocking

class MyDispatchers {
    val IO: CoroutineDispatcher = kotlinx.coroutines.Dispatchers.IO
    val Default: CoroutineDispatcher? = null
    lateinit var Unconfined: CoroutineDispatcher
}

// A property whose type is written with its full name: the receiver counts as injected.
class Qualified(private val dispatchers: c16.MyDispatchers) {
    fun f() = runBlocking(dispatchers.IO) { }
    fun g() = runBlocking(this.dispatchers.IO) { }
}

// A constructor parameter, not a property.
class QualifiedParam(dispatchers: c16.MyDispatchers) {
    init {
        runBlocking(dispatchers.IO) { }
    }
}

// The short name is not the full name.
class Short(private val dispatchers: MyDispatchers) {
    fun f() = runBlocking(dispatchers.IO) { }
}

// A function parameter written with its full name.
fun qualifiedParam(dispatchers: c16.MyDispatchers) = runBlocking(dispatchers.IO) { }

// The function around is the nearest named function.
fun outer(dispatchers: c16.MyDispatchers) {
    fun inner() = runBlocking(dispatchers.IO) { }
    run { runBlocking(dispatchers.IO) { } }
    inner()
}

// A nullable dispatcher, and a lateinit one.
fun nullable(d: MyDispatchers) {
    println(d.Default)
    println(d.Unconfined)
}

// A safe call.
fun safe(d: MyDispatchers?) = d?.IO
