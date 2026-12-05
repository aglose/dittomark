package c9

fun b(vararg bla: String) = Unit

fun a(vararg bla: Int) {
    val bla = arrayOf("")
    b(*bla)
}
