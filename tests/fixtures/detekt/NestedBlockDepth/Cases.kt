package fixtures.nestedblockdepth

// Five levels: reported.
fun fiveIfs() {
    if (true) {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                    }
                }
            }
        }
    }
}

// Four levels: allowed.
fun fourIfs() {
    if (true) {
        if (true) {
            if (true) {
                if (true) {
                }
            }
        }
    }
}

// `else if` does not add a level: four.
fun elseIfChain(a: Int) {
    if (a == 1) {
    } else if (a == 2) {
    } else if (a == 3) {
        if (true) {
            if (true) {
                if (true) {
                }
            }
        }
    }
}

// ... and five.
fun elseIfChainDeep(a: Int) {
    if (a == 1) {
    } else if (a == 2) {
    } else if (a == 3) {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                    }
                }
            }
        }
    }
}

// Every kind of construct that nests: for, while, do-while, when, try.
fun mixed(list: List<Int>) {
    for (i in list) {
        while (i > 0) {
            do {
                when (i) {
                    1 -> try {
                        println()
                    } catch (e: Exception) {
                    } finally {
                    }
                }
            } while (i > 1)
        }
    }
}

// The same, one level less.
fun mixedOk(list: List<Int>) {
    for (i in list) {
        while (i > 0) {
            do {
                when (i) {
                    1 -> println()
                }
            } while (i > 1)
        }
    }
}

// The scope functions with a lambda nest: run, let, apply, with, use, forEach.
fun scopeFunctions(list: List<Int>) {
    list.forEach {
        it.let {
            it.apply {
                with(it) {
                    run {
                    }
                }
            }
        }
    }
}

fun scopeFunctionsUse(r: java.io.Closeable, list: List<Int>?) {
    r.use {
        list?.forEach {
            it.let {
                it.apply {
                    if (it > 1) {
                    }
                }
            }
        }
    }
}

// Other calls do not nest, and nothing inside them is looked at at all.
fun otherCalls(list: List<Int>) {
    list.map {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                            if (true) {
                            }
                        }
                    }
                }
            }
        }
    }
}

// Not even in their arguments.
fun otherCallArguments() {
    println(
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) 1 else 2
                    } else 3
                } else 4
            } else 5
        } else 6
    )
}

// A scope function without a trailing lambda adds no level, but its arguments are looked at.
fun withoutTrailingLambda(block: () -> Unit) {
    run(block)
    with(1, {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                    }
                }
            }
        }
    })
}

fun withoutTrailingLambdaDeep() {
    with(1, {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                        }
                    }
                }
            }
        }
    })
}

// A name in backticks is not one of the six: the call is skipped.
fun backticked() {
    `run` {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                        }
                    }
                }
            }
        }
    }
}

// Type arguments and labels do not matter.
fun typeArgumentsAndLabels() {
    run<Unit> {
        run label@{
            1.let<Int, Unit> {
                if (true) {
                    if (true) {
                    }
                }
            }
        }
    }
}

// A lambda that is not an argument is looked into.
fun plainLambda() {
    val f = {
        if (true) {
            if (true) {
                if (true) {
                    if (true) {
                        if (true) {
                        }
                    }
                }
            }
        }
    }
}

// An `if` that is a loop body or a branch adds no level.
fun ifAsBody(list: List<Int>) {
    for (i in list) if (i > 0) {
        while (i > 1) if (i > 2) {
            if (i > 3) if (i > 4) {
                if (i > 5) {
                }
            }
        }
    }
}

fun ifAsBodyDeep(list: List<Int>) {
    for (i in list) if (i > 0) {
        while (i > 1) if (i > 2) {
            if (i > 3) if (i > 4) {
                if (i > 5) {
                    if (i > 6) {
                    }
                }
            }
        }
    }
}

// In parentheses, or as a `when` branch, it does.
fun ifInParentheses(a: Int): Int {
    return if (a > 0) 1 else (if (a > 1) 2 else (if (a > 2) 3 else (if (a > 3) 4 else (if (a > 4) 5 else 6))))
}

fun ifInWhen(a: Int) {
    when (a) {
        1 -> if (a > 0) {
            when (a) {
                2 -> if (a > 1) {
                    when (a) {
                        else -> 1
                    }
                }
            }
        }
    }
}

// An `if` in a condition nests.
fun ifInCondition(a: Int) {
    if (if (if (if (if (a > 0) true else false) true else false) true else false) true else false) {
    }
}

// An expression body.
fun expressionBody(a: Int) = if (a > 0) {
    if (a > 1) {
        if (a > 2) {
            if (a > 3) {
                if (a > 4) 1 else 2
            } else 3
        } else 4
    } else 5
} else 6

// A default argument is part of the function.
fun defaultArgument(
    a: Int = run { run { run { run { run { 1 } } } } }
) {
}

// A string template is looked into.
fun template(): String {
    return "${if (true) { if (true) { if (true) { if (true) { if (true) 1 else 2 } else 3 } else 4 } else 5 } else 6}"
}
