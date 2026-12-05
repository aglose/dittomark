package own.javaimported

import java.util.Collections.emptyList
import java.util.Collections.*
import java.util.Objects.requireNonNull
import java.util.concurrent.CompletableFuture
import java.util.concurrent.atomic.AtomicReference

class Sub : CompletableFuture<String>() {
    fun f() {
        thenApply<Void> { null }
        completedFuture<Void>(null)
        newIncompleteFuture<Void>()
    }
}

fun g(r: AtomicReference<String>) {
    emptyList<Void>()
    singletonList<Void>(null)
    requireNonNull<Void>(null)
    with(Sub()) { thenApply<Void> { null } }
    Sub().apply { thenApply<Void> { null } }
    r.let { CompletableFuture<Void>() }
}
