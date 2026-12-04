// No package. Where an anonymous function starts, and which comments and annotations are part
// of it: seen in where it is reported, and in what the enclosing function loses.

fun take(a: Any? = null, b: Any? = null): Any? = a

fun namedArgument() {
    take(
        a =
            /** doc */
            fun() {
            },
        b =
            // comment
            fun() {
            }
    )
}

fun positionalArgument() {
    take(
        /**
         * doc
         */
        fun() {
        },
        // comment
        fun() {
        }
    )
}

fun leftOfBinary(): Any? {
    val x =
        /**
         * doc
         */
        fun() {
        } ?: 1
    val y =
        // comment
        fun() {
        } to 2
    return x
}

fun rightOfBinary(a: Any?): Any? {
    return a ?:
        /**
         * doc
         */
        fun() {
        }
}

fun receiverOfCall() {
    val x =
        /**
         * doc
         */
        fun() {
        }.invoke()
    val y =
        /**
         * doc
         */
        fun() {
        }()
    val z =
        /**
         * doc
         */
        fun() {
        } as Any
    val w =
        /**
         * doc
         */
        fun() {
        } is Any
}

fun inReturn(): Any {
    return (
        /**
         * doc
         */
        fun() {
        }
    )
}

fun inReturnDirect(): Any {
    return /**
         * doc
         */
        fun() {
        }
}

fun branches(a: Boolean, list: List<Int>) {
    val x = if (a)
        /**
         * doc
         */
        fun() {
        }
    else
        /**
         * doc
         */
        fun() {
        }
    for (i in list)
        /**
         * doc
         */
        fun() {
        }
    while (a)
        // comment
        fun() {
        }
    val y = when (a) {
        true ->
            /**
             * doc
             */
            fun() {
            }
        else ->
            // comment
            fun() {
            }
    }
    if (a)
        /**
         * doc
         */
        fun named() {
        }
}

fun inLambdas(list: List<Int>) {
    list.map {
        /**
         * doc
         */
        fun() {
        }
    }
    list.map { i ->
        /**
         * doc
         */
        fun() {
        }
    }
    list.map {
        // comment
        fun() {
        }
    }
    val f = {
        /** one */
        // two
        fun() {
        }
    }
}

fun inIndexAndTemplate(m: Map<Any, Any>): String {
    val x = m[
        /**
         * doc
         */
        fun() {
        }
    ]
    return "${
        /**
         * doc
         */
        fun() {
        }
    }"
}

fun annotated() {
    val a =
        @Suppress("unused")
        fun() {
        }
    val b =
        /**
         * doc
         */
        @Suppress(
            "unused"
        )
        @Deprecated("x")
        fun() {
        }
    val c =
        // comment
        @Suppress("unused") fun() {
        }
    take(
        // comment
        @Suppress("unused")
        fun() {
        }
    )
    val d =
        @Suppress("unused")
        l@ fun() {
        }
    val e =
        l@
        @Suppress("unused")
        fun() {
        }
    val g =
        @Suppress("unused")
        (fun() {
        })
}

val topAnnotated =
    /** doc */
    @Suppress("unused")
    fun() {
        println()
    }

val topAnnotatedLabeled =
    /** doc */
    @Suppress("unused")
    l@ fun() {
        println()
    }

val topInList = listOf(
    // comment
    fun() {
    },

    // comment
    @Suppress("unused") fun() {
    },
    1 to
        // comment
        fun() {
        },
)

fun expressionBodyAnnotated() =
    /**
     * doc
     */
    @Suppress("unused")
    fun() {
        println()
    }

fun expressionBodyLeftOfBinary() =
    /**
     * doc
     */
    fun() {
        println()
    } ?: 1

class InClass {
    val member =
        /**
         * doc
         */
        fun() {
        }

    val inCall = take(
        /**
         * doc
         */
        fun() {
        }
    )

    fun method() = take(
        b =
            /**
             * doc
             */
            fun() {
            }
    )
}
