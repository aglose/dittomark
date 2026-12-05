package c2

import java.io.InputStream

fun createInputStream(): InputStream? {
    throw UnsupportedOperationException()
}

fun test() {
    checkNotNull(createInputStream()) { "Stream should not be null" }.use {
    }
}
