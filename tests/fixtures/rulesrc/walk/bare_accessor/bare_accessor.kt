// Issue 68: a bare `get` on the next line is the property's accessor.
val a = 1
    get
val b = 1
var c = 2
    private set
class X {
    val d: Int
        get() = 1
}
