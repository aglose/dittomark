package c7

class A {
    val t: String? = ""
}
fun test() {
    val a = A()
    if (a.t == null || a.t.length == 0) return
}
