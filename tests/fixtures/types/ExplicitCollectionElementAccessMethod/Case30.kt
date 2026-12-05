package c30

class Custom { operator fun get(i: Int) = 42 }
fun f() {
    val custom = Custom()
    val value = custom.get(0)
}
