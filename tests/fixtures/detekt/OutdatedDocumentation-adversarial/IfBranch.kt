package adv

/** Local functions in a branch: the empty branch before them takes their doc comment. */
fun branches(a: Boolean) {
    if (a)
        /**
         * @deprecated not bound
         */
        fun inThen() {
        }
    if (a) println(1) else
        /** No end, not bound @deprecated x */
        fun inElse() {
        }
    for (i in 0..1)
        /** No end, not bound either @deprecated y */
        fun inLoop() {
        }
}

/** In a lambda in a property's initializer: visited by the private-function rule. */
val lambdaHolder = run {
    if (true)
        /** Not bound. */
        private fun hidden() {
        }
    /** Bound. */
    private fun shown() {
    }
    1
}
