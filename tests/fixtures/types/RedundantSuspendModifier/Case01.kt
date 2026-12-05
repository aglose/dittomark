package c1

import kotlin.coroutines.Continuation
import kotlin.coroutines.resume
import kotlin.coroutines.suspendCoroutine

suspend fun suspendCoroutine() = suspendCoroutine { continuation: Continuation<String> ->
    continuation.resume("string")
}

class RedundantSuspend {
    suspend fun redundantSuspend() {
        println("hello world")
    }
}
