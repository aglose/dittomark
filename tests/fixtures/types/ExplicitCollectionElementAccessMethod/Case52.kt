package c52

// detekt's case needs a Java source (`com.example.fromjava.Rect`): without one, here a class of Kotlin.
class Rect {
    fun set(a: Int, b: Int) {}
    fun set(a: Int, b: Int, c: Int) {}
}

fun foo() {
    val rect = Rect()
    rect.set(0, 1)
    rect.set(0, 1, 2)
}
