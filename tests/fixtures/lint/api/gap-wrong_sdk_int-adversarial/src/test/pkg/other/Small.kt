package test.pkg.other

const val SMALL = 30
const val ALIASED = 30
val FAR = 3_600_000

open class Base {
    open val inherited = 30
}

class Holder {
    val viaReceiver = 30
    val big = 3_600_000
}
