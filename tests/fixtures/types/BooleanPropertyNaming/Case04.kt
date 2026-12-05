package c4

interface Test {
    val default: Boolean?
}

data class TestImpl (override var default: Boolean?) : Test
