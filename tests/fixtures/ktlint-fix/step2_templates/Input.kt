package test.pkg

fun templates(name: String, count: Int): String {
    val a = "Hello ${name}!"
    val b = "${count} items"
    val c = "${name}_suffix"
    val d = "${name.length}"
    return a + b + c + d
}
