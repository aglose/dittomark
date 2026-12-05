package c9

import kotlin.time.Duration

class A
fun unsafeRunTimed(infinite: Duration): A = A()
fun A.fold(function: () -> Nothing, value: Any) = A()
fun identity(value: Any) = value

fun unsafeRunSync(): A =
    unsafeRunTimed(Duration.INFINITE)
        .fold({ throw IllegalStateException("message") }, ::identity)
