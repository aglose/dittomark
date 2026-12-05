package c14

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Dispatchers.IO
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.launch

// An imported dispatcher, used without its object.
fun imported() = runBlocking(IO) { }

// A callable reference.
val ref = Dispatchers::IO

// A dispatcher that is the receiver of a call.
val limited = Dispatchers.IO.limitedParallelism(2)

// Combined with a job.
val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

// Unconfined, and a fully qualified one.
fun others() = runBlocking {
    launch(Dispatchers.Unconfined) { }
    launch(kotlinx.coroutines.Dispatchers.IO) { }
}

// In a string template.
fun template() = "${Dispatchers.IO}"

// As the receiver of a scope function.
fun scoped() = with(Dispatchers.Default) { this.toString() }

// A getter.
val getter: CoroutineDispatcher get() = Dispatchers.IO

// A local variable named like a dispatcher.
suspend fun local() {
    val Default = Dispatchers.IO
    withContext(Default) { }
}
