package c14

interface Test {
    val default: Boolean
}

class TestImpl : Test {
    override var default: Boolean = true
}
