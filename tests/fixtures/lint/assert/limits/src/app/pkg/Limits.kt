package app.pkg

fun depth(i: Int) {
    var y = i
    assert(0 < ((((((((y++)))))))))
    assert(0 < (((((((((y++))))))))))
    assert(0 < (((((((((y)))))))) + (((((((y--)))))))))
}

fun statements(i: Int) {
    var y = i
    assert(if (y > 0) { Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; y++; true } else false)
    assert(if (y > 0) { Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; Unit; y++; true } else false)
}
