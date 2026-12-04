// Cases from detekt's BracesOnWhenStatementsSpec, one function per snippet.

fun case0() {
    when (0) {
        1, 2 -> { println() }
        in 3..4 -> { println() }
        is Int -> { println() }
        5, 6, in 7..8, is Number -> { println() }
        else -> { println() }
    }
}

fun case1() {
    when (1) {

        1 -> println()

        2 -> println()

        else -> println()

    }
}

fun case2() {
    when (1) {
        1 -> { 
            when (2) { 1 -> println(); else -> { println() } }
        }
        2 -> println()
        else -> { println() }
    }
}

fun case3() {
    when (when (2) { 1 -> { 1 }; else -> { 2 } }) {
        1 -> {
            println()
        }
        2 -> println()
        else -> { println() }
    }
}

fun case4() {
    fun f(s: String?) {
        when {
            when { s != null -> { s.length }; else -> { 0 } } > 5 -> {
                true
            }
            when(s) { "foo" -> { 1 }; "bar" -> { 1 }; else -> { 2 } } == 1 -> false
            else -> { null }
        }
    }
}

fun case5() {
    when (1) {
        1 -> 
        {
            println()
        }
        2 -> { println()
        }
        3 -> { 
        println() }
        else -> 
            { println() }
    }
}

fun case6() {
    when (1) {
        1 -> println()
        2 -> { println(); println() }
    }
}

fun case7() {
    when (1) {
        1 -> { println() }
        2 -> { println() }
        else -> { println(); println() }
    }
}

fun case8() {
    when (1) {
        1 -> println()
        2 -> { println() }
        else -> { println(); println() }
    }
}

fun case9() {
    when (1) {
        1 -> { println() }
        2 -> { println(); println() }
        else -> println()
    }
}

fun case10() {
    when (1) {
        1 -> { println(); println() }
        2 -> println()
        else -> { println() }
    }
}

fun case11() {
    when (1) {
        1 -> println()
        2 -> println()
        else -> println()
    }
}

fun case12() {
    when (1) {
        1 -> { println(); println() }
        2 -> println()
        else -> println()
    }
}

fun case13() {
    when (1) {
        1 -> println()
        2 -> println()
        else -> { println() }
    }
}

fun case14() {
    when (1) {
        1 -> println()
        2 -> { println() }
        else -> println()
    }
}

fun case15() {
    fun test(i: Int) {
        when {
            i == 1 -> println(1)
            i == 2 -> {}
            i == 3 -> {}
            else -> println(4)
        }
    }
}

fun case16() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> { { 1 } }
            else -> { { 2 } }
        }
    }
}

fun case17() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> { { -> 1 } }
            else -> { { -> 2 } }
        }
    }
}

fun case18() {
    when (1) {
        1 -> println()
        2 -> println()
        else -> { println(); println() }
    }
}

fun case19() {
    when (1) {
        1 -> { println() }
        2 -> { println() }
        else -> { println() }
    }
}

fun case20() {
    when (1) {
        1 -> { println() }
        2 -> println()
        else -> { println(); println() }
    }
}

fun case21() {
    when (1) {
        1 -> println()
        2 -> { println() }
        else -> { println() }
    }
}

fun case22() {
    when (1) {
        1 -> { println() }
        2 -> { println() }
        else -> println()
    }
}

fun case23() {
    when (1) {
        1 -> { println() }
        2 -> println()
        else -> { println() }
    }
}

fun case24() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> { { 1 } }
            else -> { -> 2 }
        }
    }
}

fun case25() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> { -> 1 }
            else -> { { -> 2 } }
        }
    }
}

fun case26() {
    when (1) {
        1 -> 
            println()
        2 -> { println() }
        else -> {
            println()
            println()
        }
    }
}

fun case27() {
    when (1) {
        1 -> { 
            println()
        }
        2 -> { println() }
        else -> {
            println()
            println()
        }
    }
}

fun case28() {
    when (1) {
        1 -> { 
            println()
        }
        2 -> println()
        else -> {
            println()
            println()
        }
    }
}

fun case29() {
    when (1) {
        1 -> { 
            println()
        }
        2 -> {
            println()
            println()
        }
        else -> 
            println()
    }
}

fun case30() {
    when (1) {
        1 -> { 
            println()
        }
        2 ->
            println()
        else -> { 
            println()
            println()
        }
    }
}

fun case31() {
    when (1) {
        1 ->
            println()
        2 ->
            println()
        else ->
            println()
    }
}

fun case32() {
    when (1) {
        1 -> {
            println()
        }
        2 -> {
            println()
        }
        else -> {
            println()
        }
    }
}

fun case33() {
    when (1) {
        1 -> {
            println()
        }
        2 ->
            println()

        else ->
            println()
    }
}

fun case34() {
    when (1) {
        1 ->
            println()
        2 ->
            println()
        else -> {
            println()
            println()
        }
    }
}

fun case35() {
    when (1) {
        1 ->
            println()

        2 -> {
            println()
            println()
        }

        else ->
            println()
    }
}

fun case36() {
    fun test(i: Int) {
        when {
            i == 1 -> 
                println(1)
            i == 2 -> {
            }
            i == 3 -> {
            }
            else ->
                println(4)
        }
    }
}

fun case37() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> {
                { 1 }
            }
            else -> {
                { 2 }
            }
        }
    }
}

fun case38() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> {
                { -> 1 }
            }
            else -> {
                { -> 2 }
            }
        }
    }
}

fun case39() {
    when (1) {
        1 -> {
            println()
        }
        2 -> {
            println()
            println()
        }
        else -> {
            println()
            println()
        }
    }
}

fun case40() {
    when (1) {
        1 -> {
            println()
            println()
        }
        2 -> {
            println()
            println()
        }
        else -> {
            println()
        }
    }
}

fun case41() {
    when (1) {
        1 -> {
            println()
            println()
        }
        2 -> {
            println()
        }
        else ->
            println()

    }
}

fun case42() {
    when (1) {
        1 -> {
            println()
            println()
        }
        2 -> {
            println()
            println()
        }
        else -> {
            println()
            println()
        }
    }
}

fun case43() {
    when (1) {
        1 -> {
            println()
        }
        2 -> {
            println()
        }
        else ->
            println()
    }
}

fun case44() {
    when (1) {
        1 -> {
            println()
        }
        2 ->
            println()
        else ->
            println()
    }
}

fun case45() {
    when (1) {
        1 -> {
            println()
        }
        2 -> println()
        else -> {
            println()
        }
    }
}

fun case46() {
    fun test(i: Int) {
        when {
            i == 1 -> 
                println(1)
            i == 2 -> {
            }
            i == 3 -> {
            }
            else -> 
                println(4)
        }
    }
}

fun case47() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool -> { 
                { 1 }
            }
            else ->
                { -> 2 }
        }
    }
}

fun case48() {
    fun test(bool: Boolean) {
        val f: () -> Int = when {
            bool ->
                { -> 1 }
            else -> {
                { -> 2 }
            }
        }
    }
}

