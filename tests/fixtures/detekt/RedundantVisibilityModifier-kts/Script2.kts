import java.io.Serializable

internal class InScript {
    internal fun member() {}
    public val p = 1
}

private class PrivInScript {
    internal fun member() {}
    internal constructor(x: Int)
}

fun scriptFun() {
    class Local {
        internal fun inLocal() {}
        public fun pub() {}
    }
    public fun localPub() {}
}

object ScriptObject {
    public fun f() {}
    internal val v = 1
}

val lambda = {
    class InLambda(internal val x: Int)
}

if (true) {
    class InIf { internal val y = 1 }
}

enum class En { A { internal fun f() {} } }
