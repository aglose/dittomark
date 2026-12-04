public fun topLevelInScript() {}

public val topLevelPropertyInScript = 1

public class PublicInScript {
    public fun member() {}
}

public override fun overridden() {}

private class PrivateInScript {
    internal fun internalMember() {}
}

internal class InternalInScript internal constructor()

val literal = object : Runnable {
    override fun run() {}
    internal fun inLiteral() {}
}

class Plain {
    internal fun notReported() {}
}

println(1)
