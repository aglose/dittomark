package c3

fun String.Companion.format(format: String, value: Int) = format + value.toString()

fun x() {
    String.format("%d", 1)
}
