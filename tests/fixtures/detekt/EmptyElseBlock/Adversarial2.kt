package cases2

fun g(a: Boolean, b: Boolean, x: Int): Int {
    if (a) if (b) x else x; else x
    if (a) if (b) x; else x
    if (a) while (b) ; else x
    if (a) while (b);
    if (a) for (i in 0..x);
    if (a) do x while (b);
    if (a) x else /* c */ ;
    if (a) x else
    ;
    if (a) /* c */ ;
    if (a)
    ;
    if (a) x = if (b) 1;
    var y = 0
    if (a) y = 1;
    if (a) y += 1;
    if (a) y++;
    if (a) ++y;
    if (a) y.inc();
    if (a) { };
    if (a) {} else {};
    if (a) return 1;
    if (a) throw Exception();
    if (a) l@{ };
    if (a) { x -> };
    if (a) { -> }
    if (a) @Suppress("x") x;
    if (a) when {};
    if (a) try {} catch (e: Exception) {};
    if (a) object {};
    if (a) "s";
    if (a) "${if (b) x;}"
    val l = { if (a) x; }
    val m = { if (a) x }
    val n = run { if (a) x; 1 }
    when (x) { 1 -> if (a) x; else -> {} }
    when (x) { 1 -> { if (a) x; } else -> {} }
    for (i in 0..x) if (a) x;
    while (b) if (a) x;
    do if (a) x; while (b)
    if (a) x; if (b) x;
    if (a) x;// c
    if (a) x;/* c */
    if (a) x ;
    return if (a) 1 else 2;
}

class C(val a: Boolean) {
    val p1 = if (a) 1;
    val p2: Int? get() = if (a) 1;
    var p3: Int = 0
        set(v) = if (a) Unit;
    val p4 = if (a) 1 else if (a) 2;
    val (d1, d2) = if (a) 1 to 2;
    fun f1() = if (a) 1;
    fun f2() = if (a) 1 else 2;
    fun f3() { if (a) 1; }
    init { if (a) 1; }
    constructor() : this(true) { if (a) 1; }
    val p5 = object { val q = if (a) 1; }
    val p6 by lazy { if (a) 1; }
}
val t1 = if (true) 1;
fun t2() = if (true) 1;
val t3 get() = if (true) 1;
