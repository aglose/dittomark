// Adversarial cases: where a member starts (comment binding), bodies of every kind, and
// generated orders for the tie-breaks of detekt's longest-run search.
@file:Suppress("unused")

package adversarial

annotation class Ann

class CommentBinding {
    fun first() = 1

    /** doc */
    val docDirect = 1

    /** doc */

    val docBlankLine = 1

    // line
    val lineDirect = 1

    // line

    val lineBlankLine = 1

    /* block */
    val blockDirect = 1

    /* block */ val blockSameLine = 1

    /* a */ /* b */ val twoBlocksSameLine = 1

    // a
    // b
    val twoLines = 1

    // a

    // b
    val twoLinesBlankBetween = 1

    /** doc */
    // line
    val docThenLine = 1

    // line
    /** doc */
    val lineThenDoc = 1

    /** one */
    /** two */
    val twoDocs = 1

    /** one */

    /** two */

    // three

    val docsAndBlanks = 1

    @Ann
    // inside
    val annotatedThenComment = 1

    // above
    @Ann
    val commentThenAnnotated = 1

    // above
    @Ann val commentThenAnnotatedSameLine = 1

    /**
     * Long doc.
     */
    @Ann
    private val docAnnotated = 1

    fun second() = 2 // trailing
    val afterTrailing = 1

    fun third() = 3 /* trailing */
    val afterTrailingBlock = 1

    fun fourth() = 4 /** trailing doc */
    val afterTrailingDoc = 1

    fun fifth() = 5 /* a */ // b
    val afterTwoTrailing = 1

    fun sixth() = 6 // trailing
    // own
    val afterTrailingAndOwn = 1

    fun seventh() = 7; // after semicolon
    val afterSemicolonComment = 1

    fun eighth() = 8; /* a */ val sameLineAfterSemicolon = 1

    fun ninth() = 9
    ; // c
    val afterLoneSemicolon = 1

    fun tenth() = 10 /* a */ ; /* b */
    /* c */ val mixed = 1

    // header for init
    init { println() }

    /** doc for init */
    init { println() }

    // header for constructor
    constructor()

    fun last() = 0

    // header for another constructor
    constructor(x: Int) : this()
}

class BraceComment {// directly after the brace
    fun f() = 1
    val x = 1
}

class BraceComment2 { // after the brace and a space
    fun f() = 1
    val x = 1
}

class BraceComment3 { fun f() = 1 // trailing
    val x = 1
}

class BraceComment4 { fun f() = 1;// directly after the semicolon
    val x = 1
}

class BraceComment5 { fun f() = 1
    /* a *//* b */val x = 1
}

class BraceComment6 { fun f() = 1 /* a */ /* b */ val x = 1 }

class BraceComment7 { fun f() = 1; /* a */ /* b */ val x = 1 }

class BraceComment8 { fun f() = 1 /* a
    */ val x = 1 }

class BraceComment9 { fun f() = 1 /** a
    */ val x = 1 }

class BraceComment10 {
    fun f() = 1 /** a */

    val x = 1
}

class BraceComment11 {
    companion object { } // trailing
    // own
    fun f() = 1 /* trailing */
    /* own */
    /** doc */
    /* after doc */
    val x = 1
}

enum class EnumBody(val n: Int) {
    A(1) {
        fun inEntry() = 1
        val entryProp = 2
        override fun m() = 3
    },
    B(2);

    companion object { val c = 1 }
    open fun m() = n
    // comment
    val late = 1
    constructor() : this(0)
    init { println() }
}

enum class EnumNoSemicolonMembers { A, B }

interface InterfaceBody {
    fun f()
    val x: Int
    companion object { }
    fun g() = 1
    val y: Int get() = 1
}

object ObjectBody {
    fun f() = 1
    const val X = 1
    init { println() }
    val y by lazy { 1 }
    class Nested { fun g() = 1; val z = 1 }
    object Inner { fun g() = 1; val z = 1 }
    interface I { fun g(); val z: Int }
    lateinit var late: String
}

class CompanionBody {
    companion object Named {
        fun f() = 1
        val x = 1
        init { }
    }
    val after = 1
    fun g() = 1
    companion object Second { }
    object NotCompanion { }
    val afterObject = 1
}

