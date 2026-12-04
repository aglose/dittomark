package cases

fun forLoops() {
    for (i in 0..10) {
        println(i)
    }
    for (i in 0..10) println(i)
    for (i in 0..10) println(i); print(' ')
    for (i in 0..10)
        println(i)
    @Suppress("MandatoryBracesLoops")
    for (i in 0..10)
        println(i)
    for (i in 0..10) {
        for (j in 0..10) {
            println()
        }
    }
    for (i in 0..10) for (j in 0..10) println()
    for (i in 0..10)
        for (j in 0..10) {
            println()
        }
    for (i in 0..10) {
        for (j in 0..10)
            println()
    }
    for (i in 0..10)
        for (j in 0..10)
            println()
    // because if statements are expressions, this code properly prints "Odd" and "Even"
    for (i in 0..10)
        if (i % 2 == 0) {
            println("Even")
        } else {
            println("Odd")
        }
    val i = 2
    if (i % 2 == 0)
        for (j in 0..10)
            println(i)
    else {
        println("Odd")
    }
}

fun whileLoops() {
    while(true) {
        println()
    }
    while(true) println()
    while (true)
        println()
    @Suppress("MandatoryBracesLoops")
    while(true)
        println()
    while (true) {
        while (true)
            println()
    }
}

fun doWhileLoops() {
    do {
        println()
    } while(true)
    do println() while(true)
    do
        println()
    while (true)
    @Suppress("MandatoryBracesLoops")
    do
        println()
    while(true)
    do {
        while (true) {
            println()
        }
    } while (true)
    var i = 0
    do do i += 1 while(i < 5) while (i < 5)
    do
        do {
            println()
        } while (true)
    while (true)
    do {
        do
            println()
        while(true)
    } while (true)
}

fun comments(xs: List<Int>) {
    for (x in xs) // why
        println(x)
    for (x in xs) /* why */ println(x)
    for (x in xs) /* why
        not */ println(x)
    for (x in xs) /* why */
        println(x)
    while (xs.isEmpty()) // why
        println()
    for (x in xs)

        println(x)
}

fun emptyBodies(xs: List<Int>) {
    for (x in xs);
    for (x in xs)
        ;
    while (xs.isEmpty());
    while (xs.isEmpty())
        ;
    do while (xs.isEmpty())
    do
    while (xs.isEmpty())
    println()
}

fun headerOnSeveralLines(xs: List<Int>) {
    for (
        x in xs
    ) println(x)
    for (
        x in xs
    )
        println(x)
    while (
        xs.isEmpty()
    ) println()
    for ((a, b) in xs.map { it to it })
        println(a + b)
}

// The do-while check looks at what follows the loop in its parent, not at what is inside it.
fun doWhileLast() {
    do
        println()
    while (true)
}

fun doWhileBraceOnSameLine() {
    do
        println()
    while (true) }

fun doWhileFollowedOnSameLine() {
    do
        println()
    while (true); println()
}

fun doWhileFollowedOnSameLineThenMore() {
    do
        println()
    while (true); println()
    println()
}

fun doWhileSameLineBodyOnly() {
    do println()
    while (true)
}

fun doWhileConditionOnSeveralLines() {
    do println() while (
        true
    )
}

fun doWhileInLambda(xs: List<Int>) {
    xs.forEach {
        do
            println(it)
        while (true)
    }
    xs.forEach {
        do
            println(it)
        while (true)
        println()
    }
}

fun doWhileInBranches(a: Boolean) {
    if (a)
        do
            println()
        while (true)
    else
        do
            println()
        while (true)
    when (a) {
        true ->
            do
                println()
            while (true)
        else -> {
            do
                println()
            while (true)
        }
    }
}

fun doWhileNested() {
    do
        do
            println()
        while (true)
    while (true)
    for (i in 0..1)
        do
            println()
        while (true)
    println()
}

fun doWhileThenComment() {
    do
        println()
    while (true) // done
}

fun doWhileThenDeclaration() {
    do
        println()
    while (true); /** doc */
    fun local() {}
}

fun doWhileThenDeclaration2() {
    do
        println()
    while (true); // not doc
    fun local() {}
}

fun doWhileThenDeclaration3() {
    do
        println()
    while (true); val x = listOf(
        1
    )
}

val lambdaLast = {
    do
        println()
    while (true)
}

fun doWhileExpressionBody() =
    do
        println()
    while (true)

fun labeledLoops(xs: List<Int>) {
    outer@ for (x in xs)
        println(x)
    outer@ do
        println()
    while (true)
    println()
}

// Whitespace between a declaration and the comments bound to it is inside the declaration.
fun doWhileThenDeclaration4() {
    do
        println()
    while (true); /** doc */
    fun local() {} }

fun doWhileThenDeclaration5() {
    do
        println()
    while (true); // not doc
    fun local() {} }

fun doWhileThenDeclaration6() {
    do
        println()
    while (true); /* a */ /* b */
    fun local() {} }

fun doWhileThenDeclaration7() {
    do
        println()
    while (true); /** doc */
    val local = 1 }

fun doWhileThenDeclaration8() {
    do
        println()
    while (true); /** doc */ println(
        1
    ) }

fun doWhileThenCall() {
    do
        println()
    while (true); println(
        1
    ) }

fun whileEmptyBodyBlockAfter(xs: List<Int>) {
    while (xs.isEmpty())
    {
        println()
    }
    for (x in xs)
    {
        println(x)
    }
}
