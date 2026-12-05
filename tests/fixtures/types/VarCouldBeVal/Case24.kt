package c24

interface I {
    var optionEnabled: Boolean
}
class Test {
    val test = object : I {
        override var optionEnabled: Boolean = false
    }
}
