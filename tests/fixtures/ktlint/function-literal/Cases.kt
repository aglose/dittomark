package cases

val a1 = foo {
    a ->
    a
}

val a2 = foo { a
    -> a }

val a3 = foo { a, b -> a + b }

val a4 = foo { a,
    b -> a + b }

val a5 = foo {
    a, b ->
    a + b
}

val a6 = foo {
    a,
    b,
    ->
    a + b
}

val a7 = foo { -> bar() }

val a8 = foo { -> }

val a9 = when (x) {
    1 -> { -> bar() }
    else -> { -> }
}

val a10 = if (x) { -> bar() } else { -> baz() }

val a11 = foo { a -> bar()
    baz()
}

val a12 = foo { bar()
    baz() }

val a13 = foo {
    bar() }

val a14 = foo { /* c */ a, b -> a }

val a15 = foo { a /* c */ -> a }

val a16 = foo { a, b ->
    a
}

val a17 = foo { a -> // comment
    a
}

val a18 = foo { // comment
    bar()
}

val a19 = foo { a->
    a
}

val a20 = foo {
    -> bar()
}

val a21 = foo { (a, b): Pair<Int, Int> -> a }

val a22 = foo { (a, b),
    c -> a }

val a23 = foo { a: Int, b: Int -> a }

val a24 = foo {}

val a25 = foo {
}

val a26 = foo { -> /* only */ }

val a27 = foo { a ->
}

val a28 = foo { a -> a } // trailing

fun f() {
    listOf(1).map { it }
    listOf(1).map { it ->
        it
    }
}

val a29 = foo { aVeryLongParameterNameNumberOne, aVeryLongParameterNameNumberTwo, aVeryLongParameterNameNumberThree -> a }

val a30 = fooBarBaz { someParameterWithAVeryLongNameThatPushesTheLambdaPastTheEndOfTheLineLimitOfOneHundredAndFortyCharacters ->
    a
}

val a31 = foo { a -> bar(); baz() }

val a32 = foo { a, b -> a + b + aVeryLongExpressionThatMakesThisLineLongerThanTheMaximumLineLengthOfOneHundredAndForty + more + more }
