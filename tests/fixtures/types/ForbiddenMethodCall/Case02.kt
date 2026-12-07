package case02

fun println(s: String) {}

fun test() {
    println("local shadow")
    unknownCall()
}
