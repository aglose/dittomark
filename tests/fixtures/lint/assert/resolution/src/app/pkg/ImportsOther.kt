package app.pkg

import app.pkg.util.assert

fun usesImported(i: Int) {
    var y = i
    assert(y++ > 0)
    assert(run { true })
}
