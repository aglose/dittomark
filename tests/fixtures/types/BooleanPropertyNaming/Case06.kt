package c6

interface Test {
    val default: Boolean
}

data class TestImpl (override var default: Boolean = false) : Test
