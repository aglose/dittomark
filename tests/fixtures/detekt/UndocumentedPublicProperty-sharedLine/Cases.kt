package fixtures

// A doc comment after a member on the same line documents the next member: the compiler's
// "Property getter or setter expected" error between them is empty and tied to the code before it.
class SharedLine {
    /** start */ val a = 1 /** in
    between */ val b = 2
}

class OneLine {
    val a = 1 /** in between */ val b = 2
}

class NextLine {
    val a = 1 /** trailing
    */
    val b = 2
}

class AfterFunction {
    fun f() = 1 /** after a function */ val c = 3
}

/** top */ val top1 = 1 /** next top */ val top2 = 2

class WithSemicolon {
    val a = 1; /** after a semicolon */ val b = 2
}
