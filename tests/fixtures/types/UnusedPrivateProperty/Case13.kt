package c13

private class PC { // used private class
    companion object {
        internal const val THE_CONST = "" // used private const

        object OO {
            const val BLA = 4
        }
    }
}

internal fun libraryFunction() = run {
    val o: Function1<Any, Any> = object : Function1<Any, Any> {
        override fun invoke(p1: Any): Any { // unused but overridden param
            throw UnsupportedOperationException("not implemented")
        }
    }
    println(o("$\\{PC.Companion.OO.BLA.toString()}"))
}
