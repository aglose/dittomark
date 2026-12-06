package p16

fun use(a: Any?) {}

fun t1() {
    tx!!
    ty!!
    ty1!!
    tz!!
    tz0!!
    tb!!
    tg!!
    tgn!!
    tl!!
    tl[0]!!
    ts!!
    tn!!
    ti!!
    tc!!
    tq!!
    tx?.length
    ty?.length
    ts?.length
    tc?.length
    tz0?.name
    tg?.length
}

fun t2() {
    inf()!!
    inf2()!!
    inf3()!!
    inf4()!!
    inf5()!!
    inf2()?.length
    inf4()?.length
    mk()!!
    mk2()!!
    mk2(1)!!
    Foo(1)!!
    Foo("a")!!
    Bar()!!
    gen("a")!!
    gen(mk())!!
}

fun t3(h: Holder, n: Holder?) {
    h.a!!
    h.b!!
    h.c!!
    h.d!!
    h.e!!
    h.f!!
    h.g!!
    h.h!!
    h.v!!
    h.w!!
    h.lazyOne!!
    h.m()!!
    h.m2()!!
    h.declared!!
    h.sure!!
    Holder.ca!!
    Holder.cb!!
    Holder.CC!!
    Single.a!!
    Single.b!!
    Single.c!!
    h.b?.length
    h.e?.length
    h.sure?.length
    h.c?.name
    Single.b?.length
    if (h.a != null) h.a!!
    if (h.f != null) h.f!!
    if (h.declared != null) h.declared!!
    if (h.v != null) h.v!!
    if (h.w != null) h.w!!
    if (h.lazyOne != null) h.lazyOne!!
    if (Single.a != null) Single.a!!
    if (Single.c != null) Single.c!!
    if (tx != null) tx!!
    if (Holder.ca != null) Holder.ca!!
    n?.sure!!
    n?.declared!!
    if (n != null) {
        n.sure!!
        n.declared!!
        n?.sure
    }
    val s = n?.sure
    s!!
    if (n?.declared != null) {
        n!!
        n.declared!!
    }
}

fun t4(e: E, d: D, l: List<D>, m: Map<String, D>) {
    e.label!!
    E.A.label!!
    if (e.label != null) e.label!!
    d.x!!
    d.y!!
    if (d.x != null) d.x!!
    val (x, y) = d
    x!!
    y!!
    l[0].x!!
    l.first().x!!
    l.firstOrNull()!!.x!!
    m["a"]!!.x!!
    m.getValue("a").x!!
    l.forEach { it.x!! }
    l.map { it.x!! }
    l.filter { it.x != null }.map { it.x!! }
    l.count { it.x!!.length <= it.y!! }
    for (i in l) i.x!!
    val c = d.copy(x = null)
    c.x!!
    d.copy().y!!
    d.component1()!!
    d.component2()!!
    d.toString()!!
    d.hashCode()!!
    e.name!!
    e.ordinal!!
    E.valueOf("A")!!
    E.values()!!
    E.entries!!
    E.entries.first()!!
}
