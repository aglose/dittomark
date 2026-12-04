package adv

class C {
    /** No end @deprecated cb */
    companion {
        val x = 1
        fun g() = 1
        class N
        private val hidden = 2
        object O
    }
}

/**
 * [hidden], [O.inO]
 */
private class P {
    companion {
        val y = 1
        fun h() = 1
        class M
        private val hidden = 2
        object O {
            private val inO = 1
        }
    }
}

/**
 * The class.
 * @property z z
 */
class D(val z: Int) {
    companion {
        /** Doc */
        private val documented = 1
        /** Doc */
        private fun documentedFun() = 1
        /**
         * @param a a
         */
        fun outdated(b: Int) = b
    }
}

/** Documented, with [inner]. */
class Q {
    companion {
        protected val prot = 1
        private val inner = 2
    }
}
