package own.local

import kotlinx.coroutines.delay

suspend fun delayed() { delay(1) }

fun run1() {
    var attempt = 0
    suspend fun fetch(): Result<Int> {
        attempt++
        return if (attempt == 1) Result.failure(IllegalStateException("boom")) else Result.success(7)
    }
    val x = ::fetch
}

fun run2() {
    var attempt = 0
    suspend fun fetch(): Int {
        return 1
    }
}

fun run3(block: suspend () -> Unit) { }

fun run4() {
    run3 {
        suspend fun fetch() { println(1) }
    }
}

fun run5() {
    listOf(1).forEach {
        suspend fun fetch() { println(1) }
    }
}

fun run6() {
    var attempt = 0
    suspend fun fetch() {
        attempt++
    }
    suspend fun fetch2() {
        attempt += 1
    }
    suspend fun fetch3() {
        println(attempt)
    }
    suspend fun fetch4() {
        Result.success(7)
    }
    suspend fun fetch5() {
        IllegalStateException("boom")
    }
    suspend fun fetch6(): Result<Int> {
        return if (attempt == 1) Result.failure(IllegalStateException("boom")) else Result.success(7)
    }
}

class C {
    fun m() {
        suspend fun inner() { println(1) }
    }
    suspend fun a() {
        var attempt = 0
        attempt++
    }
    suspend fun b(): Result<Int> {
        var attempt = 0
        attempt++
        return Result.success(7)
    }
}

suspend fun top1(): Result<Int> {
    var attempt = 0
    attempt++
    return if (attempt == 1) Result.failure(IllegalStateException("boom")) else Result.success(7)
}
