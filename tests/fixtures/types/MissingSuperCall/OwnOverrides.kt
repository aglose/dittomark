package own1

class Missing : Base() {
    override fun plain() {
        println()
    }
    override fun withArg(a: Int) {
        super.withArg(a)
    }
    override fun withArg(a: String) {
    }
    override fun javax() {
        println()
    }
    override fun qualified() {}
    override fun aliased() {}
    override fun generic(a: List<String>) {}
    override suspend fun suspending() {}
    override fun <T> typeParam(t: T) {}
    override fun notAnnotated() {}
    override fun withDefault(a: Int) {}
    override fun other() {}
    override fun toString() = ""
}

class Calls : Base() {
    override fun plain() {
        run { super.plain() }
    }
    override fun withArg(a: Int) {
        super.withArg("x")
    }
    override fun withArg(a: String) {
        listOf(1).forEach { super.withArg(it) }
    }
    override fun javax() {
        super.other()
    }
    override fun qualified() {
        val other = Base()
        other.qualified()
    }
    override fun aliased() {
        this.plain()
    }
    override fun generic(a: List<String>) {
        super.generic(a)
    }
    override suspend fun suspending() {
        super.suspending()
    }
    override fun withDefault(a: Int) {
        (null as Base?)?.withDefault()
    }
}

class Levels : Middle() {
    override fun plain() {
        println()
    }
    override fun withArg(a: Int) {
        println()
    }
}

class Levels2 : Middle() {
    override fun plain() {
        super.plain()
    }
    override fun withArg(a: Int) {
        super<Middle>.withArg(a)
    }
}

class FaceImpl : Face {
    override fun face() {}
}

class FaceBoth : Face, Face2 {
    override fun face() {
        super<Face2>.face()
    }
}

class FaceBoth2 : Face, Face2 {
    override fun face() {
        super<Face>.face()
    }
}

class AbstractImpl : Abstract() {
    override fun abstractOne() {}
}

class GenericImpl : Generic<String>() {
    override fun gen(t: String) {}
}

class GenericImpl2 : Generic<String>() {
    override fun gen(t: String) {
        super.gen(t)
    }
}

val anonymous = object : Base() {
    override fun plain() {
        println()
    }
}

val anonymous2 = object : Base() {
    override fun plain() {
        super.plain()
    }
}

class Delegating(val base: Base) : Base() {
    override fun plain() {
        base.plain()
    }
}

class Unrelated : Base() {
    override fun plain() {
        Other().plain()
    }
}

class Other {
    fun plain() {}
}

class Local : Base() {
    override fun plain() {
        fun plain() {}
        plain()
    }
}

class Suppressed : Base() {
    @Suppress("MissingSuperCall")
    override fun plain() {}
}
