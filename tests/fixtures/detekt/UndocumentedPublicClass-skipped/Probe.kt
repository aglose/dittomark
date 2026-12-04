package probe

/** Doc. */
object TopObject {
    class InTopObject

    interface IfaceInTopObject

    object NestedObject {
        class InNestedObject
    }
}

/** Doc. */
class Host {
    companion object {
        class InDefaultCompanion

        object ObjInDefaultCompanion
    }
}

/** Doc. */
class Host2 {
    /** Doc. */
    companion object Named {
        class InNamedCompanion
    }
}

/** Doc. */
class Host3 {
    protected companion object {
        class InProtectedCompanion
    }
}

fun f() {
    object Local {
        class InLocalObject
    }
}
