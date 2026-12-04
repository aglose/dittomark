package c31

interface I {
    var optionEnabled: Boolean
}
fun test(i: Int): I? {
    return if (i % 2 == 0) {
        object: I {
            override var optionEnabled: Boolean = false
        }
    } else {
        null
    }
}
