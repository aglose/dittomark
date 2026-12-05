package c5

import java.io.Closeable
import java.io.BufferedReader
import java.io.FileReader
import java.util.stream.Collectors

val lines1 = FileReader("some_file.txt").use { fileReader -> BufferedReader(fileReader).use { it.lines().collect(Collectors.toList()) } }
val lines2 = FileReader("some_file.txt").use { fileReader -> fileReader.buffered().lines().collect(Collectors.toList()) }
val linesStream = FileReader("some_file.txt").use { fileReader -> fileReader.buffered().lines() }
