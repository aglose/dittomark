package c2

interface Test {
    val default: Boolean
}

data class TestImpl (override var default: Boolean) : Test
