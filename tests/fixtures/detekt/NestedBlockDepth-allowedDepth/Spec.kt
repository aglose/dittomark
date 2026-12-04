package fixtures.nestedblockdepth

class NestedClasses {

    class InnerClass {

        class NestedInnerClass {

            fun nestedLongMethod() {
                if (true) {
                    if (true) {
                        if (true) {
                            5.run {
                                this.let {
                                    listOf(1, 2, 3).map { it * 2 }
                                        .groupBy(Int::toString, Int::toString)
                                }
                            }
                        }
                    }
                }

                try {
                    for (i in 1..5) {
                        when (i) {
                            1 -> print(1)
                        }
                    }
                } finally {

                }

                fun nestedLocalMethod() {
                    println()
                }
                nestedLocalMethod()
            }
        }
    }
}

fun tooDeep() {
    if (true) {
        if (true) {
            if (true) {
                if (true) {
                }
            }
        }
    }
}

fun valid() {
    if (true) {
        if (true) {
            if (true) {
            }
        }
    }
}

fun validElseIf() {
    if (true) {
        if (true) {
        } else if (true) {
            if (true) {
            }
        }
    }
}

fun deepElseIf() {
    if (true) {
        if (true) {
        } else if (true) {
            if (true) {
                if (true) {
                }
            }
        }
    }
}

fun tryForWhen() {
    try {
        for (i in 1..5) {
            when (i) {
                1 -> print(1)
            }
        }
    } finally {
    }
}

fun tryForWhenIf() {
    try {
        for (i in 1..5) {
            when (i) {
                1 -> if (i > 0) print(1)
            }
        }
    } finally {
    }
}
