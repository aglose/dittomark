package c15

fun doSomething(): Unit = println("I am busy")
fun tidyUp(): Unit = println("Cleaning up after myself, but returning Unit")

fun bar(): Unit = try {
    doSomething()
} finally {
    tidyUp()
}
