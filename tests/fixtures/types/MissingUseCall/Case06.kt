package c6

import java.io.Closeable
import java.io.BufferedReader
import java.io.FileReader
import java.util.stream.Collectors

val lines1 = BufferedReader(FileReader("some_file.txt")).use { it.lines().collect(Collectors.toList()) }
val lines2 = FileReader("some_file.txt").buffered().lines().collect(Collectors.toList())
val linesStream = FileReader("some_file.txt").buffered().lines()
