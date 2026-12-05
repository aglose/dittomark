package c30

interface I {
    var optionEnabled: Boolean
}
fun test(): I {
    return object: I {
        override var optionEnabled: Boolean = false
    }
}
