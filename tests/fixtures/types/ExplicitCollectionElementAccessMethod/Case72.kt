package c72

fun f(o: Any, t: Thread, b: java.nio.ByteBuffer, fl: java.lang.reflect.Field, r: java.util.Random, p: java.util.Properties, sa: java.util.concurrent.atomic.AtomicInteger, ar: java.util.concurrent.atomic.AtomicReference<String>, th: ThreadLocal<String>, opt: java.util.Optional<String>) {
    b.get(0)
    b.get()
    fl.get(null)
    p.get("a")
    p.put("a", "b")
    sa.get()
    ar.get()
    ar.set("a")
    th.get()
    th.set("a")
    opt.get()
}
