package c40

val foo: (suspend () -> Unit) = {
    Thread.sleep(1000)
}
