package c17

fun Map<*,*>.get(index: Int, offset: Int): Int? = null
fun f() {
    val map = mapOf<String, String>()
    map.get(0, 0)!!
}
