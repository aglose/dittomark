package c1

import java.io.InputStream

fun createInputStream(): InputStream? {
    throw UnsupportedOperationException()
}

fun test() {
    requireNotNull(createInputStream()) { "Stream should not be null" }.use {
    }
}