class Literals {
    val o = object : Any() {
        fun f() = 1
        val x = 1
        init { }
        override fun toString() = ""
        var y = 2
    }
    fun local() {
        class Local {
            fun f() = 1
            val x = 1
        }
        val p = object {
            companion object { }
            fun f() = 1
            val x = 1
        }
    }
}

class Names {
    fun `back ticked name`() = 1
    val `back ticked property` = 1
    fun String.extension() = 1
    val String.extensionProperty get() = 1
    fun <T> generic(x: T) = x
    val <T> List<T>.genericProperty get() = 1
    operator fun plus(o: Names) = this
    var mutable = 1
    private lateinit var late: String
    @Ann internal val annotated = 1
    companion object
    suspend fun afterCompanion() = 1
    inline fun <reified T> reified() = 1
    val afterAll = 1
    constructor()
    abstract class A { abstract fun f(); abstract val x: Int }
    typealias T = Int
    val afterAlias = 1
}

class Semicolons { fun f() = 1; val x = 1; init { }; constructor(); companion object { }; fun g() = 2; val y = 2 }

class OnlyIrrelevant { class A; object B; interface C }
class Empty { }
class NoBody

@Suppress("ClassOrdering")
class Suppressed {
    fun f() = 1
    val x = 1
}

class PartlySuppressed {
    fun f() = 1
    @Suppress("ClassOrdering")
    val x = 1
    val y = 1
    companion object { }
    @Suppress("ClassOrdering") fun g() = 1
    fun h() = 1
}

class G1 {
    fun f0() = 0
    val p1 = 1
    val p2 = 2
    val p3 = 3
    init { }
}

class G2 {
    fun f0() = 0
    val p1 = 1
}

class G3 {
    companion object C0
    init { }
    companion object C2
    companion object C3
    val p4 = 4
    val p5 = 5
    init { }
}

class G4 {
    companion object C0
    constructor(a1: Int, x: Int)
    init { }
    companion object C3
}

