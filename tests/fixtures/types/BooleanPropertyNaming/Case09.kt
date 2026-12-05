package c9

interface Test {
    val default: java.lang.Boolean
}

class TestImpl : Test {
    override val default: java.lang.Boolean = java.lang.Boolean(true)
}
