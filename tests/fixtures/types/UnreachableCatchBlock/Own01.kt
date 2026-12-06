package own01

import java.io.FileNotFoundException
import java.io.IOException

typealias Io = IOException

class MyException : IllegalStateException()

fun javaHierarchy() {
    try {
    } catch (e: IOException) {
    } catch (e: FileNotFoundException) {
    }
}

fun alias() {
    try {
    } catch (e: Io) {
    } catch (e: FileNotFoundException) {
    }
}

fun own() {
    try {
    } catch (e: IllegalStateException) {
    } catch (e: MyException) {
    } catch (e: Throwable) {
    }
}

fun kotlinAliases() {
    try {
    } catch (e: kotlin.Exception) {
    } catch (e: java.lang.RuntimeException) {
    } catch (e: NumberFormatException) {
    }
}

fun unrelated() {
    try {
    } catch (e: IOException) {
    } catch (e: IllegalStateException) {
    } catch (e: Error) {
    } catch (e: StackOverflowError) {
    }
}

fun nested() {
    try {
        try {
        } catch (e: IllegalStateException) {
        }
    } catch (e: Exception) {
    } catch (e: IllegalStateException) {
    }
}
