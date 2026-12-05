package p13

fun use(a: Any?) {}
fun never(): Nothing = throw Exception()
fun bar(): Int = 1

fun j3(m: java.util.HashMap<String, String>, c: java.util.concurrent.ConcurrentHashMap<String, String>, mm: MutableMap<String, String>) {
    m.remove("a")!!
    m.remove("a")?.length
    m["a"]!!
    m.get("a")!!
    c.remove("a")!!
    c["a"]!!
    c.get("a")?.length
    mm.remove("a")!!
    m.getOrDefault("a", "b")!!
    m.size!!
    m.keys!!
    m.values.first()!!
    m.remove("a") ?: return
    c.remove("a") ?: return
    mm.remove("a") ?: return
    c.putIfAbsent("a", "b")!!
    c.getOrPut("a") { "b" }!!
    m.getOrPut("a") { "b" }!!
    m.entries.first().value!!
    m.entries.first().key?.length
}

fun j4(l: java.util.ArrayList<String>, s: java.lang.StringBuilder, f: java.io.File, t: Thread) {
    l[0]!!
    l.get(0)!!
    l.first()!!
    l.removeAt(0)!!
    s.toString()!!
    s.append("a")!!
    f.name!!
    f.parentFile!!
    f.listFiles()!!
    f.listFiles()?.size
    f.parentFile?.name
    t.name!!
    System.getProperty("a")!!
    System.getenv("a")?.length
    java.util.UUID.randomUUID().toString()!!
    "a".toRegex().find("a")!!
    String.format("a")!!
}

class O(val v: String?)

fun c1(o: O?) {
    val n = o?.v
    if (o?.v != null) n!!
}

fun c2(o: O?) {
    val n = o?.v
    if (o != null && o.v != null) n!!
}

fun c3(o: O?) {
    val n = o?.v
    if (n != null) {
        o!!
        o.v!!
        o?.v
    }
}

fun c4(o: O) {
    val n = o.v
    if (o.v != null) n!!
    if (n != null) o.v!!
}

fun c5(o: O?) {
    val n = o?.v
    if (o != null) {
        if (n != null) o.v!!
        if (o.v != null) n!!
    }
}

fun c6(o: O?) {
    val n = o?.v
    n?.let { it!! }
    if (o != null) {
        n?.length
        n ?: bar()
    }
}

fun c7(o: O?) {
    val price = o?.v
    use(price?.let { it.length } ?: "-")
    price?.length
    if (o == null) return
    price?.length
    price!!
}

class P(val q: O)

fun c8(p: P?) {
    val n = p?.q
    n?.v
    n!!
    val m = p?.q?.v
    if (m != null) {
        p!!
        p.q!!
        p.q.v!!
    }
}

fun c9(o: O?) {
    val n = o?.v
    if (o?.v == null) return
    n!!
    o!!
}
