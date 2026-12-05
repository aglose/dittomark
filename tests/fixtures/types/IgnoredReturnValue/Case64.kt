package c64

fun returnsALambda(): () -> Int = {
    42
}

fun foo() : Int {
    returnsALambda()
    return 42
}
