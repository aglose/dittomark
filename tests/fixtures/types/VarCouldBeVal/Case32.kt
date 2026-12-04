package c32

interface I {
    var optionEnabled: Boolean
}
fun test() = object: I {
    override var optionEnabled: Boolean = false
}
