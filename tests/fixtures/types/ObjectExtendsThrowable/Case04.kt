package c4

class Test1 {
    companion object : Throwable() {
        const val NAME = "Test 1"
    }
}

class Test2 {
    companion object : Exception() {
        const val NAME = "Test 2"
    }
}

class Test3 {
    companion object Named : Error() {
        const val NAME = "Test 3"
    }
}

class Test4 {
    companion object Named : RuntimeException() {
        const val NAME = "Test 4"
    }
}
