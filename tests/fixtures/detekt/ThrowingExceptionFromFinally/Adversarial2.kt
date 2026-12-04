package adv

fun f1() {
    try {} finally { run { throw Exception("a") } }
    try {} finally {
        fun g() { throw Exception("b") }
        val o = object { fun h() { throw Exception("c") } }
        try {} catch (e: Exception) { throw e } finally { throw Exception("d") }
    }
    try {
        try {} finally { throw Exception("e") }
    } catch (e: Exception) {
        try {} finally { throw Exception("f") }
    } finally {}
    val x = try { 1 } finally { throw Exception("g") }
    try {} finally { if (true) throw Exception("h") else throw Exception("i") }
    try {} finally { "${throw Exception("j")}" }
    try {} finally {
        try {} finally {
            try {} finally { throw Exception("k") }
        }
    }
}
class F2 {
    val p = try { 1 } finally { throw Exception("l") }
    fun q(x: Int = try { 1 } finally { throw Exception("m") }) {}
}
