package c8

fun b(vararg bla: Int) = Unit
fun a(vararg bla: Int) {
    b(*bla)
}
