fun f(x: Int) {
    if (x > 0) {
        println(1)
    } else
    if (x < 0) {
        println(2)
    } else
    {
        println(3)
    }
    if (x == 1) println(4) else
        println(5)
    if (x == 2) {
    } else // comment
    {
    }
    if (x == 3) {
    } else   {
    }
    val y = when (x) {
        1 -> 2
        else
        -> 3
    }
    val z = if (x > 1) 1 else
        if (x > 2) 2 else 3
    if (x == 4) {
    } else /* c */
    if (x == 5) {
    }
    if (x == 6) {
    }
    else
    {
    }
}
