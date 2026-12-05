package c12

class C {
    val myNumber = 5

    fun publicFunction(usedParam: String) {
        println(usedParam)
        println("Hello " ext "World" ext "!")
        println(::doubleColonObjectReferenced)
        println(this::doubleColonThisReferenced)
    }

    fun usesAllowedNames() {
        for ((index, _) in mapOf(0 to 0, 1 to 1, 2 to 2)) {  // unused but allowed name
            println(index)
        }
        try {
        } catch (_: OutOfMemoryError) { // unused but allowed name
        }
    }

    private fun doubleColonThisReferenced() {}

    companion object {
        private infix fun String.ext(other: String): String {
            return this + other
        }

        private fun doubleColonObjectReferenced() {}
    }
}
