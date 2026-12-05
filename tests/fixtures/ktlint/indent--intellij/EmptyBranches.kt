package indent.empty

// Branches and bodies without a statement. (Another rule of ktlint 1.8.0, multiline-if-else,
// fails on such an `if`, and the engine then reports nothing for the file: this file is only in
// the fixtures that run `indent` alone.)
fun emptyBranches(a: Boolean, list: List<Int>) {
    if (a);
    if (a) else println()
    if (a)
    else
        println()
    if (a)
        else
    println()
    if (a) else
        println()
    if (a) {
        println()
    } else;
    val x = if (a) else 1
    val y = if (a)
        else
            1
    for (i in list);
    for (i in list)
        ;
    while (a);
    while (a)
      ;
    do while (a)
    do
    while (a)
    do
        while (a)
    when (a) {
        true -> if (a) else println()
        else ->
            if (a)
            else
                println()
    }
    run {
        if (a)
        else
            println()
    }
}
