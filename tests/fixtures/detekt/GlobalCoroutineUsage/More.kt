package cases

import kotlinx.coroutines.GlobalScope as GS
import java.lang.Integer as Int2

class Foo {
    fun bar() {}
    fun baz(): Foo = this
    var x = 1
}

// --- GlobalCoroutineUsage ---
fun global2() {
    GS.launch { }
    GlobalScope.launch { }
    val x = GlobalScope.launch
    GlobalScope.async<Int> { 1 }
    GlobalScope.launch { }.also { it.cancel() }
    GlobalScope.launch(start = CoroutineStart.LAZY) { }
    GlobalScope!!.launch { }
    GlobalScope.launch!!
    GlobalScope.launch::class
    GlobalScope.async().await()
    GlobalScope.launch[0]
    this.GlobalScope.launch { }
    GlobalScope
        // comment
        .launch { }
}
