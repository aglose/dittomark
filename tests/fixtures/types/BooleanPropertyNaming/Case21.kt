package c21

interface Test {
    val default: Boolean
}

class TestImpl : Test {
    override var default = true
}
