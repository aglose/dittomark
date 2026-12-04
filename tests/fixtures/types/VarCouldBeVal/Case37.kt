package c37

interface Counter {
    fun next(): Int
}

// The literal's own `var` is assigned inside it: not a candidate to report.
fun assignedInside(): Counter = object : Counter {
    var n = 0
    var idle = 0
    override fun next(): Int {
        n += 1
        return n
    }
}

// Returned through a variable: its properties escape. A literal that stays does not.
fun throughVariable(): Any {
    val kept = object {
        var stays = 1
    }
    val given = object {
        var leaves = 1
    }
    println(kept.stays)
    return given
}

// The variable is assigned the literal after the `return` that names it has been seen.
fun late(flag: Boolean): Any {
    var holder: Any = 1
    if (flag) {
        return holder
    }
    holder = object {
        var afterwards = 1
    }
    return 2
}

// On a branch, and as the last statement of a block.
fun branches(flag: Boolean): Any {
    val picked = if (flag) {
        println()
        object {
            var first = 1
        }
    } else {
        object {
            var second = 1
        }
    }
    return if (flag) picked else {
        object {
            var third = 1
            private var hidden = 1
        }
    }
}

// Assigned from outside, through the variable that holds the object.
fun fromOutside() {
    val o = object {
        var touched = 1
        var untouched = 1
    }
    o.touched = 2
    println(o.untouched)
}
