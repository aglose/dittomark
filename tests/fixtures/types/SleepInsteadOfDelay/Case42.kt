package c42

val foo: suspend (Int, Int) -> Unit = { bar1, bar2 ->
    Thread.sleep(1000)
}
