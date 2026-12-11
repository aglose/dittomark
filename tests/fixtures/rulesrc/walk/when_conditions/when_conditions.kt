// Issues 33 and 34: `in` has an operation reference; a `;` after an entry is not in it.
fun f(x: Int) {
    when (x) { !in 1..2 -> 1; else -> 2 }
    when (x) { 1 -> foo()
        ;
        else -> bar() }
}
