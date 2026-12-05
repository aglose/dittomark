package c4

import java.io.Closeable
import java.io.BufferedReader
import java.io.FileReader

fun test() {
    BufferedReader(
        FileReader("some_file.txt")
    ).use { val lines = it.lines() }
}
