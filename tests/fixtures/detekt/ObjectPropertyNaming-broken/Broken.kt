package broken

// Not valid Kotlin, and read differently by the compiler's parser and lintel's.
object NameOnNextLine {
    // A name on the line after `val` is the property's only if a type, an initializer or a
    // delegate follows it: these two properties have no name.
    private val
    const val
    val _afterBroken = 3
}

object EmptyBackticks {
    // Not an identifier to the compiler's lexer: the property has no name.
    val `` = 1
}
