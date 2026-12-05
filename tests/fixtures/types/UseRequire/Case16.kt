package c16

fun doSomethingOrThrow(test: Int): Int {
    var index = 0
    repeat(test){
        if (Math.random() == 1.0) {
            return it
        }
    }
    throw IllegalArgumentException("Test was too big")
}
