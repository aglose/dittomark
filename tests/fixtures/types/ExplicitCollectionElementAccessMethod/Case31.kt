package c31

class Custom { fun get(i: Int) = 42 }
fun f() {
    val custom = Custom()
    val value = custom.get(0)
}
