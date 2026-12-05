package c24

fun test(queryParts: List<String>, a: List<String>, b: List<String>, c: List<String>) {
    val dbQueryParts = queryParts.filter { it.length > 1 }.take(3)
    a.size
    b.isEmpty()
    c.isNotEmpty()
}
