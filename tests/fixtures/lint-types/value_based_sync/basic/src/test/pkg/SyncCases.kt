package test.pkg

import java.time.Instant
import java.time.LocalDate
import java.util.Optional

@JvmInline
value class UserId(val raw: Long)

class NormalLock

fun badSyncs(
    i: Int,
    b: Boolean,
    opt: Optional<String>,
    date: LocalDate,
    inst: Instant,
    uid: UserId,
) {
    synchronized(i) { }
    synchronized(b) { }
    synchronized(opt) { }
    synchronized(date) { }
    synchronized(inst) { }
    synchronized(uid) { }
}

fun okSyncs(lock: Any, normal: NormalLock, s: String) {
    synchronized(lock) { }
    synchronized(normal) { }
    synchronized(s) { }
}
