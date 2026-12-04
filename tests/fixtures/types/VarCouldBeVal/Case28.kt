package c28

interface I {
    var optionEnabled: Boolean
}
fun test(): I {
    val o: I
    o = object: I {
        override var optionEnabled: Boolean = false
    }
    return o
}
