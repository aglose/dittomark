package c41

val foo: suspend () -> Unit = ({
    Thread.sleep(1000)
})
