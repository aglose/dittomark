package cases

fun adv() {
    GlobalScope.launch { }
    GlobalScope.`launch` { }
    `GlobalScope`.launch { }
    GlobalScope?.launch { }
    GlobalScope.launch(Dispatchers.IO) { }.join()
    GlobalScope.async { }.await()
    (GlobalScope).launch { }
    GlobalScope /* c */ .launch { }
    GlobalScope.launch<Unit> { }
    GlobalScope.launch()
    GlobalScope.produce { }
    GlobalScope.launch.invoke()
    kotlinx.coroutines.GlobalScope.launch { }
    val x = "${GlobalScope.launch { }}"
    val y = listOf(1).map { GlobalScope.async { it } }
    GlobalScope.(launch)()
    GlobalScope.launch { GlobalScope.async { } }
}

class InClass {
    val p get() = GlobalScope.launch { }
    init { GlobalScope.launch { } }
    fun f(j: Any = GlobalScope.launch { }) = j
    companion object {
        val o = object { val q = GlobalScope.async { } }
    }
}

fun suppressed() {
    @Suppress("GlobalCoroutineUsage")
    val a = GlobalScope.launch { }
    val b = @Suppress("GlobalCoroutineUsage") GlobalScope.launch { }
    val é = "😀"; GlobalScope.launch { }
}
