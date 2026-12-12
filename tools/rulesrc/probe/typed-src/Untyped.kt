// Parameters whose type is not written.
package typedprobe

fun untypedLambdas() {
    listOf(true).forEach { flag -> flag.hashCode() }
    listOf(true).forEach { it.hashCode() }
    listOf(1).map { count -> count > 0 }
    mapOf(1 to true).forEach { (key, value) -> key.hashCode() + value.hashCode() }
    mapOf(1 to true).forEach { entry -> entry.key.hashCode() }
    for (item in listOf(true)) {
    }
    for (index in 1..3) {
    }
    for ((a, b) in mapOf(1 to true)) {
    }
    val pair = 1 to true
    val (first, second) = pair
}

fun higher(block: (flag: Boolean, count: Int) -> Unit) {
    block(true, 1)
}

fun callHigher() {
    higher { flag, count -> flag.hashCode() + count }
}
