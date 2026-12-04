fun string(id: String) = 0f
fun floatOrNull(id: String) = id.toFloatOrNull()
fun test() {
    val index = 0
    val segments = intArrayOf()
    string("id") to (floatOrNull("progress") ?: (index.toFloat() / (segments.size - 1)))
    val progress = floatOrNull("progress") ?: (index.toFloat() / (segments.size - 1))
}
