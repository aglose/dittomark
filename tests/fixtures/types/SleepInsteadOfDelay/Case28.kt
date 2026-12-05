package c28

fun test() {
    val localLambda: () -> Unit = {
        suspend fun test() {
            Thread.sleep(1000L)
        }
    }
}
