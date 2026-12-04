package c27

interface I {
    var optionEnabled: Boolean
}
fun test(i: Int): I? {
    val o = if (i % 2 == 0) {
        object: I {
            override var optionEnabled: Boolean = false
        }
    } else {
        null
    }
    return o
}
