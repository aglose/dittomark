package c18

operator fun Map<*,*>.get(one: Int): Int? = null
fun f() {
    val map = mapOf<String, String>()
    map[0]!!
}
