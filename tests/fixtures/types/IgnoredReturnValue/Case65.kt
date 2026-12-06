package c65

fun returnsALambda(): (Boolean, String) -> Int = { _, _ ->
    42
}

fun foo() : Int {
    returnsALambda()
    return 42
}
