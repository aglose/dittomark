package sample

fun unit() {}
fun int(): Int = 1
class Control {
    var x = 0
    fun f(a: Boolean, l: List<Int>) {
        if (a)
        unit()
        if (a) unit()
        else
        unit()
        for (i in l)
        unit()
        while (a)
        unit()
        do
        unit()
        while (a)
        if (a)
            unit()
        if (a)
        return
        unit()
        if (a)
        x = 2
        return
    }
    fun f2(a: Boolean, l: List<Int>) {
        if (a)
        return
        return
    }
    fun f3(a: Boolean) {
        if (a)
        unit()
        else if (a)
        unit()
        if (a) unit()
        else
        if (a) unit()
        if (a)
        if (a) unit()
    }
    fun f4(a: Boolean) {
        for (i in 0..2) {
            if (a)
            continue
            unit()
            if (a)
            break
            continue
            if (a)
            throw Exception()
        }
    }
    fun f5(a: Boolean, l: List<Int>) {
        l.forEach {
            if (a)
            unit()
            if (a)
            return@forEach
            unit()
        }
        l.forEach {
            if (a)
            return@forEach
            unit()
        }
        l.forEach {
            if (a)
            unit()
        }
    }
    fun f6(a: Boolean) {
        if (a)
          unit()
        if (a) {
        unit()
        }
        unit(); if (a)
        unit()
        lab@ while (a)
        unit()
        (if (a)
        unit() else unit())
        if (a)
        // comment
        unit()
    }
    fun f7(a: Boolean) {
        when {
            a -> if (a)
            unit()
        }
        if (a)
	unit()
    }
}
