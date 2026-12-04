@file:Suppress("unused")

package cases.largeclass

// ---- detekt's own cases (LargeClassSpec), with allowedLines = 4 ----

class NestedClasses {

    private val i = 0

    class InnerClass {

        class NestedInnerClass {

            fun nestedMethod() {
                fun nestedLocalMethod() {
                    println()
                }
                nestedLocalMethod()
            }
        }
    }
}

/**
 * Top level members must be skipped for LargeClass rule
 */
val aTopLevelPropertyOfNestedClasses = 0

fun topLevelFunction() {
    println()
    println()
    println()
    println()
    println()
}

class SixLines {
    fun f() {
        println()
        println()
    }
}

class FourLines {
    fun f() {
        println()
    }
}

// ---- what a line of code is ----

class BlankAndCommentLines { // 4

    // a comment line

    /* a block
       comment */
    val a = 1 // a trailing comment: the line has code

    val b = 2 /* another */
}

class DocCommentEnds { // 6: the first and the last line of a doc comment count
    /**
     * Four lines long: two of them count.
     */
    val a = 1

    /** One line long: it counts. */
    val b = 2
}

/**
 * The doc comment of the class is part of the class: two more lines.
 */
class OwnDocComment { // 5
    val a = 1
}

/** One line. */
class OwnDocCommentOnOneLine { // 4
    val a = 1
}

/** Before the annotation. */
@Suppress("x")
class OwnDocCommentAndAnnotation { // 5
    val a = 1
}

// A plain comment above a class is in the class too, but is not counted.
class OwnPlainComment { // 3
    val a = 1
}

/** A first doc comment: not the nearest, so not in the class. */
/** The nearest doc comment. */
class TwoDocComments { // 4
    val a = 1
}

class DanglingDocComments { // 5
    fun f() {
        /** in a body */
    }
    /** at the end */
}

class EmptyDocComment { // 4
    /***/
    val a = 1
    /**/
    val b = 1
}

class DocCommentSharingLines { // 3
    /** start */ val a = 1 /** in
    between */ val b = 2
}

class RawStrings { // 9: every line of a raw string counts, blank ones too
    val a = """
        text

        ${1}


    """
}

class RawStringTemplates { // 6
    val a = """${
        1
    }
    ${"""
    """}"""
}

class Semicolons { // 4
    val a = 1
    ;
    val b = 2;
}

class AnnotationsAndModifiers
@Suppress("x")
constructor(
    val a: Int,
    val b: Int,
) : Any() // 6

@Suppress(
    "x",
    "y",
)
private
class SplitHeader // 6

// ---- classes inside classes: the lines of the classes directly inside are taken off ----

class Outer { // 2: its braces
    class Inner1 { // 3
        val a = 1
    }
    class Inner2 { // 3
        val a = 1
    }
}

class OuterWithOwnLines { // 5
    val a = 1
    val b = 2
    class Inner { // 6
        val a = 1
        val b = 2
        val c = 3
        val d = 4
    }
    val c = 3
}

class ThreeLevels { // 2
    class Level2 { // 2
        class Level3 { // 6
            val a = 1
            val b = 2
            val c = 3
            val d = 4
        }
    }
}

class SharedLines { class OnTheSameLine { val a = 1 } // the shared line is taken off: 5
    val a = 1
    val b = 2
    val c = 3
    val d = 4
}

class TwoOnOneLine { // 1 + 1 + 4 - 1 - 1: the line with two classes is taken off twice
    class A; class B
    val a = 1
    val b = 2
    val c = 3
    val d = 4
}

class WithInnerDocComment { // 3
    val a = 1
    /**
     * The doc comment of an inner class belongs to the inner class.
     */
    class Inner // 3
}

class WithObjects { // 4
    object Named { // 3
        val a = 1
    }
    companion object { // 6: reported as "Companion", at the keyword
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }
    val a = 1
}

class WithNamedCompanion { // 2
    /** At the name. */
    companion object Factory { // 7
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }
}

class WithDocumentedCompanion { // 2
    /** An unnamed companion is reported where it starts: at its doc comment. */
    companion object { // 7
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }
}

class WithObjectLiteral { // 4: the object's lines, the one it starts on too, are taken off
    val a = 1
    val o = object : Any() { // 6: reported as "null", at `object`
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }
    val b = 1
}

class WithDocumentedObjectLiteral { // 7: the doc comment before an object literal is not the object's
    val a = 1
    val o =
        /** Not part of the object. */
        object : Any() { // 6
            val a = 1
            val b = 1
            val c = 1
            val d = 1
        }
    val b = 1
    val c = 1
}

class WithLocalClass { // 5
    fun f() {
        class Local { // 6
            val a = 1
            val b = 1
            val c = 1
            val d = 1
        }
        println()
    }
}

class WithLambdaObjects { // 5
    val l = listOf(1).map {
        object { // 5
            val a = it
            val b = it
            val c = it
        }
    }.map { object { val a = it } }
    val a = 1
}

interface AnInterface { // 6
    fun f1()
    fun f2()
    fun f3()
    fun f4()
}

object AnObject { // 6
    fun f1() {}
    fun f2() {}
    fun f3() {}
    fun f4() {}
}

annotation class AnAnnotation( // 6
    val a: Int,
    val b: Int,
    val c: Int,
    val d: Int,
)

data class ADataClass( // 5
    val a: Int,
    val b: Int,
    val c: Int,
)

// ---- enum entries are classes: each takes its lines off the enum, its comma or semicolon included ----

enum class PlainEntries { // 2
    A,
    B,
    C,
    D
}

enum class EntriesOnOneLine { // 5: the entries' line is taken off once per entry
    A, B, C;

    val a = 1
    val b = 1
    val c = 1
    val d = 1
}

enum class EntriesWithBodies { // 4
    A { // 7: with its comma
        override fun f() {
            println()
            println()
            println()
        }
    },
    B { // 3
        override fun f() {}
    };

    abstract fun f()
    val a = 1
}

enum class SeparatorsOnTheirOwnLines { // 2: the comma and the semicolon belong to the entry before
    A(
        1,
        2,
    )
    ,
    B(
        3,
        4,
    )
    ;

    constructor(a: Int, b: Int)
}

enum class TrailingCommaThenSemicolon { // 5: after a trailing comma the semicolon is the enum's
    A,
    B,
    ;

    val a = 1
    val b = 1
}

enum class DocumentedEntries { // 2
    /** The doc comment of an entry belongs to the entry. */
    A,

    /**
     * Two lines.
     */
    B,

    // not counted
    C
}

enum class LargeEntry { // 2
    /** A large entry is reported at its name. */
    A {
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }
}

class Suppressing {
    @Suppress("LargeClass")
    class Suppressed {
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }

    class `Quoted Name` {
        val a = 1
        val b = 1
        val c = 1
        val d = 1
    }
}
