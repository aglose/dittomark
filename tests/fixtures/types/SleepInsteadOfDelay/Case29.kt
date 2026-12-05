package c29

val localLambda: () -> Unit = {
    val localLambda2: () -> Unit = {
        suspend fun test() {
            Thread.sleep(1000L)
        }
    }
}
