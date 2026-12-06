package test.pkg

import java.io.File

fun test(file: File): Boolean {
    if (file.endsWith(".txt")) return true
    if (File("a").endsWith(".png")) return true
    if (file.endsWith("foo")) return true
    if (file.endsWith("..txt")) return true
    if (file.endsWith(".a b")) return true
    if (file.endsWith(".abcdefghij")) return true
    if (file.extension == ".txt") return true
    if (file.extension != ".kt") return true
    if (file.extension.startsWith(".xml")) return true
    if (file.extension.lowercase().startsWith(".json")) return true
    if (file.extension == "txt") return true
    return false
}
