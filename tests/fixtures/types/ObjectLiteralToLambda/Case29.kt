package c29

fun interface Sam {
    fun foo()
}

fun newObject() = object : Sam {
    override fun foo() {
    }
}

fun lambda() = Sam {}

val a = newObject() === newObject() // false
val b = lambda() === lambda() // true
