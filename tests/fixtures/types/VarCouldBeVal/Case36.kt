package c36

// A name in backticks: detekt files the assignment under the text as written.
fun backticks() {
    var `a` = 1
    `a` = 2
    var `b` = 1
    b = 2
    var c = 1
    `c` = 2
    println(a + b + c)
}

/** Documented. */
@Suppress("SomethingElse")
private var documented = 1

@Suppress("CanBeVal")
private var byAlias = 1

@Suppress("VarCouldBeVal")
private var byId = 1

class Qualified {
    private var mine = 1
    private var theirs = 1
    private var both = 1
    private var compound = 1
    private var counted = 1

    fun set(other: Qualified, unrelated: Unrelated) {
        this.mine = 2
        unrelated.theirs = 2
        other.both = 2
        compound += 1
        counted++
    }
}

class Unrelated {
    var theirs = 1
}

fun shadows() {
    var outer = 1
    run {
        var outer = 2
        outer = 3
        println(outer)
    }
    println(outer)
}

fun parenthesized() {
    var p = 1
    (p) = 2
    var q = intArrayOf(1)
    q[0] = 2
    println(p + q[0])
}
