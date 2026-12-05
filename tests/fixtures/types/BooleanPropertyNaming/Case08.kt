package c8

interface Test {
    val default: java.lang.Boolean
}

data class TestImpl (override var default: java.lang.Boolean) : Test
