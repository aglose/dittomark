package c16

fun f(ca: CharArray) {
    println("""$ca""")
    println("""
        ${ca}
    """.trimIndent())
    println("a${"b$ca"}c")
    println("${"x".toCharArray()}${ca}")
}
