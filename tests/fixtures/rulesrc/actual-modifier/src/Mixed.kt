package example

actual val shared: Int = 3
val actual = 4
public actual val visible = 5
actual
val split = 6

class Box {
    actual val inner = 1
    val outer = actual

    fun use(): Int {
        val actual = 7
        return actual
    }
}
