package p

class PubInternal public internal constructor() {
    companion object {
        fun f() = 1
    }
}

class InternalPub internal public constructor() {
    companion object {
        fun f() = 1
    }
}

open class OpenPubProt public protected constructor() {
    companion object {
        fun f() = 1
    }
}

open class OpenPrivPub private public constructor() {
    companion object {
        fun f() = 1
    }
}

class SecPubInternal {
    public internal constructor()
    companion object {
        fun f() = 1
    }
}

enum class E {
    A() {
        companion object {
            fun f() = 1
        }
    },
    B {
        companion object {
            fun f() = 1
        }
    };
}

class WithCompanionBlock {
    companion object {
        fun f() = 1
    }
    companion {
        fun g() = 1
    }
}

class EmptyCompanion {
    companion object
}

class WithInit {
    init { }
    companion object { }
}

class Nested {
    class Inner {
        companion object { fun f() = 1 }
    }
    companion object { fun f() = 1 }
}

fun local() {
    class Local {
        companion object { fun f() = 1 }
    }
    val o = object {
        inner class InObj {
            companion object { fun f() = 1 }
        }
    }
}

class `Back tick` {
    companion object { fun f() = 1 }
}

/** Doc */
@Suppress("x")
class Documented {
    // c
    companion object { fun f() = 1 }
}

open class OpenSecondaries {
    private constructor()
    constructor(x: Int)
    companion object { fun f() = 1 }
}

open class OpenNoParamsSecondaryProtected {
    protected constructor()
    companion object { fun f() = 1 }
}

class WithErr {
    companion object { fun f() = 1 }
    foo()
}

class OnlyErrAndBlock {
    companion { fun g() = 1 }
}

class PrivPub private public constructor() {
    companion object { fun f() = 1 }
}

open class ProtPriv protected private constructor() {
    companion object { fun f() = 1 }
}
