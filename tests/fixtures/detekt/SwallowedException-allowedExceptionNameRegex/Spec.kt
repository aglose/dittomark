package cases

import java.net.MalformedURLException
import java.text.ParseException

fun s1() {
    try {
    } catch (e: Exception) {
        throw IllegalArgumentException()
    }
}

fun s2() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalArgumentException(e.message)
    } catch (f: Exception) {
        throw Exception(IllegalArgumentException(f.toString()))
    }
}

fun s3() {
    try {
    } catch (e: IllegalStateException) {
        val message = e.message
        throw IllegalArgumentException(message)
    } catch (f: Exception) {
        val message = f.toString()
        throw Exception(IllegalArgumentException(message))
    }
}

fun s4() {
    try {
    } catch (e: IllegalStateException) {
        if (true) {
            val message = e.message
            throw IllegalArgumentException(message)
        }
    } catch (f: Exception) {
        val message = f.toString()
        if (true) {
            throw Exception(IllegalArgumentException(message))
        }
    }
}

fun s5(condition: Boolean) {
    try {
        println()
    } catch (e: IllegalStateException) {
        if (condition) {
            throw IllegalArgumentException(e.message)
        }
        throw IllegalArgumentException(e)
    }
}

fun s6(condition: Boolean) {
    try {
        println()
    } catch (e: IllegalStateException) {
        if (condition) {
            throw IllegalArgumentException(e)
        }
        throw IllegalArgumentException(e.message)
    }
}

fun s7(condition: Boolean) {
    try {
        println()
    } catch (e: IllegalStateException) {
        try {
        } catch (nested: Exception) {
            throw IllegalArgumentException()
        }
        throw IllegalArgumentException(e)
    }
}

fun s8() {
    try {
    } catch (e: Exception) {
        println()
    }
}

fun s9() {
    try {
    } catch (e: IllegalArgumentException) {
    }
}

fun s10() {
    try {
    } catch (myIgnore: IllegalArgumentException) {
    }
}

fun s11() {
    try {
    } catch (e: IllegalStateException) {
        throw IllegalArgumentException(e.message, e)
    } catch (e: Exception) {
        throw IllegalArgumentException(e)
    }
}

fun s12() {
    try {
    } catch (e: IllegalArgumentException) {
        print(e)
    } catch (e: Exception) {
        print(e.message)
    }
}

fun Exception.transformException(): Exception {
    return this
}

fun s13() {
    try {
    } catch (e: Exception) {
        throw e.transformException()
    }
}

fun s14() {
    try {
    } catch (e: InterruptedException) {
        throw Exception()
    }
    try {
    } catch (e: MalformedURLException) {
        throw Exception()
    }
    try {
    } catch (e: NumberFormatException) {
        throw Exception()
    }
    try {
    } catch (e: ParseException) {
        throw Exception()
    }
}

fun s15() {
    try {
    } catch (e: Exception) {
        throw InterruptedException("")
    }
    try {
    } catch (e: Exception) {
        throw MalformedURLException("")
    }
    try {
    } catch (e: Exception) {
        throw NumberFormatException("")
    }
    try {
    } catch (e: Exception) {
        throw ParseException("", 0)
    }
}
