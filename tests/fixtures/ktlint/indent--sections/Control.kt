package indent.control

fun ifs(a: Boolean, b: Boolean) {
    if (a) {
        println()
    }
    if (a)
        println()
    if (a)
    println()
    if (a)
            println()
    if (a) println()
    else println()
    if (a)
        println()
    else
        println()
    if (a)
        println()
    else if (b)
        println()
    else
        println()
    if (a) {
        println()
    } else if (b) {
        println()
    } else {
        println()
    }
    if (a) {
        println()
    }
    else if (b) {
        println()
    }
    else {
        println()
    }
    if (a) {
      println()
        } else if (b) {
            println()
      } else {
    println()
        }
    if (a)
    {
        println()
    }
    else
    {
        println()
    }
    if (a)
        {
            println()
        }
    else
        {
            println()
        }
    if (
        a
    ) {
        println()
    }
    if (
        a
        ) {
        println()
    }
    if (
    a
    ) {
        println()
    }
    if (a
    ) {
        println()
    }
    if (foo(
            1
        )
    ) {
        println()
    }
    if (foo(
        1
    )
    ) {
        println()
    }
    if (a) println() else
        println()
    if (a) println() else if (b)
        println()
    if (a) // comment
        println()
    else // comment
        println()
    if (a)
        // comment
        println()
    else
        // comment
        println()
    if (a) {
        println()
    } // comment
    else {
        println()
    }
    if (a) {
        println()
    }
    // comment
    else {
        println()
    }
    if (a) {
        println()
    } /* comment */ else {
        println()
    }
    if (a) 1 else
        2
    val x = if (a) 1 else 2
    val y = if (a)
        1
    else
        2
    val z =
        if (a)
            1
        else
            2
    val w = if (a) {
        1
    } else if (b) {
        2
    } else {
        3
    }
    val v = if (a) foo(
        1,
    ) else foo(
        2,
    )
    val u = if (a)
        foo
            .bar
    else
        foo
            .baz
    val t = if (a) 1
    else 2
    val s = if (a) 1
        else 2
    foo(
        if (a) {
            1
        } else {
            2
        },
        if (a)
            1
        else
            2,
    )
    return if (a) {
        1
    } else {
        2
    }
}

fun parenthesized(a: Boolean, b: Boolean) {
    if ((a)) {
        println()
    }
    if ((
            a
        )
    ) {
        println()
    }
    if ((
        a
    )
    ) {
        println()
    }
    if ((a &&
            b)
    ) {
        println()
    }
    if ((a &&
        b)
    ) {
        println()
    }
    if (!(
            a
        )
    ) {
        println()
    }
    if (a && (
            b
        )
    ) {
        println()
    }
    if (a) (
        b
    )
    val x = (
        a
    )
    val y = (
        a
        )
    val z = ((
        a
    ))
    val w = (
        (
            a
        )
    )
    val v = foo((
        a
    ))
    while ((
            a
        )
    ) {
        println()
    }
    when ((
        a
    )) {
        true -> println()
    }
    (
        a
    )
    (a
        && b)
    (
        foo
    ).bar()
}

fun loops(list: List<Int>) {
    for (i in list) {
        println()
    }
    for (i in list)
        println()
    for (i in list)
    println()
    for (i in list)
            println()
    for (i in list) println()
    for (i in list)
    {
        println()
    }
    for (i in list)
        {
            println()
        }
    for (i in list) // comment
        println()
    for (i in list)
        // comment
        println()
    for (i in list)
        if (i > 1)
            println()
        else
            println()
    for (i in list) for (j in list)
        println()
    for (i in list)
        for (j in list)
            println()
    for (i in list) {
    }
    for (i in
        list
            .map { it }
    ) {
        println()
    }
    for (i in list
        .map { it }
    ) {
        println()
    }
    for (@Foo i in list) {
        println()
    }
    while (true) {
        println()
    }
    while (true)
        println()
    while (true)
    println()
    while (true) println()
    while (true)
    {
        println()
    }
    while (
        true
    ) {
        println()
    }
    while (
        true
        ) {
        println()
    }
    while (foo(
        1
    )
    ) {
        println()
    }
    while (foo
        .bar
    ) {
        println()
    }
    while (true) // comment
        println()
    do {
        println()
    } while (true)
    do
        println()
    while (true)
    do
    println()
    while (true)
    do println() while (true)
    do {
        println()
    }
    while (true)
    do {
        println()
    } while (
        true
    )
    do
    {
        println()
    }
    while (
        true
        )
}

fun tries() {
    try {
        println()
    } catch (e: Exception) {
        println()
    } finally {
        println()
    }
    try {
      println()
        } catch (e: Exception) {
            println()
      } finally {
    println()
        }
    try {
        println()
    }
    catch (e: Exception) {
        println()
    }
    finally {
        println()
    }
    try
    {
        println()
    }
    catch (e: Exception)
    {
        println()
    }
    finally
    {
        println()
    }
    try {
        println()
    } catch (
        e: Exception
    ) {
        println()
    }
    try {
        println()
    } catch (
        e: Exception
        ) {
        println()
    } catch (e: Throwable) {
        println()
    }
    try {
        println()
    } finally {
        println()
    }
    try {
        println()
    } // comment
    catch (e: Exception) {
        println()
    }
    // comment
    finally {
        println()
    }
    val x = try {
        1
    } catch (e: Exception) {
        2
    }
    val y =
        try {
            1
        } catch (e: Exception) {
            2
        } finally {
            3
        }
    val z = try { 1 } catch (e: Exception) { 2 }
    val w = try { 1 }
    catch (e: Exception) { 2 }
    val v = try { 1 }
        catch (e: Exception) { 2 }
        finally { 3 }
    foo(
        try {
            1
        } catch (e: Exception) {
            2
        },
    )
    try {
        println()
    } catch (@Foo e: Exception) {
        println()
    }
}
