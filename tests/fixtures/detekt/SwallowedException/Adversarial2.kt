package adv

fun w1() {
    try {} catch (e: Exception) { run e@{ return@e } }
    try {} catch (e: Exception) { this@e }
    try {} catch (e: Exception) { a e b }
    try {} catch (e: Exception) { @e foo() }
    try {} catch (e: Exception) { e::class }
    try {} catch (e: Exception) { foo(e = 1) }
    try {} catch (e: Exception) { println("$e") }
    try {} catch (e: Exception) { /** [e] */ foo() }
    try {} catch (e: Exception) { val x: e? = null }
    try {} catch (e: Exception) { InterruptedException }
    try {} catch (e: Exception) { val x: NumberFormatException? = null }
    try {} catch (e: Exception) { throw IllegalStateException(e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e?.message) }
    try {} catch (e: Exception) { throw IllegalStateException("${e.message}") }
    try {} catch (e: Exception) { throw IllegalStateException("$e.message") }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, e) }
    try {} catch (e: Exception) { val m = e.message; throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m = e; throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m = e.cause; throw m!! }
    try {} catch (e: Exception) { throw e.cause!! }
    try {} catch (e: Exception) { throw e.cause }
    try {} catch (e: Exception) { throw (e.cause) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message ?: "") }
    try {} catch (e: Exception) { throw IllegalStateException(e::message.get()) }
    try {} catch (e: Exception) { throw IllegalStateException(this.e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message!!) }
    try {} catch (e: Exception) { throw IllegalStateException(e = 1) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message.toString()) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message); throw e }
    try {} catch (e: Exception) { throw IllegalStateException(m, run { val m = e; m }) }
    try {} catch (e: Exception) { throw IllegalStateException(m, run { val m = e.message; m }) }
    try {} catch (e: Exception) { val m = 1; run { val m = e.message; throw IllegalStateException(m) } }
    try {} catch (e: Exception) { run { val m = e.message; throw IllegalStateException(m) }; val m = 1 }
    try {} catch (e: Exception) { val o = object { val m get() = e.message }; throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m by lazy { e.message }; throw IllegalStateException(m) }
    try {} catch (e: Exception) { val (m, n) = e.message to 1; throw IllegalStateException(m) }
    try {} catch (e: Exception) { var m: String? = null; m = e.message; throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m = e.message.orEmpty(); throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m = (e.message); throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m = e?.message; throw IllegalStateException(m) }
    try {} catch (e: Exception) { val m = e.message; val n = m; throw IllegalStateException(n) }
    try {} catch (e: Exception) { val m = e.message; throw IllegalStateException(m, m) }
    try {} catch (e: Exception) { val m = e.message; throw IllegalStateException(m + e) }
    try {} catch (e: Exception) { val m = e.message; throw IllegalStateException("$m") }
    try {} catch (e: Exception) { val m = e.message; throw IllegalStateException(m.m) }
    try {} catch (e: Exception) { val m = e.message; throw IllegalStateException(m::class) }
    try {} catch (e: Exception) { throw IllegalStateException(m = e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, cause = null) }
    try {} catch (e: Exception) { val t = e; throw t }
    try {} catch (e: Exception) { throw IllegalStateException(e.message as String) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message is String) }
    try {} catch (e: Exception) { throw IllegalStateException(-e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message[0]) }
    try {} catch (e: Exception) { throw IllegalStateException(e[0]) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message.let { it }) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message) { e } }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, this) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, super.x) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, `e`) }
    try {} catch (`e`: Exception) { throw IllegalStateException(`e`.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e.`message`) }
    try {} catch (e: Exception) { throw IllegalStateException("${e}") }
    try {} catch (e: Exception) { throw IllegalStateException(l@ e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(@A e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, e.message) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message, e?.cause) }
    try {} catch (e: Exception) { throw IllegalStateException(e.message.let { e }) }
}
