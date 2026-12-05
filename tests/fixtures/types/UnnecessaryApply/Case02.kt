package c2

fun f() {
    val a: Int? = null
    // Resolution: we can't say here if plus is on 'this' or just a side effect when a is not null
    // However such cases should be better handled with an if-null check instead of misusing apply
    a?.apply {
        plus(1)
    }
}
