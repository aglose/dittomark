package c19

interface Test {
    val default: Boolean
}

class TestImpl : Test {
    override var default: Boolean = false
}
