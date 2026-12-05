package c66

fun returnsALambda(): () -> Int = {
    42
}

fun foo() : Int {
    returnsALambda().invoke()
    return 42
}
