data class InScript(val x: Int) {
    fun f() {}
    fun toY() {}
}
fun local() { data class Local(val x: Int) { fun g() {} } }
