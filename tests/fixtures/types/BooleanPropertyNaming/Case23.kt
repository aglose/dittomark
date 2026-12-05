package c23

interface Test {
    val default: java.lang.Boolean
}

class TestImpl : Test {
    override var default: java.lang.Boolean = java.lang.Boolean(true)
}
