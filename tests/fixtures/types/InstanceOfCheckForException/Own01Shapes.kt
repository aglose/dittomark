package own01

import java.io.IOException
import java.util.concurrent.CancellationException as JCancellation

class Custom : IOException()
interface Marker
typealias Alias = IllegalArgumentException

fun a() {
    try {
    } catch (e: Exception) {
        if (e is IOException) return
        if (e !is Custom) return
        if (e is IOException?) return
        val x = e as IOException
        val y = e as? IOException
        if ((e) is IOException) return
        if (e is Alias) return
        if (e is Marker) return
        if (e is Throwable) return
        if (e is Exception) return
        if (e is Unresolved) return
        if (e is java.lang.RuntimeException) return
        val z = (e as IOException)
        val w = e as Exception
        val v = e as Throwable
        when (e) {
            is IOException -> {}
            else -> {}
        }
        val f = { e is IOException }
        fun inner() = e is IOException
    }
}

fun cancellation() {
    try {
    } catch (e: Throwable) {
        if (e is JCancellation) return
        if (e is kotlinx.coroutines.CancellationException) return
        if (e is kotlin.coroutines.cancellation.CancellationException) return
        val c = e as kotlinx.coroutines.CancellationException
        if (e is IllegalStateException) return
    }
}

fun nested() {
    try {
    } catch (e: IOException) {
        try {
        } catch (e: Exception) {
            if (e is IOException) return
            if (e is Custom) return
        }
    }
}

fun nestedOther() {
    try {
    } catch (e: Exception) {
        try {
        } catch (f: Exception) {
            if (f is IOException) return
            if (e is IOException) return
        }
    }
}

fun shadow() {
    try {
    } catch (e: Exception) {
        val g = listOf(1).map { e -> e is Int }
        val e = 3
        if (e is Int) return
        for (e in listOf<Any>()) {
            if (e is IOException) return
        }
    }
}

fun differentName() {
    try {
    } catch (e: Exception) {
        val other: Exception = e
        if (other is IOException) return
        if (e.cause is IOException) return
        if (this is Any) return
    }
}

fun finallyAndTry() {
    try {
    } catch (e: Exception) {
        if (e is IOException) return
    } catch (ex: Throwable) {
        if (ex is Exception) return
        if (ex is Error) return
    } finally {
    }
}
