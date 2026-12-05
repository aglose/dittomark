package c63

fun f(m: MutableMap<String, Int>, n: Int) {
    m.put("a", 1)
    val a = m.put("a", 1)
    if (n > 0) m.put("a", 1)
    if (n > 0) { m.put("a", 1) }
    if (n > 0) { m.put("a", 1) } else { m.put("b", 2) }
    when (n) { 1 -> m.put("a", 1); else -> { m.put("b", 2) } }
    for (i in 0..n) m.put("a", i)
    for (i in 0..n) { m.put("a", i) }
    while (n > 5) { m.put("a", 1); break }
    println(m.put("a", 1))
    m.put("a", 1)?.let { }
    m.put("a", 1) ?: 0
    try { m.put("a", 1) } catch (e: Exception) { m.put("b", 2) }
    val b = if (n > 0) { m.put("a", 1) } else { null }
    val c = when (n) { 1 -> { m.put("a", 1) } else -> null }
    val d = try { m.put("a", 1) } finally { }
}
