package c7

fun Int.isTheAnswer(): Boolean = this == 42
fun foo(input: Int) {
    input.isTheAnswer()
}
