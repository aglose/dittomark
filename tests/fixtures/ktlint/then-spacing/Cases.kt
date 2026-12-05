fun f(a: Boolean, b: Int) {
    if (a) b else 1
    if (a)b else 1
    if (a)  b else 1
    if (a)
        b
    else
        1
    if (a) b
    if (a)b
    if (a) { b } else { 1 }
    if (a){ b } else { 1 }
    if (a) { b }else { 1 }
    if (a){ b }else{ 1 }
    if (a) b; else 1
    if (a) b;else 1
    if (a) b /* c */ else 1
    if (a) b/* c */ else 1
    if (a)/* c */ b else 1
    if (a) /* c */b else 1
    if (a) b // c
    else 1
    if (a) b// c
    else 1
    if (a) {
        b
    }
    else {
        1
    }
    if (a) {
        b
    } else if (a)b else 2
    val x = if (a)1 else 2
    val y = if (a) 1else 2
    val z = if (a) (1)else(2)
    foo(if (a) 1 else 2)
    foo(if (a)1)
    foo(if (a) 1)
    while (a) if (a)b else 1
    when (a) { true -> if (a)b else 1; else -> 2 }
    if (a) return
    if (a) return else b
    if (a) return;else b
    if (a) if (b > 1) 1 else 2 else 3
    if (a) if (b > 1)1 else 2else 3
    if (a) {} else {}
    if (a){}else{}
    if (a) b else if (a) 1 else 2
}
