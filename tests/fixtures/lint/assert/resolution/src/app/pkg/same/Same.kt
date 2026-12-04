package app.pkg.same

fun assert(value: Boolean) {
    if (!value) throw IllegalStateException()
}

fun usesSamePackage(i: Int) {
    var y = i
    assert(y++ > 0)
    assert(run { true })
}
