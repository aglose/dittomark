// In a block a `;` taken by a local function does not separate it from what follows: the compiler reports an error there.
fun g() { val a = 1; val b = 2 }
fun h() {
    fun e() = 1; val c = 3
    fun k() = 1; println(c)
    class L; val d = 4
}
