package p

fun f(c: Boolean, xs: List<Int?>): Int? {
    for (x in xs) { /* c */ break }
    for (x in xs) {
        // c
        return x
    }
    for (x in xs) { x ?: continue; return x }
    for (x in xs) { return x ?: break }
    for (x in xs) { return (x ?: break) }
    for (x in xs) { return x ?: return 1 }
    for (x in xs) return x ?: continue
    for (x in xs) { if (c) break; return x }
    for (x in xs) { val y = x ?: break; return y }
    for (x in xs) { foo { return@foo }; return x }
    for (x in xs) { foo { return 1 }; return x }
    for (x in xs) { fun g() { return }; return x }
    for (x in xs) { class K { fun g() { break } }; return x }
    for (x in xs) { throw Exception() }
    for (x in xs) { l@ break }
    for (x in xs) { @A break }
    for (x in xs) { (break) }
    for (x in xs) { break; continue }
    for (x in xs) {
        return x
        break
    }
    a@ for (x in xs) { continue@a }
    a@ for (x in xs) { break@a }
    a@ for (x in xs) { if (c) continue@a; break }
    a@ for (x in xs) { if (c) continue; break }
    a@ for (x in xs) { for (y in xs) continue@a; break }
    a@ for (x in xs) { for (y in xs) { continue; continue@a }; break }
    `a b`@ for (x in xs) { if (c) continue@`a b`; break }
    a@ @A for (x in xs) { if (c) continue@a; break }
    a@ b@ for (x in xs) { if (c) continue@b; break }
    a@ for (x in xs) continue@a
    a@ for (x in xs) {
        /** [x] */
        break
    }
    while (c) break
    while (c) @A break
    while (c) l@ { break }
    while (c) @A { break }
    while (c) ;
    do break while (c)
    do { continue } while (c)
    do while (c)
    do { if (c) return 1 else return 2 } while (c)
    for (x in xs) if (c) break else continue
    for (x in xs) when { else -> break }
    for (x in xs) { return when { c -> 1; else -> break } }
    for (x in xs) { return if (c) 1 else return 2 }
    for (x in xs) { return run { break } }
    for (x in xs) { run { break }; return 1 }
    for (x in xs) { try { break } finally {} }
    val l = { for (x in xs) { return@f 1 } }
    for (x in xs) { return@f 1 }
    for (x in xs) { x?.let { return it }; return 0 }
    for (x in xs) { x ?: return 0; return 1 }
    for (x in xs) { c && return 1; return 2 }
    for (x in xs) { foo(return 1) ; return 2 }
    for (x in xs) { for (y in xs) break; return 2 }
    return null
}
