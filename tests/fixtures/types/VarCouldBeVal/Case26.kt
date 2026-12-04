package c26

interface I {
    var optionEnabled: Boolean
}
fun test(): I {
    val o = object: I {
        override var optionEnabled: Boolean = false
    }
    return o
}
