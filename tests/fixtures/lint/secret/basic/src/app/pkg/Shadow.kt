package app.pkg

import com.google.ai.client.generativeai.GenerativeModel

const val SHADOWED = "AIzaSyA1234567890123456789012345678"

fun shadowParam(SHADOWED: String) {
    GenerativeModel("m", SHADOWED)
}

fun shadowLocal() {
    val SHADOWED = "short"
    GenerativeModel("m", SHADOWED)
}

fun shadowLambda() {
    listOf("x").forEach { SHADOWED -> GenerativeModel("m", SHADOWED) }
}

fun nested() {
    val key = "AIzaSyA1234567890123456789012345678"
    if (true) {
        GenerativeModel("m", key)
    }
    run {
        val inner = "AIzaSyA1234567890123456789012345678"
        GenerativeModel("m", inner)
    }
}

fun later() {
    GenerativeModel("m", key2)
}

val key2 = "AIzaSyA1234567890123456789012345678"

class WithCtor(val ctorKey: String = "AIzaSyA1234567890123456789012345678") {
    fun use() = GenerativeModel("m", ctorKey)
}
