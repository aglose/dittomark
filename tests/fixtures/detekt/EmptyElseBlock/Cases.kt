package cases

fun reportsEmptyElse() {
    val i = 0
    if (i == 0) {
        println(i)
    } else {

    }
}

fun reportsEmptyElseWithTrailingSemicolon() {
    val i = 0
    if (i == 0) {
        println(i)
    } else ;
}

fun reportsEmptyElseWithTrailingSemicolonOnNewLine() {
    var i = 0
    if (i == 0) {
        println(i)
    } else
    ;
    i++
}

fun reportsEmptyElseWithTrailingSemicolonAndBraces() {
    var i = 0
    if (i == 0) {
        println()
    } else; {
    }
    i++
}

fun nonemptyElseWithBraces() {
    var i = 0
    if (i == 0) {
        println(i)
    } else {
        i++
    }
}

fun nonemptyElseWithoutBraces() {
    var i = 0
    if (i == 0) {
        println(i)
    } else i++
}

fun nonemptyElseWithoutBracesButSemicolon() {
    var i = 0
    if (i == 0) {
        println(i)
    } else i++;
}

fun reportsEmptyIfWithTrailingSemicolon() {
    var i = 0
    if (i == 0);
    i++
}

fun reportsEmptyIfWithTrailingSemicolonOnNewLine() {
    var i = 0
    if (i == 0)
    ;
    i++
}

fun reportsEmptyIfWithTrailingSemicolonAndBraces() {
    var i = 0
    if (i == 0); {
    }
    i++
}

fun nonemptyIfWithBraces() {
    var i = 0
    if (i == 0) {
        i++
    }
}

fun nonemptyIfWithoutBraces() {
    var i = 0
    if (i == 0) i++
}

fun nonemptyIfWithoutBracesButSemicolon() {
    var i = 0
    if (i == 0) i++;
}

fun emptyIfButNonemptyElse() {
    var i = 0
    if (i == 0) ;
    else i++
}

fun emptyIfAndElseIfButNonemptyElse() {
    var i = 0
    if (i == 0) ;
    else if (i == 1) ;
    else i++
}

fun semicolons(a: Boolean, c: Boolean, l: List<Int>) {
    if (a) b();
    if (a) b() ;
    if (a) { b() };
    if (a) {};
    if (a) b() // c
    ;
    if (a) b()/* c */;
    if (a) b() else d();
    if (a) b() else d() ;
    if (a) ;
    if (a) /* c */ ;
    if (a)
        ;
    if (a) ; else b()
    if (a) ; else b();
    if (a) else b()
    if (a) else b();
    if (a) b() else ;
    if (a) b() else /* c */ ;
    if (a) b() else // c
    ;
}

fun blocks(a: Boolean, c: Boolean) {
    if (a) {} else {}
    if (a) { /* c */ } else { // c
    }
    if (a) { ; } else { ; }
    if (a) b() else if (c) d() else {}
    if (a) b() else if (c) {} else e()
    if (a) {} else if (c) {} else {}
    if (a)
    {
    }
    else
    {
    }
    if (a) {{}} else {{}}
}

fun nesting(a: Boolean, c: Boolean, l: List<Int>) {
    if (a) if (c) d();
    if (a) if (c) d() else e();
    if (a) if (c) ;
    if (a) ; else if (c) ; else d()
    if (a) ; else if (c) ;
    if (a) b() else if (c) d();
    val x = if (a) 1 else 2;
    val y = if (a) b();
    l@ if (a) b();
    @Suppress("x") if (a) b();
    (if (a) b());
    for (i in l) if (a) b();
    for (i in l) if (a) ;
    while (a) if (a) b();
    while (a) if (a) ;
    do if (a) b() while (a)
    when (a) {
        true -> if (a) b();
        else -> if (a) ;
    }
    when (a) {
        true -> { if (a) b(); }
        else -> { if (a) ; }
    }
    run { if (a) b(); }
    run { if (a) ; }
    val f = { if (a) b(); }
    val g = { it: Int -> if (a) ; }
    try { if (a) b(); } catch (e: Exception) { if (a) ; } finally { if (a) b() else ; }
    foo(if (a) b() else d());
    x = if (a) b() else d();
    return if (a) b();
}

fun single(a: Boolean) = if (a) b();

class InClass(a: Boolean) {
    init { if (a) b(); }

    val p: Int
        get() { if (a) ; return 1 }

    constructor() : this(true) { if (a) b() else ; }
}

fun expressionBody(a: Boolean) = if (a) b();

fun expressionBodySpace(a: Boolean) = if (a) b() ;

fun expressionBodyElse(a: Boolean) = if (a) b() else ;

fun expressionBodyThen(a: Boolean) = if (a) ;

fun expressionBodyBoth(a: Boolean) = if (a) b() else d();

fun expressionBodyNested(a: Boolean) = run { 1 } + if (a) b();

fun locals(a: Boolean) {
    fun inner(a: Boolean) = if (a) b();
    val anon = fun(a: Boolean) = if (a) b();
    val anonThen = fun(a: Boolean) = if (a) ;
    val y = if (a) b();
    val yThen = if (a) ;
    val (p, q) = if (a) b();
    val z by if (a) b();
    when (val w = if (a) b()) {}
}

val topLevel = if (a) b();

val topLevelSpace = if (a) b() ;

val topLevelThen = if (a) ;

val topLevelElse = if (a) b() else ;

val topLevelBoth = if (a) b() else d();

val topLevelDelegate by if (a) b();

val topLevelNested = 1 + if (a) b();

val topLevelGetter: Int get() = if (a) b();

var topLevelAccessors: Int = 0
    get() = if (a) ;
    set(value) = if (a) b();

class Members(a: Boolean) {
    val member = if (a) b();
    val memberThen = if (a) ;
    val memberDelegate by if (a) b();
    val memberGetter: Int get() = if (a) b();
    var memberSetter: Int = 0
        set(value) = if (a) b() else ;

    fun method() = if (a) b();

    companion object {
        val inCompanion = if (a) b();
    }
}

object Obj {
    val inObject = if (a) b();
}

enum class En {
    A;

    val inEnum = if (a) b();
}

interface In {
    val inInterface: Int get() = if (a) b();

    fun m() = if (a) b();
}

fun beforeElse(a: Boolean, c: Boolean, l: List<Int>) {
    if (a) if (c) d() else ; else e()
    if (a) if (c) else d(); else e()
    if (a) if (c) d() else e(); else f()
    if (a) if (c) d(); else e()
    if (a) if (c) ; else e()
    if (a) if (c) d() else e() ; else f()
    if (a) { if (c) d(); } else e()
}

fun endsEmpty(a: Boolean, c: Boolean, l: List<Int>) {
    if (a) while (c) ;
    if (a) for (i in l) ;
    if (a) while (c);
    if (a) b() else while (c) ;
    if (a) while (c) if (a) ;
    if (a) do while (c);
    if (a) do while (c) ;
    if (a) { } else if (c) ;
    if (a) l@ if (c) ;
    if (a) try { } finally { };
    if (a) x = if (c) ;
    if (a) b() + if (c) ;
    if (a) return if (c) ;
    if (a) while (c) { } ;
    val v = if (a) while (c) ;
}
