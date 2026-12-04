package cases

fun blocks(a: Boolean, x: Int) {
    try {} catch (e: Exception) {}
    try { } catch (_: Exception) {} finally {}
    try { x } catch (ignored: Exception) { } catch (expected: Exception) {} catch (expectedX: Exception) {}
    try { x } catch (`ignore me`: Exception) {} catch (e: Exception) { /* c */ } finally { /** kdoc */ }
    try { x } catch (e: Exception) { ; } finally { ;; }
    val y = try {} finally {}
    val z = try { 1 } catch (e: Throwable) { } finally { }
    for (i in 0..1) {}
    for (i in 0..1) ;
    for (i in 0..1) l@{}
    for (i in 0..1) @Suppress("x") {}
    for ((p, q) in listOf(1 to 2)) { }
    while (a) {}
    while (a) ;
    while (a) { /* c */ }
    do {} while (a)
    do { } while (a);
    do while (a)
    do ; while (a)
    do /* c */ {} while (a)
    when {}
    when (x) {}
    when (val q = x) { }
    when { /* c */ }
    when {
    }
    val w = when (x) {}
    if (a) {}
    if (a) {} else {}
    if (a) { /* c */ } else { // c
    }
    if (a) x else {}
    if (a) {} else if (a) {} else {}
    if (a) l@{} else l2@{}
    if (a) @Suppress("x") {} else {}
    if (a) ({}) else ({})
    val v = if (a) {} else {}
    run { if (a) {}; if (a) x; }
    run { if (a) x; }
    if (a) x;
    if (a) x
    ;
    if (a) x /* c */;
    if (a) ;
    if (a) else x
    if (a) x else ;
    if (a) x else ;;
    l@ if (a) x;
    @Suppress("x") if (a) x;
    (if (a) x);
    return if (a) Unit;
}

fun exprBody(a: Boolean) = if (a) Unit;
val top = if (true) 1 else 2;
val top2 = if (true) 1;
class K { val m = if (true) 1; fun f() = if (true) 2; val g get() = if (true) 3;
    init { if (true) 4; }
}

class Inits {
    init {}
    init { /* c */ }
    init { ; }
    init { class In { init {} } }
    init { object { init {} } }
    constructor() {}
    constructor(x: Int) : this() { }
    constructor(x: Long) : this() { /* c */ }
    constructor(x: Short) : this() { class In { constructor() {} } }
    constructor(x: Byte) : this()
    constructor(x: Char) : this() { ;; }
    val p = object { init {} ; constructor() {} }
    fun f() { class Loc { init { } ; constructor() {} } }
}
