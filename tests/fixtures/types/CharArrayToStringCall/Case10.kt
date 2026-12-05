package c10

fun f(chars: List<CharArray>, m: Map<String, CharArray>, arr: Array<CharArray>) {
    println(chars[0].toString())
    println(chars.first().toString())
    println("${chars[0]}")
    println("${m["a"]}")
    println(m["a"].toString())
    println("" + arr[0])
    println(arr.map { it.toString() })
    println(arr.map { "$it" })
    chars.forEach { println("" + it) }
}
