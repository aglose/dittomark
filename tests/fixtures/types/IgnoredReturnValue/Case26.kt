package specialize

annotation class CheckReturnValue

@CheckReturnValue
fun noReturnValue() {}

fun foo() : Int {
    noReturnValue()
    return 42
}
