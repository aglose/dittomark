package cases

fun binary() {
    var i = 0
    var j = 0
    i = (i++)
    i = (i++) + 1
    i = ((i++))
    i += i++
    i == i++
    i + i++
    i < i--
    i = j++
    i = i!!
    i = i++ + i--
    i = i++ * 2 + 1
    i = 1 + i++ * 2
    i = foo(i++)
    i = i++.toInt()
    i = -i++
    i = i ++
    i = i /* c */ ++
    j = i.also { i = i++ }
    foo(i = i++)
    val k = i++
    this.i = i++
    this.i = this.i++
    i = this.i++
    a.i = a.i++
    a.i = a .i++
    arr[0] = arr[0]++
    arr[0] = arr[ 0]++
    i = i++ as Int
    i = (i++ as Int)
    i = i++ ?: 1
    i = if (true) i++ else i--
    i = i
        ++
    i = i++++
    i = (i)++
}

fun visited() {
    var i = 0
    // not visited: the rule does not descend into a binary expression or a return
    val a = 1 + run { i = i++; 2 }
    i = run { i = i++; 2 }
    i = listOf(1).map { i = i-- }.size
    val l = { i = i++ }
    foo { i = i++ }
    if (i == 0) { i = i++ }
    if (i = i++) { }
    (i = i++)
    foo(bar = baz, qux = (i = i++))
    val s = "${i = i++}"
}

fun returns(): Int {
    var i = 0
    var j = 0
    return i++
    return (i++)
    return ((i++))
    return i++ + 1
    return 1 + i++
    return i++ + j--
    return i++.toInt()
    return foo(i++)
    return -i++
    return i!!
    return i++ as Int
    return if (true) i++ else j++
    return i--
    return unknown++
    return this.i++
    return i ++
    return run { return i++ }
    return i++++
    return@returns i++
    return listOf(1).map { return@map i++ }.size
    return 1 + (i++)
    return arr[i++]
    return (i)++
}

fun noLocals(): Int {
    return i++
    return (i++) + 1
}

fun param(i: Int): Int {
    return i++
}

fun localInNested(): Int {
    // any property anywhere in the function counts
    val o = object {
        var deep = 0
    }
    fun inner() {
        var inner = 0
    }
    return deep++ + inner--
}

fun nestedFunction(): Int {
    var outer = 0
    fun inner(): Int {
        // the nearest function is searched, not the outer ones
        return outer++
    }
    val anonymous = fun(): Int {
        var mine = 0
        return mine++ + outer++
    }
    val lambda = {
        return@lambda outer++
    }
    return 0
}

fun destructured(): Int {
    val (a, b) = 1 to 2
    for (x in 1..2) { }
    return a++ + x++
}

fun `back ticks`(): Int {
    var `my var` = 0
    var plain = 0
    return `my var`++ + `plain`++
}

val topGetter: Int
    get() {
        return topProp++
    }

var topProp = 0

val topLambda = {
    return@topLambda whatever++
}

class Props(val ctor: Int, var mutable: Int, plain: Int) {
    var member = 0

    val getter: Int
        get() {
            return member++
        }

    val getter2: Int
        get() {
            return ctor++ + mutable-- + plain++ + unknown++
        }

    val lambda = {
        return@lambda member++
    }

    init {
        run {
            return@run member--
        }
    }

    fun inFunction(): Int {
        return member++
    }

    class Nested {
        var nestedProp = 0
        val g: Int
            get() {
                return member++ + nestedProp++
            }
    }

    // after Nested was visited, its properties are still the current ones
    val afterNested: Int
        get() {
            return member++
        }

    val afterNested2: Int
        get() {
            return nestedProp++
        }
}

// the last class visited was Props.Nested
val afterClass: Int
    get() {
        return nestedProp++
    }

val afterClass2: Int
    get() {
        return member++
    }

object Obj {
    var objProp = 0
    val g: Int
        get() {
            return objProp++
        }
    val h: Int
        get() {
            return nestedProp++
        }
}

enum class E(var x: Int) {
    A(1) {
        var entryProp = 0
        val g: Int
            get() {
                return entryProp++
            }
        val h: Int
            get() {
                return x++
            }
    },
    B(2);

    // the last class visited is the entry B
    val g: Int
        get() {
            return x++
        }
    val h: Int
        get() {
            return entryProp++
        }
}

interface I {
    var ip: Int
    val g: Int
        get() {
            return ip++
        }
}

class HiddenClass {
    var seen = 0
    val v = 1 + run {
        // not visited: inside a binary expression
        class Hidden { var hidden = 0 }
        2
    }
    val g: Int
        get() {
            return seen++
        }
    val h: Int
        get() {
            return hidden++
        }
}

class LocalClassHolder {
    var holderProp = 0
    fun f() {
        class Local { var localProp = 0 }
    }
    val g: Int
        get() {
            return holderProp++
        }
    val h: Int
        get() {
            return localProp++
        }
}

class `Tick Props` {
    var `tick prop` = 0
    val g: Int
        get() {
            return `tick prop`++
        }
}

@Suppress("UselessPostfixExpression")
fun suppressed(): Int {
    var i = 0
    i = i++
    return i++
}
