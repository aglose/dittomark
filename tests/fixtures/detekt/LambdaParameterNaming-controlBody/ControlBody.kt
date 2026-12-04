package adversarial

// Where a control structure's body is expected, the compiler still reads `{ a -> … }` as a
// lambda (KotlinExpressionParsing.parseFunctionLiteral with preferBlock: a block only when no
// parameter list and arrow follow the brace).
fun controlBodies(x: Int) {
    // A lambda where a body is expected.
    val a = if (x > 0) { IfBody: Int -> IfBody } else { ElseBody: Int -> ElseBody }
    val b = when (x) {
        1 -> { WhenBody: Int -> WhenBody }
        else -> { WhenElse: Int -> WhenElse }
    }
    for (i in 1..2) { ForBody: Int -> ForBody }
    while (x > 100) { WhileBody: Int -> WhileBody }
    do { DoBody: Int -> DoBody } while (x > 100)
    val c = try { 1 } catch (e: Exception) { 2 }
}


fun more(x: Int) {
    if (x > 1) { Simple -> Simple }
    if (x > 2) { (A, b) -> A }
    if (x > 3) { a, B -> a }
    if (x > 4) { -> 1 }
    if (x > 5) { block() }
    if (x > 6) { a }
}

fun block() = Unit
