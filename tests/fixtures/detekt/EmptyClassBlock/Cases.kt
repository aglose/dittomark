package cases

class SomeClass {}

class WithLineComment {
    // Some comment to explain what this class is supposed to do
}

class WithBlockComment {
    /*
    Some comment to explain what this class is supposed to do
    */
}

class WithKdoc {
    /** dangling */
}

class Outer {
    class EmptyNested {}
    inner class EmptyInner { }
    interface EmptyInterface {}
    object EmptyObject {}
    companion object {}
}

class NamedCompanion {
    companion object Named {}
}

class CommentedCompanion {
    companion object { /* nothing */ }
}

object SomeObject {}

interface SomeInterface {
}

enum class EmptyEnum {}

enum class OnlySemicolon { ; }

enum class WithEntries { A, B {}, C { }, D { /* c */ }, E { fun f() = 1 } }

annotation class Ann {}

data class Data(val x: Int) {}

sealed class Sealed {
    object A : Sealed() {}
    class B : Sealed() { }
}

open class Open

fun f() {
    object : Open() {}
    val o = object : Open() {}
    val p = object {}
    class Local {}
    object {}.toString()
}

class `Back Ticked` {}

class NoBody

class Semis { ; ; }

class WithInit { init {} }

class WithMember { val x = 1 }

class WithConstructor { constructor() }

class Generic<T> where T : Any {}

fun interface FunI {}

value class V(val x: Int) {}

class CommentAfter {} // trailing

class CommentBefore /* c */ {}

class MultiLine
{
}

class Holder {
    val literal = object : Open() {}
    val nestedInLiteral = object : Open() {
        inner class InLiteral {}
    }
}
