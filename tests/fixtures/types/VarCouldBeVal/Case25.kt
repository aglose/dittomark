package c25

interface I {
    var optionEnabled: Boolean
}
fun test(i: Int) {
    val o = object: I {
        override var optionEnabled: Boolean = false
            get() = i == 1
            set(value) { field = i != 1 && value }
    }
    o.optionEnabled = false
}
