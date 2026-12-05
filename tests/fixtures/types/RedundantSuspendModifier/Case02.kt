package c2

import kotlin.coroutines.Continuation
import kotlin.coroutines.resume
import kotlin.coroutines.suspendCoroutine

suspend fun suspendCoroutine() = suspendCoroutine { continuation: Continuation<String> ->
    continuation.resume("string")
}

suspend fun doesSuspend() {
    suspendCoroutine()
}