class G5 {
    val p0 = 0
    val p1 = 1
    companion object C2
    class N3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    fun f5() = 5
    init { }
    init { }
    constructor(a8: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G6 {
    val p0 = 0
    fun f1() = 1
    constructor(a2: Int, x: Int, x: Int)
    fun f3() = 3
    val p4 = 4
    companion object C5
}

class G7 {
    constructor(a0: Int)
    companion object C1
    val p2 = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    val p4 = 4
}

class G8 {
    constructor(a0: Int)
    fun f1() = 1
}

class G9 {
    constructor(a0: Int)
    fun f1() = 1
    companion object C2
    val p3 = 3
}

class G10 {
    init { }
    fun f1() = 1
    fun f2() = 2
    fun f3() = 3
}

class G11 {
    init { }
    companion object C1
    fun f2() = 2
    fun f3() = 3
    init { }
}

class G12 {
    init { }
    val p1 = 1
    companion object C2
}

class G13 {
    val p0 = 0
    companion object C1
    companion object C2
}

class G14 {
    companion object C0
    val p1 = 1
    companion object C2
    fun f3() = 3
    fun f4() = 4
}

class G15 {
    init { }
    init { }
    val p2 = 2
    val p3 = 3
    companion object C4
    val p5 = 5
    companion object C6
    object O7
    fun f8() = 8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G16 {
    fun f0() = 0
    object O1
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    val p4 = 4
}

class G17 {
    fun f0() = 0
    init { }
    init { }
    companion object C3
    companion object C4
}

class G18 {
    constructor(a0: Int)
    val p1 = 1
}

class G19 {
    init { }
    init { }
    companion object C2
    init { }
}

class G20 {
    init { }
    fun f1() = 1
    init { }
    fun f3() = 3
    val p4 = 4
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G21 {
    constructor(a0: Int)
    constructor(a1: Int, x: Int)
    val p2 = 2
    init { }
    fun f4() = 4
    companion object C5
}

class G22 {
    fun f0() = 0
    init { }
    init { }
    constructor(a3: Int, x: Int, x: Int, x: Int)
    class N4
    fun f5() = 5
    val p6 = 6
    init { }
    val p8 = 8
    fun f9() = 9
}

class G23 {
    object O0
    fun f1() = 1
    constructor(a2: Int, x: Int, x: Int)
    companion object C3
    val p4 = 4
    val p5 = 5
    init { }
    init { }
    init { }
    init { }
}

class G24 {
    companion object C0
    companion object C1
    init { }
    class N3
}

class G25 {
    companion object C0
    companion object C1
    companion object C2
    init { }
    val p4 = 4
}

class G26 {
    companion object C0
    object O1
    init { }
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    companion object C5
}

class G27 {
    val p0 = 0
    val p1 = 1
    constructor(a2: Int, x: Int, x: Int)
    val p3 = 3
    companion object C4
    val p5 = 5
    companion object C6
}

class G28 {
    init { }
    fun f1() = 1
    fun f2() = 2
    init { }
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    init { }
}

class G29 {
    fun f0() = 0
    init { }
    init { }
    val p3 = 3
    init { }
}

class G30 {
    init { }
    init { }
    init { }
    val p3 = 3
    fun f4() = 4
    class N5
    init { }
    companion object C7
    fun f8() = 8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G31 {
    val p0 = 0
    fun f1() = 1
    val p2 = 2
}

class G32 {
    companion object C0
    val p1 = 1
    object O2
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
}

class G33 {
    init { }
    init { }
}

class G34 {
    constructor(a0: Int)
    companion object C1
    companion object C2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    val p4 = 4
}

class G35 {
    val p0 = 0
    val p1 = 1
    constructor(a2: Int, x: Int, x: Int)
}

class G36 {
    init { }
    object O1
    val p2 = 2
}

class G37 {
    fun f0() = 0
    constructor(a1: Int, x: Int)
    val p2 = 2
    init { }
    init { }
}

class G38 {
    init { }
    constructor(a1: Int, x: Int)
    init { }
    companion object C3
}

class G39 {
    constructor(a0: Int)
    constructor(a1: Int, x: Int)
    val p2 = 2
    companion object C3
    companion object C4
    fun f5() = 5
    object O6
    fun f7() = 7
    fun f8() = 8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G40 {
    constructor(a0: Int)
    class N1
    init { }
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G41 {
    val p0 = 0
    class N1
}

class G42 {
    val p0 = 0
    object O1
    companion object C2
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G43 {
    constructor(a0: Int)
    init { }
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    companion object C4
    val p5 = 5
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
}

class G44 {
    val p0 = 0
    companion object C1
}

class G45 {
    companion object C0
    val p1 = 1
    val p2 = 2
    companion object C3
    val p4 = 4
    class N5
    companion object C6
    init { }
    companion object C8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G46 {
    class N0
    init { }
    object O2
    companion object C3
    companion object C4
    companion object C5
}

class G47 {
    val p0 = 0
    companion object C1
    init { }
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    fun f5() = 5
    companion object C6
}

class G48 {
    companion object C0
    fun f1() = 1
}

class G49 {
    object O0
    companion object C1
    val p2 = 2
    val p3 = 3
}

class G50 {
    val p0 = 0
    init { }
    init { }
    class N3
    fun f4() = 4
    val p5 = 5
}

class G51 {
    constructor(a0: Int)
    companion object C1
    init { }
    init { }
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
}

class G52 {
    fun f0() = 0
    class N1
}

class G53 {
    fun f0() = 0
    companion object C1
    fun f2() = 2
}

class G54 {
    companion object C0
    val p1 = 1
    val p2 = 2
    val p3 = 3
    fun f4() = 4
    fun f5() = 5
}

class G55 {
    init { }
    val p1 = 1
    companion object C2
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G56 {
    companion object C0
    val p1 = 1
    init { }
}

class G57 {
    fun f0() = 0
    init { }
    fun f2() = 2
    fun f3() = 3
    init { }
    fun f5() = 5
}

class G58 {
    constructor(a0: Int)
    object O1
    fun f2() = 2
    init { }
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
}

class G59 {
    fun f0() = 0
    companion object C1
    fun f2() = 2
    val p3 = 3
}

class G60 {
    object O0
    init { }
    constructor(a2: Int, x: Int, x: Int)
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G61 {
    fun f0() = 0
    fun f1() = 1
    companion object C2
    val p3 = 3
}

class G62 {
    fun f0() = 0
    init { }
}

class G63 {
    fun f0() = 0
    companion object C1
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    class N4
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    companion object C7
    val p8 = 8
    init { }
}

class G64 {
    object O0
    init { }
    constructor(a2: Int, x: Int, x: Int)
}

class G65 {
    companion object C0
    val p1 = 1
    companion object C2
    init { }
    companion object C4
    val p5 = 5
}

class G66 {
    companion object C0
    constructor(a1: Int, x: Int)
    val p2 = 2
    companion object C3
    init { }
}

class G67 {
    init { }
    init { }
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    val p4 = 4
    fun f5() = 5
    fun f6() = 6
    fun f7() = 7
    fun f8() = 8
    companion object C9
}

class G68 {
    init { }
    init { }
    companion object C2
    val p3 = 3
    fun f4() = 4
    object O5
}

class G69 {
    init { }
    val p1 = 1
}

class G70 {
    init { }
    companion object C1
    val p2 = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    companion object C4
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    companion object C6
    companion object C7
    fun f8() = 8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G71 {
    init { }
    init { }
    val p2 = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    init { }
    fun f5() = 5
    init { }
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    val p8 = 8
    fun f9() = 9
}

class G72 {
    init { }
    constructor(a1: Int, x: Int)
    companion object C2
    fun f3() = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
}

class G73 {
    init { }
    constructor(a1: Int, x: Int)
    companion object C2
    init { }
}

class G74 {
    val p0 = 0
    init { }
    val p2 = 2
    companion object C3
}

class G75 {
    val p0 = 0
    fun f1() = 1
    constructor(a2: Int, x: Int, x: Int)
}

class G76 {
    init { }
    init { }
    companion object C2
}

class G77 {
    class N0
    constructor(a1: Int, x: Int)
    fun f2() = 2
    val p3 = 3
    val p4 = 4
    val p5 = 5
}

class G78 {
    init { }
    constructor(a1: Int, x: Int)
    fun f2() = 2
    class N3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    fun f5() = 5
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G79 {
    fun f0() = 0
    class N1
    val p2 = 2
    fun f3() = 3
    val p4 = 4
    class N5
}

class G80 {
    constructor(a0: Int)
    constructor(a1: Int, x: Int)
    companion object C2
}

class G81 {
    class N0
    constructor(a1: Int, x: Int)
}

class G82 {
    object O0
    val p1 = 1
    init { }
    class N3
}

class G83 {
    fun f0() = 0
    fun f1() = 1
    init { }
    init { }
    class N4
    init { }
}

class G84 {
    object O0
    constructor(a1: Int, x: Int)
    companion object C2
    init { }
    init { }
    val p5 = 5
    fun f6() = 6
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G85 {
    val p0 = 0
    constructor(a1: Int, x: Int)
    init { }
}

class G86 {
    fun f0() = 0
    init { }
    companion object C2
}

class G87 {
    companion object C0
    val p1 = 1
    constructor(a2: Int, x: Int, x: Int)
    companion object C3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    init { }
    init { }
    companion object C8
    val p9 = 9
}

class G88 {
    init { }
    init { }
    val p2 = 2
    val p3 = 3
    fun f4() = 4
}

class G89 {
    constructor(a0: Int)
    constructor(a1: Int, x: Int)
    val p2 = 2
    object O3
}

class G90 {
    val p0 = 0
    init { }
    constructor(a2: Int, x: Int, x: Int)
    val p3 = 3
    companion object C4
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    val p7 = 7
}

class G91 {
    val p0 = 0
    init { }
    constructor(a2: Int, x: Int, x: Int)
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G92 {
    val p0 = 0
    object O1
    fun f2() = 2
}

class G93 {
    fun f0() = 0
    init { }
    val p2 = 2
}

class G94 {
    class N0
    constructor(a1: Int, x: Int)
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    val p5 = 5
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    fun f7() = 7
    init { }
    fun f9() = 9
}

class G95 {
    companion object C0
    object O1
    val p2 = 2
}

class G96 {
    constructor(a0: Int)
    init { }
    constructor(a2: Int, x: Int, x: Int)
    init { }
    val p4 = 4
    init { }
    val p6 = 6
    fun f7() = 7
}

class G97 {
    class N0
    companion object C1
    init { }
    init { }
    companion object C4
}

class G98 {
    class N0
    init { }
    companion object C2
}

class G99 {
    object O0
    fun f1() = 1
    companion object C2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    fun f5() = 5
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    fun f7() = 7
    val p8 = 8
    fun f9() = 9
}

class G100 {
    object O0
    fun f1() = 1
    fun f2() = 2
    val p3 = 3
    fun f4() = 4
    fun f5() = 5
}

class G101 {
    val p0 = 0
    init { }
    class N2
    companion object C3
    object O4
    fun f5() = 5
    init { }
}

class G102 {
    companion object C0
    val p1 = 1
}

class G103 {
    fun f0() = 0
    object O1
    init { }
    init { }
}

class G104 {
    companion object C0
    init { }
    companion object C2
}

class G105 {
    fun f0() = 0
    companion object C1
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G106 {
    constructor(a0: Int)
    init { }
    init { }
    constructor(a3: Int, x: Int, x: Int, x: Int)
    fun f4() = 4
    object O5
    object O6
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G107 {
    companion object C0
    val p1 = 1
    companion object C2
    fun f3() = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G108 {
    constructor(a0: Int)
    fun f1() = 1
    companion object C2
    val p3 = 3
    companion object C4
    class N5
    companion object C6
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G109 {
    init { }
    companion object C1
}

class G110 {
    companion object C0
    val p1 = 1
    init { }
    val p3 = 3
    val p4 = 4
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    fun f7() = 7
    companion object C8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G111 {
    init { }
    object O1
    init { }
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    val p6 = 6
    companion object C7
}

class G112 {
    companion object C0
    companion object C1
    init { }
    val p3 = 3
    companion object C4
}

class G113 {
    init { }
    object O1
}

class G114 {
    companion object C0
    init { }
    init { }
}

class G115 {
    companion object C0
    fun f1() = 1
    init { }
    val p3 = 3
    val p4 = 4
    fun f5() = 5
    val p6 = 6
}

class G116 {
    fun f0() = 0
    class N1
    init { }
    constructor(a3: Int, x: Int, x: Int, x: Int)
    val p4 = 4
}

class G117 {
    constructor(a0: Int)
    constructor(a1: Int, x: Int)
    fun f2() = 2
}

class G118 {
    companion object C0
    constructor(a1: Int, x: Int)
    init { }
    companion object C3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    fun f7() = 7
    init { }
    companion object C9
}

class G119 {
    companion object C0
    val p1 = 1
    init { }
    constructor(a3: Int, x: Int, x: Int, x: Int)
    fun f4() = 4
    val p5 = 5
}

class G120 {
    init { }
    val p1 = 1
    init { }
    init { }
    val p4 = 4
    class N5
    val p6 = 6
    val p7 = 7
}

class G121 {
    constructor(a0: Int)
    object O1
    val p2 = 2
}

class G122 {
    init { }
    val p1 = 1
    object O2
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
}

class G123 {
    val p0 = 0
    init { }
    constructor(a2: Int, x: Int, x: Int)
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    object O5
}

class G124 {
    companion object C0
    constructor(a1: Int, x: Int)
    val p2 = 2
    val p3 = 3
    val p4 = 4
}

class G125 {
    val p0 = 0
    init { }
    val p2 = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    val p4 = 4
}

class G126 {
    object O0
    val p1 = 1
    fun f2() = 2
    class N3
    init { }
    companion object C5
    companion object C6
}

class G127 {
    init { }
    init { }
    init { }
    val p3 = 3
}

class G128 {
    fun f0() = 0
    companion object C1
    constructor(a2: Int, x: Int, x: Int)
    fun f3() = 3
    val p4 = 4
    val p5 = 5
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    companion object C7
    fun f8() = 8
    init { }
}

class G129 {
    companion object C0
    companion object C1
    constructor(a2: Int, x: Int, x: Int)
    companion object C3
    object O4
    companion object C5
}

class G130 {
    fun f0() = 0
    constructor(a1: Int, x: Int)
    init { }
    init { }
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
}

class G131 {
    companion object C0
    init { }
    constructor(a2: Int, x: Int, x: Int)
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G132 {
    init { }
    class N1
    init { }
}

class G133 {
    fun f0() = 0
    init { }
    constructor(a2: Int, x: Int, x: Int)
    init { }
    val p4 = 4
    fun f5() = 5
    val p6 = 6
    fun f7() = 7
    companion object C8
    constructor(a9: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G134 {
    constructor(a0: Int)
    fun f1() = 1
    init { }
    fun f3() = 3
    companion object C4
    fun f5() = 5
}

class G135 {
    companion object C0
    init { }
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G136 {
    fun f0() = 0
    fun f1() = 1
    init { }
    fun f3() = 3
    val p4 = 4
    fun f5() = 5
    init { }
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    fun f8() = 8
    val p9 = 9
}

class G137 {
    val p0 = 0
    fun f1() = 1
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
}

class G138 {
    fun f0() = 0
    class N1
    companion object C2
    val p3 = 3
    companion object C4
    val p5 = 5
    fun f6() = 6
}

class G139 {
    val p0 = 0
    fun f1() = 1
    constructor(a2: Int, x: Int, x: Int)
    val p3 = 3
    class N4
}

class G140 {
    companion object C0
    fun f1() = 1
    init { }
    object O3
    object O4
}

class G141 {
    class N0
    init { }
    init { }
    fun f3() = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    fun f6() = 6
    init { }
    fun f8() = 8
    fun f9() = 9
}

class G142 {
    val p0 = 0
    constructor(a1: Int, x: Int)
    constructor(a2: Int, x: Int, x: Int)
    fun f3() = 3
    val p4 = 4
    constructor(a5: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    val p7 = 7
    companion object C8
    init { }
}

class G143 {
    companion object C0
    val p1 = 1
    val p2 = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    companion object C4
    init { }
    fun f6() = 6
}

class G144 {
    init { }
    companion object C1
    class N2
    val p3 = 3
    companion object C4
}

class G145 {
    init { }
    init { }
    fun f2() = 2
    val p3 = 3
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    init { }
    companion object C6
    fun f7() = 7
    fun f8() = 8
    init { }
}

class G146 {
    val p0 = 0
    constructor(a1: Int, x: Int)
    companion object C2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    constructor(a4: Int, x: Int, x: Int, x: Int, x: Int)
    val p5 = 5
    constructor(a6: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
}

class G147 {
    val p0 = 0
    constructor(a1: Int, x: Int)
    val p2 = 2
    fun f3() = 3
    init { }
    class N5
    init { }
    constructor(a7: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    companion object C8
    init { }
}

class G148 {
    fun f0() = 0
    val p1 = 1
    constructor(a2: Int, x: Int, x: Int)
    fun f3() = 3
}

class G149 {
    constructor(a0: Int)
    constructor(a1: Int, x: Int)
    fun f2() = 2
    constructor(a3: Int, x: Int, x: Int, x: Int)
    class N4
}

class G150 {
    class N0
    val p1 = 1
    companion object C2
    companion object C3
}

class G151 {
    constructor(a0: Int)
    val p1 = 1
    fun f2() = 2
    val p3 = 3
    companion object C4
    companion object C5
    class N6
    companion object C7
}

class G152 {
    val p0 = 0
    fun f1() = 1
    init { }
    init { }
    fun f4() = 4
    val p5 = 5
    init { }
    companion object C7
    constructor(a8: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int, x: Int)
    val p9 = 9
}

class G153 {
    companion object C0
    val p1 = 1
    companion object C2
    val p3 = 3
    fun f4() = 4
}

class G154 {
    fun f0() = 0
    val p1 = 1
    companion object C2
    init { }
    fun f4() = 4
    val p5 = 5
    init { }
    val p7 = 7
}

class G155 {
    class N0
    val p1 = 1
    val p2 = 2
    val p3 = 3
    companion object C4
}

class G156 {
    init { }
    constructor(a1: Int, x: Int)
    init { }
    val p3 = 3
}

class G157 {
    fun f0() = 0
    constructor(a1: Int, x: Int)
    val p2 = 2
    val p3 = 3
}

class G158 {
    class N0
    companion object C1
}

class G159 {
    constructor(a0: Int)
    init { }
    fun f2() = 2
}

class G160 {
    constructor(a0: Int)
    fun f1() = 1
    init { }
    object O3
    class N4
    object O5
    fun f6() = 6
    fun f7() = 7
}
