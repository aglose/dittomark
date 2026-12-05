package c15

fun f(vararg cas: CharArray, vararg cs: Char) {
    println(cas[0].toString())
    println(cs.toString())
    println("$cs")
    println("${cas[0]}")
    println(cas.toString())
}
