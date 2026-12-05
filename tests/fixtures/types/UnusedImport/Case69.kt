package t33.x.y.z

data class Input(val value: Int)

open class Foo {
    companion object : Foo()

    val Input.isEnabled: Boolean get() = value > 0
    val Input.isDisabled: Boolean get() = value <= 0
}
