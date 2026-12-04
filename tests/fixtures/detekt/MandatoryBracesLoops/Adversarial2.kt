package cases

fun anonymousBodies(xs: List<Int>) {
    for (x in xs)
        // a comment above
        fun() = x
    for (x in xs)
        /** a doc above */
        fun() = x
    while (xs.isEmpty())
        // a comment above
        fun() {}
    for (x in xs) // trailing
        fun() = x
    do
        // a comment above
        fun() {}
    while (xs.isEmpty())
    println()
}

fun annotatedAndLabeledBodies(xs: List<Int>) {
    for (x in xs)
        @Suppress("UNUSED_EXPRESSION") { }
    for (x in xs)
        l@ { }
    for (x in xs)
        @Suppress("MandatoryBracesLoops") println(x)
    while (xs.isEmpty())
        { a: Int -> a }
    for (x in xs)
        object {}
}

fun doWhileInExpressions(xs: List<Int>) {
    val a = do
        println()
    while (xs.isEmpty())
    println(a)
    l@ do
        println()
    while (xs.isEmpty())
    println()
    @Suppress("x") do
        println()
    while (xs.isEmpty())
    println()
    if (xs.isEmpty()) do
        println()
    while (xs.isEmpty()) else println()
    when {
        xs.isEmpty() -> do
            println()
        while (xs.isEmpty())
        else -> println()
    }
    for (x in xs) do
        println()
    while (xs.isEmpty())
    println()
}

fun doWhileThenComment(xs: List<Int>) {
    do
        println()
    while (xs.isEmpty()) // trailing
    do
        println()
    while (xs.isEmpty()) /* a */ /* b */
    do
        println()
    while (xs.isEmpty()); println()
    do println(
    ) while (xs.isEmpty())
    println()
    do println() while (
        xs.isEmpty()
    )
    println()
}

fun doWhileBeforeLocalFunction(xs: List<Int>) {
    do
        println()
    while (xs.isEmpty()) /* same line */
    // above
    fun local() {}
    do
        println()
    while (xs.isEmpty()) /* same line */ fun local2() {}
}

class InInit(xs: List<Int>) {
    init {
        for (x in xs)
            println(x)
        do
            println()
        while (xs.isEmpty())
    }
}

val inLambda = { xs: List<Int> ->
    for (x in xs)
        println(x)
    do
        println()
    while (xs.isEmpty())
}

fun loopsInConditions(xs: List<Int>) {
    for (x in xs) while (xs.isEmpty())
        println()
    while (xs.isEmpty()) for (x in xs)
        println()
}
