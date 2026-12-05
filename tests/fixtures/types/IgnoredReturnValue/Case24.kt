package specialize

annotation class CheckReturnValue

@CheckReturnValue
fun Int.isTheAnswer(): Boolean = this == 42
fun foo(input: Int) : Int {
    input.isTheAnswer()
    return 42
}
