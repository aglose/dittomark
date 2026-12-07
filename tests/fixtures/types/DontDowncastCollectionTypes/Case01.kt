package c1
fun f(l: List<Int>, s: Set<Int>, m: Map<String, Int>) {
    val a = l as MutableList<Int>
    val b = s as? MutableSet<Int>
    val c = m as MutableMap<String, Int>
}
