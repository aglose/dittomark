package c14

fun test(a: (String) -> Unit = {}, b: (String) -> Unit = {}) {
    a("a")
    b("b")
}

fun foo() {
    test({ }, { }) // Don't flag it as IDE also doesn't flag it and trailing lambda might look more complicated in this case
}
