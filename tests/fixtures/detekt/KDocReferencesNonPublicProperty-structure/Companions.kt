package cases

/**
 * [Companion.hidden], [hidden], [Factory.made], [Obj.z], [Priv.w], [Priv.Deep.v].
 */
class WithCompanion {
    companion object {
        private val hidden = 1
    }
}

/**
 * [Factory.made] and [made], [Obj.z], [Priv.w], [Priv.Deep.v], [z].
 */
class WithNamedCompanion {
    companion object Factory {
        private val made = 1
    }

    object Obj {
        private val z = 1
    }

    private object Priv {
        val w = 1

        object Deep {
            val v = 2
        }
    }
}
