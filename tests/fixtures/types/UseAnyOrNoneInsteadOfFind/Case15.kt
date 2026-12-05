package c15

fun f(l: List<Int>, m: Map<String, Int>, s: Set<String>, a: IntArray, str: String, cs: CharSequence) {
    val a1 = m.entries.find { it.value > 1 } != null
    val a2 = m.values.firstOrNull() != null
    val a3 = s.find { it.isEmpty() } == null
    val a4 = a.find { it > 1 } != null
    val a5 = a.lastOrNull() == null
    val a6 = str.find { it == 'a' } != null
    val a7 = cs.firstOrNull { it == 'a' } == null
    val a8 = m.keys.lastOrNull() != null
}
