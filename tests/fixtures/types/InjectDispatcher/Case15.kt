package c15

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking

open class Base(val d: CoroutineDispatcher)

// A supertype's constructor call is no constructor delegation call.
class Derived : Base(Dispatchers.IO)

class Repo(val d: CoroutineDispatcher, val scope: CoroutineScope?) {
    // A delegation call: everything in it is exempt.
    constructor() : this(Dispatchers.IO, CoroutineScope(Dispatchers.Default))

    // A secondary constructor's body is not.
    constructor(x: Int) : this(Dispatchers.Main, null) {
        runBlocking(Dispatchers.IO) { }
    }

    val prop = Dispatchers.IO
}

// A default value that is a lambda: still inside the parameter.
fun lambdaDefault(block: () -> Unit = { runBlocking(Dispatchers.IO) { } }) = block()

// A default value that is an object.
fun objectDefault(o: Any = object { val d = Dispatchers.Default }) = o

// A parameter of a lambda has no default value, but the lambda's body is not in it.
val lam: (CoroutineDispatcher) -> Unit = { d -> runBlocking(Dispatchers.IO) { } }
