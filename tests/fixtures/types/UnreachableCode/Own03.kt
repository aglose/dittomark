package p3

fun bar(): Int = 1
fun foo(a: Int, b: Int): Int = a + b
fun never(): Nothing = throw IllegalStateException()
fun use(a: Any?) {}

fun h1(c: Boolean, n: Int?, s: String) {
    return
    while (c) {
        bar()
    }
    do {
        bar()
    } while (c)
    when (n) {
        1 -> bar()
        2 -> {
            bar()
        }
        else -> use(n)
    }
    when {
        c -> bar()
        else -> bar()
    }
    try {
        bar()
    } catch (e: Exception) {
        bar()
    } finally {
        bar()
    }
    val x = if (c) 1 else 2
    val y = when (n) {
        1 -> bar()
        else -> 3
    }
    use(if (c) 1 else 2)
    n?.let { bar() }
    n ?: bar()
    s.length
    s.length.toString()
    use(s.length)
    use { bar() }
    val z = try { bar() } catch (e: Exception) { 2 }
    if (c) bar()
    if (c) bar() else bar()
    c && c
    !c
    n!!
    n as Int
    n is Int
    s[0]
    listOf(1)[0]
    "a$s${bar()}"
    ::bar
    String::class
    this
    object : Runnable { override fun run() { bar() } }
    (bar())
    lbl@ bar()
    @Suppress("x") bar()
    -bar()
    bar() + bar()
    1
    s
    null
    return
    throw IllegalStateException()
}

class C2 {
    init {
        never()
        bar()
    }
}

class C3 {
    val p: Int = never()
    val q: Int = bar()
}

class C4 {
    val l = run {
        return@run 1
        bar()
    }
    fun m() {
        return
        bar()
    }
}

val topLambda = {
    never()
    bar()
}

fun h2() {
    val l = {
        never()
        bar()
    }
    use(l)
    val g = fun(): Int {
        return 1
        bar()
    }
    use(g)
}

fun h3(c: Boolean): Int {
    if (c) {
        return 1
    } else {
        never()
    }
    if (c) {
        bar()
    }
    return 2
}

fun h4(a: Int = never(), b: Int = bar()) {
    bar()
}

fun h5(n: Int?): Int {
    val v = n ?: never()
    val w = v ?: never()
    val u = n?.toString() ?: return 1
    val t = u ?: bar()
    val q = (n ?: 3) ?: 4
    val r = "a" ?: "b"
    val p = bar() ?: 2
    return v + w + p
}

fun h6(n: Int?): Int {
    never() ?: bar()
    return 1
}

fun h7(): Int {
    return 1
    ;
    {
        bar()
    }
}
