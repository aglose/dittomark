package cases

val a = someVeryLongFunctionName(1) + anotherVeryLongFunctionName(2) + yetAnotherOne(3)

val b =
    someVeryLongFunctionName(1) + anotherVeryLongFunctionName(2) + yetAnotherOne(3)

fun c() = someVeryLongFunctionName(1) + anotherVeryLongFunctionName(2) + yetAnotherOne

val d = foo(1, someVeryLongFunctionName(1) + anotherVeryLongFunctionName(2) + yetAnother)

val e = x ?: someVeryLongFunctionName(1) ?: anotherVeryLongFunctionName(2) ?: yetAnother

val f = listOf(1).map { it + 1 }.first() + anotherVeryLongFunctionName(2) + yetAnotherOne

val g = run { someVeryLongFunctionName(1) } + anotherVeryLongFunctionName(2) + yetAnother1

fun h() {
    if (someVeryLongFunctionName(1) && anotherVeryLongFunctionName(2) && yetAnotherOne()) {
        foo()
    }
    while (someVeryLongFunctionName(1) || anotherVeryLongFunctionName(2) || yetAnother1()) {
        foo()
    }
}

val i = "${someVeryLongFunctionName(1) + anotherVeryLongFunctionName(2) + yetAnotherOne}"

val j = 1 + 2

val k = someVeryLongFunctionName(1) +
    anotherVeryLongFunctionName(2) + yetAnotherVeryLongFunctionNameNumberThree(3) + four

val l = someVeryLongFunctionName(1) // a very long comment that makes this line much longer than the limit
