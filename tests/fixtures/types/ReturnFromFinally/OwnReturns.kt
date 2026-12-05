package own1

fun lambdaInFinally(list: List<Int>) {
    try {
    } finally {
        list.forEach { return }
    }
}

fun lambdaLabeled(list: List<Int>) {
    try {
    } finally {
        list.forEach { return@forEach }
    }
}

fun localFun() {
    try {
    } finally {
        fun inner(): Int {
            return 1
        }
        inner()
    }
}

fun anonymousFun() {
    try {
    } finally {
        val f = fun(): Int { return 1 }
        f()
    }
}

fun objectInFinally() {
    try {
    } finally {
        val o = object : Runnable {
            override fun run() {
                return
            }
        }
        o.run()
    }
}

fun inCatch(): Int {
    try {
        return 1
    } catch (e: Exception) {
        return 2
    } finally {
        println()
    }
}

fun nestedTry(): Int {
    try {
        return 1
    } finally {
        try {
            println()
        } finally {
            return 3
        }
    }
}

fun nestedInTry(): Int {
    try {
        try {
            return 1
        } finally {
            return 2
        }
    } finally {
        println()
    }
}

fun withValue(): Int {
    try {
        println()
    } finally {
        return 5
    }
}

fun labeledFun(): Int {
    try {
        println()
    } finally {
        return@labeledFun 5
    }
}

fun lambdaBody(list: List<Int>) = list.map {
    try {
        it
    } finally {
        return@map 3
    }
}

fun lambdaBodyUnlabeled(list: List<Int>) {
    list.forEach {
        try {
            println(it)
        } finally {
            return
        }
    }
}

class Holder {
    constructor() {
        try {
        } finally {
            return
        }
    }

    val getter: Int
        get() {
            try {
                return 1
            } finally {
                return 2
            }
        }

    var setter: Int = 0
        set(value) {
            try {
                field = value
            } finally {
                return
            }
        }

    val initializer: Int = run {
        try {
            1
        } finally {
            return@run 2
        }
    }

    val lazyProp: Int by lazy {
        try {
            1
        } finally {
            return@lazy 2
        }
    }

    init {
        try {
        } finally {
            run { return@run }
        }
    }

    fun withDefault(a: () -> Int = {
        try {
            1
        } finally {
            return@run
        }
    }) {
    }
}

fun expressionBody(): Int = try {
    1
} finally {
    return 2
}

fun localProperty() {
    try {
    } finally {
        val v = run { return }
    }
}

fun localFunWithLambda() {
    try {
    } finally {
        fun inner() {
            run { return }
        }
        inner()
    }
}

fun multiple(): Int {
    try {
        println()
    } finally {
        if (System.nanoTime() > 0) return 1
        return 2
    }
}

fun suppressed(): Int {
    try {
        println()
    } finally {
        @Suppress("ReturnFromFinally")
        return 2
    }
}

@Suppress("ReturnFromFinally")
fun suppressedFun(): Int {
    try {
        println()
    } finally {
        return 2
    }
}
